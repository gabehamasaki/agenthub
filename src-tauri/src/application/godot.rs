use std::{
    fs,
    path::{Path, PathBuf},
    time::Duration,
};

use super::{
    godot_scene::describe_scene,
    ports::{GodotRun, GodotRunner},
};
use crate::domain::{
    plugin::{Plugin, godot_project_directory},
    project::{Project, ProjectId},
    repositories::{GodotSettingsRepository, PluginRepository, RepositoryError},
};

#[derive(Debug, thiserror::Error)]
pub enum GodotError {
    #[error("this is not a working Godot: {0}")]
    NotGodot(String),
    #[error(transparent)]
    Repository(#[from] RepositoryError),
}

/// What the app knows about the Godot of a project. `problem` is why the saved path stopped working.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GodotStatus {
    pub executable_path: Option<String>,
    pub version: Option<String>,
    pub problem: Option<String>,
}

/// `probe` returns the version printed by the executable.
pub fn godot_status(
    store: &impl GodotSettingsRepository,
    probe: impl Fn(&Path) -> Result<String, String>,
    project_id: ProjectId,
) -> Result<GodotStatus, RepositoryError> {
    let Some(executable_path) = store.godot_executable_of(project_id)? else {
        return Ok(GodotStatus {
            executable_path: None,
            version: None,
            problem: None,
        });
    };
    let (version, problem) = match probe(Path::new(&executable_path)) {
        Ok(version) => (Some(version), None),
        Err(problem) => (None, Some(problem)),
    };
    Ok(GodotStatus {
        executable_path: Some(executable_path),
        version,
        problem,
    })
}

/// A blank path forgets the saved one. Anything else is saved only if it runs as Godot.
pub fn set_godot_executable(
    store: &impl GodotSettingsRepository,
    probe: impl Fn(&Path) -> Result<String, String>,
    project_id: ProjectId,
    executable_path: &str,
) -> Result<GodotStatus, GodotError> {
    let executable_path = executable_path.trim();
    if executable_path.is_empty() {
        store.set_godot_executable(project_id, None)?;
        return Ok(godot_status(store, probe, project_id)?);
    }
    probe(Path::new(executable_path)).map_err(GodotError::NotGodot)?;
    store.set_godot_executable(project_id, Some(executable_path))?;
    Ok(godot_status(store, probe, project_id)?)
}

const DEFAULT_FRAMES: u32 = 60;
const MAX_FRAMES: u32 = 3600;
const DEFAULT_TIMEOUT_SECONDS: u64 = 60;
const MAX_TIMEOUT_SECONDS: u64 = 300;
const IMPORT_TIMEOUT_SECONDS: u64 = 180;
const MAX_TEST_SCENES: usize = 30;
const SHOWN_PROBLEMS: usize = 12;
const SHOWN_LAST_LINES: usize = 15;

/// What the agent asked for; anything left out takes the default.
pub struct SceneRequest<'a> {
    pub scene: &'a str,
    pub frames: Option<u32>,
    pub timeout_seconds: Option<u64>,
}

/// The Godot of the project, ready to run: it needs the plugin on, a path that is saved and a
/// folder with `project.godot`.
struct Setup {
    executable: PathBuf,
    project_directory: PathBuf,
}

fn setup(
    store: &(impl PluginRepository + GodotSettingsRepository),
    project: &Project,
) -> Result<Setup, String> {
    let project_directory = project_directory(store, project)?;
    let executable = store
        .godot_executable_of(project.id())
        .map_err(|e| e.to_string())?
        .ok_or("the owner has not said where Godot is: it goes in \"Skills e plugins\", in the Godot plugin")?;
    Ok(Setup {
        executable: executable.into(),
        project_directory,
    })
}

/// The folder of the game, for what needs the plugin on but not a Godot to run.
fn project_directory(store: &impl PluginRepository, project: &Project) -> Result<PathBuf, String> {
    let enabled = store
        .enabled_plugins_of(project.id())
        .map_err(|e| e.to_string())?;
    if !enabled.contains(&Plugin::Godot) {
        return Err("the Godot plugin is off in this project: the owner turns it on in \"Skills e plugins\"".into());
    }
    godot_project_directory(project.path()).ok_or_else(|| {
        "there is no project.godot in this project's folder or in a folder right inside it".into()
    })
}

/// The nodes of a scene, read from the file: no Godot runs, so it is instant and costs no frames.
pub fn scene_tree(
    store: &(impl PluginRepository + GodotSettingsRepository),
    project: &Project,
    scene: &str,
    node: Option<&str>,
) -> Result<String, String> {
    let project_directory = project_directory(store, project)?;
    let scene = resource_path(scene)?;
    if !scene.ends_with(".tscn") {
        return Err("only text scenes (.tscn) can be read".into());
    }
    let file = project_directory.join(scene.trim_start_matches("res://"));
    let text =
        fs::read_to_string(&file).map_err(|error| format!("cannot read {scene}: {error}"))?;
    describe_scene(&scene, &text, node)
}

