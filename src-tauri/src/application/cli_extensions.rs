//! What each CLI brings besides the tools of this app: skills, plugins and MCP servers.
//!
//! The CLIs already load them on their own (the Claude adapter reads the user, project and local
//! settings), so the app only reads the same files to show them. Paths follow the docs of each CLI:
//! code.claude.com/docs and antigravity.google/docs/skills.

use std::{
    collections::HashSet,
    fs,
    io::{self, ErrorKind},
    path::{Path, PathBuf},
};

use serde_json::{Map, Value};

use crate::domain::{
    agent::Provider,
    project::ProjectId,
    repositories::{ProjectRepository, RepositoryError},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExtensionKind {
    Skill,
    Plugin,
    McpServer,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExtensionOrigin {
    User,
    Project,
    Plugin(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CliExtension {
    pub provider: Provider,
    pub kind: ExtensionKind,
    pub name: String,
    pub description: Option<String>,
    pub origin: ExtensionOrigin,
}

/// A file that exists but could not be read. The rest is still listed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnreadableSource {
    pub path: PathBuf,
    pub reason: String,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct CliExtensions {
    pub extensions: Vec<CliExtension>,
    pub unreadable: Vec<UnreadableSource>,
}

#[derive(Debug, thiserror::Error)]
pub enum CliExtensionsError {
    #[error("project not found")]
    ProjectNotFound,
    #[error(transparent)]
    Repository(#[from] RepositoryError),
}

pub fn list_cli_extensions(
    projects: &impl ProjectRepository,
    project_id: ProjectId,
    home: &Path,
) -> Result<CliExtensions, CliExtensionsError> {
    let project = projects
        .find(project_id)?
        .ok_or(CliExtensionsError::ProjectNotFound)?;
    let mut found = Found::default();
    read_claude(&mut found, home, project.path());
    read_antigravity(&mut found, home, project.path());
    Ok(found.into_result())
}

#[derive(Default)]
struct Found {
    extensions: Vec<CliExtension>,
    unreadable: Vec<UnreadableSource>,
    /// The CLIs load the first skill or server of a name and ignore the next ones.
    seen: HashSet<(Provider, u8, String)>,
}

impl Found {
    fn add(
        &mut self,
        provider: Provider,
        kind: ExtensionKind,
        entry: Entry,
        origin: &ExtensionOrigin,
    ) {
        if !self.seen.insert((provider, kind as u8, entry.name.clone())) {
            return;
        }
        self.extensions.push(CliExtension {
            provider,
            kind,
            name: entry.name,
            description: entry.description,
            origin: origin.clone(),
        });
    }

    fn fail(&mut self, path: &Path, reason: impl ToString) {
        self.unreadable.push(UnreadableSource {
            path: path.to_owned(),
            reason: reason.to_string(),
        });
    }

    fn into_result(self) -> CliExtensions {
        CliExtensions {
            extensions: self.extensions,
            unreadable: self.unreadable,
        }
    }
}

struct Entry {
    name: String,
    description: Option<String>,
}

fn read_claude(found: &mut Found, home: &Path, project: &Path) {
    let claude = Provider::Claude;
    let user = home.join(".claude");
    let local = project.join(".claude");
    read_skills(
        found,
        claude,
        &local.join("skills"),
        &ExtensionOrigin::Project,
    );
    read_commands(
        found,
        claude,
        &local.join("commands"),
        &ExtensionOrigin::Project,
    );
    read_skills(found, claude, &user.join("skills"), &ExtensionOrigin::User);
    read_commands(
        found,
        claude,
        &user.join("commands"),
        &ExtensionOrigin::User,
    );

    let config = read_json(found, &home.join(".claude.json"));
    let local_servers = config
        .as_ref()
        .and_then(|config| config.get("projects"))
        .and_then(Value::as_object)
        .and_then(|projects| find_project_entry(projects, project))
        .and_then(|entry| entry.get("mcpServers"));
    add_servers(found, claude, local_servers, &ExtensionOrigin::Project);
    let shared = read_json(found, &project.join(".mcp.json"));
    add_servers(
        found,
        claude,
        servers_of(shared.as_ref()),
        &ExtensionOrigin::Project,
    );
    let user_servers = config.as_ref().and_then(|config| config.get("mcpServers"));
    add_servers(found, claude, user_servers, &ExtensionOrigin::User);

    for (name, folder) in enabled_claude_plugins(found, home, project) {
        found.add(
            claude,
            ExtensionKind::Plugin,
            Entry {
                name: name.clone(),
                description: None,
            },
            &ExtensionOrigin::User,
        );
        let origin = ExtensionOrigin::Plugin(name);
        read_skills(found, claude, &folder.join("skills"), &origin);
        read_commands(found, claude, &folder.join("commands"), &origin);
        let servers = read_json(found, &folder.join(".mcp.json"));
        add_servers(found, claude, servers_of(servers.as_ref()), &origin);
    }
}

/// Installed plugins that some settings file turns on. Keys look like `name@marketplace`.
fn enabled_claude_plugins(
    found: &mut Found,
    home: &Path,
    project: &Path,
) -> Vec<(String, PathBuf)> {
    let settings = [
        home.join(".claude").join("settings.json"),
        project.join(".claude").join("settings.json"),
        project.join(".claude").join("settings.local.json"),
    ];
    // Later files win, as in Claude Code: local over project over user.
    let mut enabled = Map::new();
    for path in settings {
        let Some(Value::Object(plugins)) =
            read_json(found, &path).and_then(|s| s.get("enabledPlugins").cloned())
        else {
            continue;
        };
        enabled.extend(plugins);
    }
    let installed = read_json(
        found,
        &home
            .join(".claude")
            .join("plugins")
            .join("installed_plugins.json"),
    );
    let Some(installed) = installed
        .as_ref()
        .and_then(|file| file.get("plugins"))
        .and_then(Value::as_object)
    else {
        return Vec::new();
    };
    let mut plugins = Vec::new();
    for (key, installs) in installed {
        if enabled.get(key) != Some(&Value::Bool(true)) {
            continue;
        }
        let Some(folder) = install_folder(installs, project) else {
            continue;
        };
        let name = key.split('@').next().unwrap_or(key).to_owned();
        plugins.push((name, folder));
    }
    plugins
}

/// Version 2 of the file lists one install per scope; version 1 kept a single object.
fn install_folder(installs: &Value, project: &Path) -> Option<PathBuf> {
    let installs = match installs {
        Value::Array(installs) => installs.iter().collect::<Vec<_>>(),
        install => vec![install],
    };
    installs
        .into_iter()
        .find(
            |install| match install.get("projectPath").and_then(Value::as_str) {
                Some(path) => same_path(Path::new(path), project),
                None => true,
            },
        )
        .and_then(|install| install.get("installPath"))
        .and_then(Value::as_str)
        .map(PathBuf::from)
}

fn read_antigravity(found: &mut Found, home: &Path, project: &Path) {
    let antigravity = Provider::Antigravity;
    let gemini = home.join(".gemini");
    read_skills(
        found,
        antigravity,
        &project.join(".agents").join("skills"),
        &ExtensionOrigin::Project,
    );
    for folder in [
        gemini.join("config").join("skills"),
        home.join(".agents").join("skills"),
        gemini.join("antigravity-cli").join("skills"),
        gemini.join("skills"),
    ] {
        read_skills(found, antigravity, &folder, &ExtensionOrigin::User);
    }
    let config = read_json(found, &gemini.join("config").join("mcp_config.json"));
    add_servers(
        found,
        antigravity,
        servers_of(config.as_ref()),
        &ExtensionOrigin::User,
    );

    for folder in subfolders(found, &gemini.join("config").join("plugins")) {
        let manifest = read_json(found, &folder.join("plugin.json")).or_else(|| {
            read_json(
                found,
                &folder.join(".antigravity-plugin").join("plugin.json"),
            )
        });
        let folder_name = folder
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        let text = |key: &str| {
            manifest
                .as_ref()
                .and_then(|m| m.get(key))
                .and_then(Value::as_str)
                .map(str::to_owned)
        };
        let name = text("name").unwrap_or(folder_name);
        let description = text("description");
        found.add(
            antigravity,
            ExtensionKind::Plugin,
            Entry {
                name: name.clone(),
                description,
            },
            &ExtensionOrigin::User,
        );
        read_skills(
            found,
            antigravity,
            &folder.join("skills"),
            &ExtensionOrigin::Plugin(name),
        );
    }
}

/// Each skill is a folder with a `SKILL.md`, whose front matter names and describes it.
fn read_skills(found: &mut Found, provider: Provider, folder: &Path, origin: &ExtensionOrigin) {
    for skill in subfolders(found, folder) {
        let file = skill.join("SKILL.md");
        let Some(text) = read_text(found, &file) else {
            continue;
        };
        let fallback = skill
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        found.add(
            provider,
            ExtensionKind::Skill,
            front_matter(&text, fallback),
            origin,
        );
    }
}

/// Claude Code calls them commands, but they work as skills: `/name` or by the agent.
fn read_commands(found: &mut Found, provider: Provider, folder: &Path, origin: &ExtensionOrigin) {
    let Some(entries) = read_folder(found, folder) else {
        return;
    };
    for path in entries {
        if path.extension().is_none_or(|extension| extension != "md") {
            continue;
        }
        let Some(text) = read_text(found, &path) else {
            continue;
        };
        let fallback = path
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        found.add(
            provider,
            ExtensionKind::Skill,
            front_matter(&text, fallback),
            origin,
        );
    }
}

/// `.mcp.json` keeps them under `mcpServers`; some plugins write the servers at the top.
fn servers_of(file: Option<&Value>) -> Option<&Value> {
    file.map(|file| file.get("mcpServers").unwrap_or(file))
}

fn add_servers(
    found: &mut Found,
    provider: Provider,
    servers: Option<&Value>,
    origin: &ExtensionOrigin,
) {
    let Some(servers) = servers.and_then(Value::as_object) else {
        return;
    };
    for (name, server) in servers {
        if server.get("disabled") == Some(&Value::Bool(true)) {
            continue;
        }
        found.add(
            provider,
            ExtensionKind::McpServer,
            Entry {
                name: name.clone(),
                description: None,
            },
            origin,
        );
    }
}

fn front_matter(text: &str, fallback: String) -> Entry {
    let mut entry = Entry {
        name: fallback,
        description: None,
    };
    let mut lines = text.lines();
    if lines.next().map(str::trim) != Some("---") {
        return entry;
    }
    let lines: Vec<&str> = lines.take_while(|line| line.trim() != "---").collect();
    for (index, line) in lines.iter().enumerate() {
        let Some((key, value)) = line.split_once(':') else {
            continue;
        };
        let value = match value.trim() {
            // A folded or literal block: the indented lines below are the value.
            ">" | "|" | ">-" | "|-" => block_value(&lines[index + 1..]),
            value => unquote(value).to_owned(),
        };
        if value.is_empty() {
            continue;
        }
        match key.trim() {
            "name" => entry.name = value,
            "description" => entry.description = Some(value),
            _ => {}
        }
    }
    entry
}

fn block_value(lines: &[&str]) -> String {
    lines
        .iter()
        .take_while(|line| line.starts_with(' ') || line.starts_with('\t'))
        .map(|line| line.trim())
        .collect::<Vec<_>>()
        .join(" ")
}

fn unquote(value: &str) -> &str {
    let quoted = |quote| value.len() >= 2 && value.starts_with(quote) && value.ends_with(quote);
    if quoted('"') || quoted('\'') {
        return &value[1..value.len() - 1];
    }
    value
}

/// Windows paths may come with either separator and any letter case in the drive.
fn same_path(a: &Path, b: &Path) -> bool {
    let normal = |path: &Path| {
        path.to_string_lossy()
            .replace('\\', "/")
            .trim_end_matches('/')
            .to_lowercase()
    };
    normal(a) == normal(b)
}

fn find_project_entry<'a>(projects: &'a Map<String, Value>, project: &Path) -> Option<&'a Value> {
    projects
        .iter()
        .find(|(path, _)| same_path(Path::new(path), project))
        .map(|(_, entry)| entry)
}

fn subfolders(found: &mut Found, folder: &Path) -> Vec<PathBuf> {
    read_folder(found, folder)
        .unwrap_or_default()
        .into_iter()
        .filter(|path| path.is_dir())
        .collect()
}

/// A missing folder only means that nothing was installed there.
fn read_folder(found: &mut Found, folder: &Path) -> Option<Vec<PathBuf>> {
    let entries = match fs::read_dir(folder) {
        Err(error) if error.kind() == ErrorKind::NotFound => return None,
        Err(error) => {
            found.fail(folder, error);
            return None;
        }
        Ok(entries) => entries,
    };
    let mut paths: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .collect();
    paths.sort();
    Some(paths)
}

fn read_text(found: &mut Found, path: &Path) -> Option<String> {
    match fs::read_to_string(path) {
        Ok(text) => Some(text),
        Err(error) if error.kind() == ErrorKind::NotFound => None,
        Err(error) => {
            found.fail(path, error);
            None
        }
    }
}

fn read_json(found: &mut Found, path: &Path) -> Option<Value> {
    let text = read_text(found, path)?;
    // A CLI may create the file empty; that means no entries, not a broken file.
    if text.trim().is_empty() {
        return None;
    }
    match serde_json::from_str(&text) {
        Ok(value) => Some(value),
        Err(error) => {
            found.fail(path, io::Error::new(ErrorKind::InvalidData, error));
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(path: PathBuf, text: &str) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    fn names(
        found: &CliExtensions,
        provider: Provider,
        kind: ExtensionKind,
    ) -> Vec<(&str, &ExtensionOrigin)> {
        found
            .extensions
            .iter()
            .filter(|e| e.provider == provider && e.kind == kind)
            .map(|e| (e.name.as_str(), &e.origin))
            .collect()
    }

    fn read(home: &Path, project: &Path) -> CliExtensions {
        let mut found = Found::default();
        read_claude(&mut found, home, project);
        read_antigravity(&mut found, home, project);
        found.into_result()
    }

    #[test]
    fn lists_the_skills_plugins_and_servers_of_claude() {
        let home = tempfile::tempdir().unwrap();
        let project = tempfile::tempdir().unwrap();
        let (home, project) = (home.path(), project.path());
        write(
            home.join(".claude")
                .join("skills")
                .join("review")
                .join("SKILL.md"),
            "---\nname: review\ndescription: \"Reviews a diff\"\n---\nSteps",
        );
        write(
            project
                .join(".claude")
                .join("skills")
                .join("deploy")
                .join("SKILL.md"),
            "---\ndescription: >\n  Ships the app\n  to production\n---\n",
        );
        let plugin = home.join("plugins").join("cache").join("docs");
        write(
            plugin.join("skills").join("write-doc").join("SKILL.md"),
            "---\nname: write-doc\n---\n",
        );
        write(
            plugin.join(".mcp.json"),
            r#"{"mcpServers":{"notion":{"command":"npx"}}}"#,
        );
        let installed = json_with_path("docs@market", &plugin);
        write(
            home.join(".claude")
                .join("plugins")
                .join("installed_plugins.json"),
            &installed,
        );
        write(
            home.join(".claude").join("settings.json"),
            r#"{"enabledPlugins":{"docs@market":true,"off@market":false}}"#,
        );
        let project_key = project.display().to_string().replace('\\', "/");
        let config = serde_json::json!({
            "mcpServers": {"github": {"command": "gh"}},
            "projects": {project_key: {"mcpServers": {"postgres": {"command": "pg"}}}},
        });
        write(home.join(".claude.json"), &config.to_string());

        let found = read(home, project);

        let plugin_origin = ExtensionOrigin::Plugin("docs".into());
        assert_eq!(
            names(&found, Provider::Claude, ExtensionKind::Skill),
            [
                ("deploy", &ExtensionOrigin::Project),
                ("review", &ExtensionOrigin::User),
                ("write-doc", &plugin_origin)
            ]
        );
        assert_eq!(
            names(&found, Provider::Claude, ExtensionKind::Plugin),
            [("docs", &ExtensionOrigin::User)]
        );
        assert_eq!(
            names(&found, Provider::Claude, ExtensionKind::McpServer),
            [
                ("postgres", &ExtensionOrigin::Project),
                ("github", &ExtensionOrigin::User),
                ("notion", &plugin_origin)
            ]
        );
        let deploy = found
            .extensions
            .iter()
            .find(|e| e.name == "deploy")
            .unwrap();
        assert_eq!(
            deploy.description.as_deref(),
            Some("Ships the app to production")
        );
        assert!(found.unreadable.is_empty());
    }

    fn json_with_path(key: &str, folder: &Path) -> String {
        serde_json::json!({"version": 2, "plugins": {key: [{"scope": "user", "installPath": folder}]}}).to_string()
    }

    #[test]
    fn lists_the_skills_plugins_and_servers_of_antigravity() {
        let home = tempfile::tempdir().unwrap();
        let project = tempfile::tempdir().unwrap();
        let (home, project) = (home.path(), project.path());
        write(
            project
                .join(".agents")
                .join("skills")
                .join("lint")
                .join("SKILL.md"),
            "---\ndescription: Lints\n---\n",
        );
        write(
            home.join(".gemini")
                .join("skills")
                .join("lint")
                .join("SKILL.md"),
            "---\ndescription: Shadowed\n---\n",
        );
        write(
            home.join(".gemini")
                .join("config")
                .join("skills")
                .join("plan")
                .join("SKILL.md"),
            "no front matter",
        );
        write(
            home.join(".gemini").join("config").join("mcp_config.json"),
            r#"{"mcpServers":{"fs":{"command":"x"},"old":{"command":"y","disabled":true}}}"#,
        );
        write(
            home.join(".gemini")
                .join("config")
                .join("plugins")
                .join("cloud")
                .join("plugin.json"),
            r#"{"name":"google-cloud","description":"GCP tools"}"#,
        );
        write(
            home.join(".gemini")
                .join("config")
                .join("plugins")
                .join("cloud")
                .join("skills")
                .join("deploy-run")
                .join("SKILL.md"),
            "---\nname: deploy-run\n---\n",
        );

        let found = read(home, project);

        let skills = names(&found, Provider::Antigravity, ExtensionKind::Skill);
        let plugin_origin = ExtensionOrigin::Plugin("google-cloud".into());
        assert_eq!(
            skills,
            [
                ("lint", &ExtensionOrigin::Project),
                ("plan", &ExtensionOrigin::User),
                ("deploy-run", &plugin_origin)
            ]
        );
        assert_eq!(
            names(&found, Provider::Antigravity, ExtensionKind::McpServer),
            [("fs", &ExtensionOrigin::User)]
        );
        assert_eq!(
            names(&found, Provider::Antigravity, ExtensionKind::Plugin),
            [("google-cloud", &ExtensionOrigin::User)]
        );
    }

    #[test]
    fn reports_a_broken_file_and_keeps_the_rest() {
        let home = tempfile::tempdir().unwrap();
        let project = tempfile::tempdir().unwrap();
        write(home.path().join(".claude.json"), "{ not json");
        write(
            home.path()
                .join(".claude")
                .join("skills")
                .join("review")
                .join("SKILL.md"),
            "---\nname: review\n---\n",
        );

        let found = read(home.path(), project.path());

        assert_eq!(found.unreadable.len(), 1);
        assert!(found.unreadable[0].path.ends_with(".claude.json"));
        assert_eq!(
            names(&found, Provider::Claude, ExtensionKind::Skill).len(),
            1
        );
    }

    #[test]
    fn treats_an_empty_config_as_having_no_entries() {
        let home = tempfile::tempdir().unwrap();
        let project = tempfile::tempdir().unwrap();
        write(home.path().join(".gemini/config/mcp_config.json"), "");
        write(home.path().join(".claude.json"), "  \n");

        let found = read(home.path(), project.path());

        assert_eq!(found, CliExtensions::default());
    }

    #[test]
    fn finds_nothing_when_no_cli_was_set_up() {
        let home = tempfile::tempdir().unwrap();
        let project = tempfile::tempdir().unwrap();
        assert_eq!(read(home.path(), project.path()), CliExtensions::default());
    }
}
