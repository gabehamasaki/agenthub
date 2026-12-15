use std::{fs, io, path::Path};

use serde::Deserialize;

use super::verification_runner::Gate;

const CONFIG_FILE: &str = ".agenthub/config.toml";
const DEFAULT_MAX_FIX_ATTEMPTS: u32 = 3;
const DEFAULT_TIMEOUT_SECS: u32 = 180;

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("could not read {CONFIG_FILE}: {0}")]
    Unreadable(#[from] io::Error),
    #[error("{CONFIG_FILE} is not valid: {0}")]
    Invalid(String),
}

/// What a project's `.agenthub/config.toml` says. Every part is optional.
///
/// ```toml
/// [verification]
/// max_fix_attempts = 3
///
/// [[gates]]
/// name = "test"
/// command = "cargo test"
/// timeout_secs = 300
/// required = true
///
/// [shared_env]
/// CARGO_TARGET_DIR = "D:/build/target"
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ProjectConfig {
    pub max_fix_attempts: Option<u32>,
    pub gates: Vec<Gate>,
    pub shared_env: Vec<(String, String)>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawConfig {
    verification: Option<RawVerification>,
    #[serde(default)]
    gates: Vec<RawGate>,
    #[serde(default)]
    shared_env: std::collections::BTreeMap<String, String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawVerification {
    max_fix_attempts: Option<u32>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawGate {
    name: String,
    command: String,
    timeout_secs: Option<u32>,
    required: Option<bool>,
}

/// `None` when the project has no file. A file that does not parse is an error: gates that were
/// silently ignored would let broken work through.
pub fn read_config(project_root: &Path) -> Result<Option<ProjectConfig>, ConfigError> {
    let text = match fs::read_to_string(project_root.join(CONFIG_FILE)) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error.into()),
    };
    parse_config(&text).map(Some)
}

fn parse_config(text: &str) -> Result<ProjectConfig, ConfigError> {
    let raw: RawConfig =
        toml::from_str(text).map_err(|error| ConfigError::Invalid(error.to_string()))?;
    let gates = raw
        .gates
        .into_iter()
        .map(|gate| {
            if gate.name.trim().is_empty() || gate.command.trim().is_empty() {
                return Err(ConfigError::Invalid(
                    "a gate needs a name and a command".into(),
                ));
            }
            Ok(Gate {
                name: gate.name,
                command: gate.command,
                timeout_secs: gate.timeout_secs.unwrap_or(DEFAULT_TIMEOUT_SECS),
                required: gate.required.unwrap_or(true),
            })
        })
        .collect::<Result<_, _>>()?;
    Ok(ProjectConfig {
        max_fix_attempts: raw
            .verification
            .and_then(|section| section.max_fix_attempts),
        gates,
        shared_env: raw.shared_env.into_iter().collect(),
    })
}

pub fn max_fix_attempts(config: Option<&ProjectConfig>) -> u32 {
    config
        .and_then(|config| config.max_fix_attempts)
        .unwrap_or(DEFAULT_MAX_FIX_ATTEMPTS)
}

/// The file wins, then what the app saved for the project, then what the folder shows.
pub fn resolve_gates(
    project_root: &Path,
    config: Option<&ProjectConfig>,
    saved: Vec<Gate>,
) -> Vec<Gate> {
    match config {
        Some(config) if !config.gates.is_empty() => config.gates.clone(),
        _ if !saved.is_empty() => saved,
        _ => detect_gates(project_root),
    }
}

/// The checks that the files of the project point to. Nothing is guessed from the name of a
/// folder: a project with no manifest has no gates until someone writes them.
pub fn detect_gates(project_root: &Path) -> Vec<Gate> {
    let mut gates = Vec::new();
    if project_root.join("Cargo.toml").is_file() {
        gates.push(gate("test", "cargo test"));
    } else if project_root.join("src-tauri/Cargo.toml").is_file() {
        gates.push(gate(
            "test",
            "cargo test --manifest-path src-tauri/Cargo.toml",
        ));
    }
    if let Ok(package) = fs::read_to_string(project_root.join("package.json")) {
        gates.extend(node_gates(project_root, &package));
    }
    gates
}

fn node_gates(project_root: &Path, package: &str) -> Vec<Gate> {
    let manager = if project_root.join("pnpm-lock.yaml").is_file() {
        "pnpm"
    } else if project_root.join("yarn.lock").is_file() {
        "yarn"
    } else {
        "npm run"
    };
    let scripts = serde_json::from_str::<serde_json::Value>(package)
        .ok()
        .and_then(|package| package.get("scripts").cloned());
    let has_script = |name: &str| {
        scripts
            .as_ref()
            .is_some_and(|scripts| scripts.get(name).is_some())
    };
    let mut gates = Vec::new();
    if project_root.join("tsconfig.json").is_file() {
        let command = match manager {
            "npm run" => "npx tsc --noEmit".to_owned(),
            manager => format!("{manager} tsc --noEmit"),
        };
        gates.push(gate("typecheck", &command));
    }
    for name in ["lint", "test"] {
        if has_script(name) {
            gates.push(gate(name, &format!("{manager} {name}")));
        }
    }
    gates
}

fn gate(name: &str, command: &str) -> Gate {
    Gate {
        name: name.to_owned(),
        command: command.to_owned(),
        timeout_secs: DEFAULT_TIMEOUT_SECS,
        required: true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_gates_attempts_and_environment() {
        let config = parse_config(
            r#"
            [verification]
            max_fix_attempts = 5

            [[gates]]
            name = "test"
            command = "cargo test"
            timeout_secs = 300

            [[gates]]
            name = "lint"
            command = "cargo clippy"
            required = false

            [shared_env]
            CARGO_TARGET_DIR = "/build"
            "#,
        )
        .unwrap();
        assert_eq!(config.max_fix_attempts, Some(5));
        assert_eq!(config.gates[0].timeout_secs, 300);
        assert!(config.gates[0].required);
        assert!(!config.gates[1].required);
        assert_eq!(config.gates[1].timeout_secs, 180);
        assert_eq!(
            config.shared_env,
            [("CARGO_TARGET_DIR".into(), "/build".into())]
        );
    }

    #[test]
    fn a_file_with_a_mistake_is_an_error() {
        for text in [
            "[[gates]]\nname = \"x\"",
            "[[gates]]\nname = \"\"\ncommand = \"x\"",
            "[verification]\nmax_fix_attempt = 1",
            "this is not toml",
        ] {
            assert!(parse_config(text).is_err(), "{text}");
        }
    }

    #[test]
    fn detects_the_gates_of_a_node_and_a_rust_project() {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path();
        assert!(detect_gates(root).is_empty());
        fs::write(
            root.join("package.json"),
            r#"{"scripts":{"test":"vitest","build":"x"}}"#,
        )
        .unwrap();
        fs::write(root.join("pnpm-lock.yaml"), "").unwrap();
        fs::write(root.join("tsconfig.json"), "{}").unwrap();
        fs::create_dir(root.join("src-tauri")).unwrap();
        fs::write(root.join("src-tauri/Cargo.toml"), "").unwrap();
        let commands: Vec<String> = detect_gates(root)
            .into_iter()
            .map(|gate| gate.command)
            .collect();
        assert_eq!(
            commands,
            [
                "cargo test --manifest-path src-tauri/Cargo.toml",
                "pnpm tsc --noEmit",
                "pnpm test"
            ]
        );
    }

    #[test]
    fn the_file_wins_over_what_was_saved_and_detected() {
        let directory = tempfile::tempdir().unwrap();
        fs::write(directory.path().join("Cargo.toml"), "").unwrap();
        let from_file = ProjectConfig {
            gates: vec![gate("a", "make a")],
            ..Default::default()
        };
        let saved = vec![gate("b", "make b")];
        let pick = |config: Option<&ProjectConfig>, saved: Vec<Gate>| {
            resolve_gates(directory.path(), config, saved)[0]
                .name
                .clone()
        };
        assert_eq!(pick(Some(&from_file), saved.clone()), "a");
        assert_eq!(pick(None, saved), "b");
        assert_eq!(pick(None, Vec::new()), "test");
        assert_eq!(max_fix_attempts(None), 3);
    }
}