pub fn run_scene(
    store: &(impl PluginRepository + GodotSettingsRepository),
    runner: &dyn GodotRunner,
    project: &Project,
    request: &SceneRequest,
) -> Result<String, String> {
    let setup = setup(store, project)?;
    let scene = resource_path(request.scene)?;
    Ok(run_and_describe(runner, &setup, &scene, request).text)
}

/// Runs every scene of a folder of the Godot project (`tests` by default), one after the other.
pub fn run_tests(
    store: &(impl PluginRepository + GodotSettingsRepository),
    runner: &dyn GodotRunner,
    project: &Project,
    folder: Option<&str>,
    frames: Option<u32>,
    timeout_seconds: Option<u64>,
) -> Result<String, String> {
    let setup = setup(store, project)?;
    let folder = folder
        .map(str::trim)
        .filter(|f| !f.is_empty())
        .unwrap_or("tests");
    let folder = resource_path(folder)?;
    let relative = folder.trim_start_matches("res://");
    let mut scenes = Vec::new();
    collect_scenes(
        &setup.project_directory.join(relative),
        &setup.project_directory,
        &mut scenes,
    );
    scenes.sort();
    if scenes.is_empty() {
        return Err(format!("no .tscn scene in {folder}"));
    }
    let skipped = scenes.len().saturating_sub(MAX_TEST_SCENES);
    scenes.truncate(MAX_TEST_SCENES);

    let mut lines = Vec::new();
    let mut failed = 0;
    for scene in &scenes {
        let request = SceneRequest {
            scene,
            frames,
            timeout_seconds,
        };
        let ran = run_and_describe(runner, &setup, scene, &request);
        if !ran.passed {
            failed += 1;
        }
        lines.push(ran.text);
    }
    let mut text = format!(
        "{} of {} scenes passed.\n\n",
        scenes.len() - failed,
        scenes.len()
    );
    text.push_str(&lines.join("\n\n"));
    if skipped > 0 {
        text.push_str(&format!(
            "\n\n{skipped} more scenes were not run: give a narrower `folder`."
        ));
    }
    Ok(text)
}

fn collect_scenes(folder: &Path, project_directory: &Path, found: &mut Vec<String>) {
    let Ok(entries) = fs::read_dir(folder) else {
        return;
    };
    for path in entries.flatten().map(|entry| entry.path()) {
        if path.is_dir() {
            collect_scenes(&path, project_directory, found);
            continue;
        }
        if path
            .extension()
            .is_some_and(|extension| extension == "tscn")
            && let Ok(relative) = path.strip_prefix(project_directory)
        {
            found.push(format!(
                "res://{}",
                relative.to_string_lossy().replace('\\', "/")
            ));
        }
    }
}

/// Only paths inside the Godot project, always as `res://`.
fn resource_path(path: &str) -> Result<String, String> {
    let path = path.trim().trim_start_matches("res://").replace('\\', "/");
    let path = path.trim_start_matches('/');
    if path.is_empty() || path.split('/').any(|part| part == "..") {
        return Err("give a path inside the Godot project, like res://tests/player.tscn".into());
    }
    Ok(format!("res://{path}"))
}

struct Ran {
    passed: bool,
    text: String,
}

fn run_and_describe(
    runner: &dyn GodotRunner,
    setup: &Setup,
    scene: &str,
    request: &SceneRequest,
) -> Ran {
    let frames = request
        .frames
        .unwrap_or(DEFAULT_FRAMES)
        .clamp(1, MAX_FRAMES);
    let arguments = vec![scene.to_owned(), "--quit-after".into(), frames.to_string()];
    describe_run(runner, setup, scene, arguments, request.timeout_seconds)
}

/// Re-imports the assets of the project (new or changed images, audio, models), which Godot
/// does on its own only when the editor opens.
pub fn import_assets(
    store: &(impl PluginRepository + GodotSettingsRepository),
    runner: &dyn GodotRunner,
    project: &Project,
    timeout_seconds: Option<u64>,
) -> Result<String, String> {
    let setup = setup(store, project)?;
    let timeout_seconds = timeout_seconds.or(Some(IMPORT_TIMEOUT_SECONDS));
    let ran = describe_run(
        runner,
        &setup,
        "import",
        vec!["--import".into()],
        timeout_seconds,
    );
    Ok(ran.text)
}

fn describe_run(
    runner: &dyn GodotRunner,
    setup: &Setup,
    label: &str,
    arguments: Vec<String>,
    timeout_seconds: Option<u64>,
) -> Ran {
    let run = GodotRun {
        executable: setup.executable.clone(),
        project_directory: setup.project_directory.clone(),
        arguments,
        timeout: Duration::from_secs(
            timeout_seconds
                .unwrap_or(DEFAULT_TIMEOUT_SECONDS)
                .clamp(1, MAX_TIMEOUT_SECONDS),
        ),
    };
    let output = match runner.run(&run) {
        Ok(output) => output,
        Err(problem) => {
            return Ran {
                passed: false,
                text: format!("{label}: FAILED, {problem}"),
            };
        }
    };
    let log = summarize_log(&output.log);
    let passed = output.exit_code == Some(0) && !output.timed_out && log.errors.is_empty();
    let seconds = output.took.as_secs_f32();
    let verdict = match (passed, output.timed_out, output.exit_code) {
        (true, ..) => format!("ok in {seconds:.1}s"),
        (_, true, _) => format!("FAILED, still running after {seconds:.0}s (killed)"),
        (_, _, Some(0)) => format!(
            "FAILED, exit 0 but {} error(s) in the log",
            log.errors.len()
        ),
        (_, _, code) => format!(
            "FAILED, exit code {}",
            code.map_or("none".into(), |c| c.to_string())
        ),
    };
    let mut text = format!("{label}: {verdict}");
    append_list(&mut text, "Errors", &log.errors);
    append_list(&mut text, "Warnings", &log.warnings);
    if !passed {
        append_list(&mut text, "Last lines", &log.last_lines);
    }
    Ran { passed, text }
}

fn append_list(text: &mut String, title: &str, lines: &[String]) {
    if lines.is_empty() {
        return;
    }
    text.push_str(&format!("\n{title}:"));
    for line in lines {
        text.push_str(&format!("\n- {line}"));
    }
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct LogSummary {
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
    pub last_lines: Vec<String>,
}

/// Godot prints each problem as `ERROR: ...` or `WARNING: ...`, followed by an `at:` line. The agent
/// reads these instead of the whole log; the same problem is shown once.
pub fn summarize_log(log: &str) -> LogSummary {
    let mut summary = LogSummary::default();
    let mut target: Option<bool> = None;
    for line in log.lines().map(str::trim_end) {
        let trimmed = line.trim_start();
        let is_error = ["ERROR:", "SCRIPT ERROR:", "USER ERROR:"]
            .iter()
            .any(|prefix| trimmed.starts_with(prefix));
        let is_warning = ["WARNING:", "SCRIPT WARNING:", "USER WARNING:"]
            .iter()
            .any(|prefix| trimmed.starts_with(prefix));
        if is_error || is_warning {
            target = Some(is_error);
            let list = if is_error {
                &mut summary.errors
            } else {
                &mut summary.warnings
            };
            if !list
                .iter()
                .any(|known| known.split(" | at:").next() == Some(trimmed))
            {
                list.push(trimmed.to_owned());
            }
            continue;
        }
        if trimmed.starts_with("at:")
            && let Some(is_error) = target
        {
            let list = if is_error {
                &mut summary.errors
            } else {
                &mut summary.warnings
            };
            if let Some(last) = list.last_mut().filter(|last| !last.contains(" | at:")) {
                last.push_str(&format!(" | {trimmed}"));
            }
        }
        target = None;
    }
    summary.errors.truncate(SHOWN_PROBLEMS);
    summary.warnings.truncate(SHOWN_PROBLEMS);
    let lines: Vec<&str> = log.lines().filter(|line| !line.trim().is_empty()).collect();
    let start = lines.len().saturating_sub(SHOWN_LAST_LINES);
    summary.last_lines = lines[start..]
        .iter()
        .map(|line| (*line).to_owned())
        .collect();
    summary
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_each_problem_once_with_where_it_happened() {
        let log = "Godot Engine v4.3\nWARNING: unused variable\n     at: gdscript (a.gd:3)\n\
                   SCRIPT ERROR: Parse Error: nope\n          at: GDScript::reload (res://a.gd:9)\n\
                   SCRIPT ERROR: Parse Error: nope\n          at: GDScript::reload (res://a.gd:9)\nbye\n";
        let summary = summarize_log(log);
        assert_eq!(
            summary.errors,
            ["SCRIPT ERROR: Parse Error: nope | at: GDScript::reload (res://a.gd:9)"]
        );
        assert_eq!(
            summary.warnings,
            ["WARNING: unused variable | at: gdscript (a.gd:3)"]
        );
        assert_eq!(summary.last_lines.last().map(String::as_str), Some("bye"));
    }

    #[test]
    fn scenes_stay_inside_the_godot_project() {
        assert_eq!(resource_path("tests/a.tscn").unwrap(), "res://tests/a.tscn");
        assert_eq!(resource_path("res://a.tscn").unwrap(), "res://a.tscn");
        assert!(resource_path("res://../a.tscn").is_err());
        assert!(resource_path(" ").is_err());
    }
}
