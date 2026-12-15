//! Lists the models of each CLI. See `docs/acp-findings.md`.

use std::{env, path::PathBuf, process::Stdio, sync::Arc, time::Duration};

use agent_client_protocol::{
    AcpAgent, AcpAgentConfig, Agent, Client, Error,
    schema::ProtocolVersion,
    v1::{ConnectionTo, schema as acp},
};
use tokio::{process::Command, time::timeout};

use super::{
    acp::{ConfigOptions, find_program, find_select, runtime_error, set_option},
    process::windowless,
    sqlite::SqliteDatabase,
};
use crate::{
    application::ports::{Effort, Model, ModelCatalog, RuntimeError},
    domain::agent::Provider,
};

const TIMEOUT: Duration = Duration::from_secs(60);
/// Claude lists this besides the real models and levels. It is the same as not choosing.
const CLAUDE_DEFAULT: &str = "default";
/// The levels that Antigravity puts at the end of its model ids.
const ANTIGRAVITY_EFFORTS: [&str; 4] = ["low", "medium", "high", "xhigh"];

#[derive(Clone)]
pub struct CliModels {
    claude: PathBuf,
    antigravity: PathBuf,
}

impl Default for CliModels {
    fn default() -> Self {
        Self::new("claude-agent-acp".into(), "agy".into())
    }
}

impl CliModels {
    pub fn new(claude: PathBuf, antigravity: PathBuf) -> Self {
        Self {
            claude,
            antigravity,
        }
    }

    pub async fn list(&self, provider: Provider) -> Result<Vec<Model>, RuntimeError> {
        let program = match provider {
            Provider::Claude => &self.claude,
            Provider::Antigravity => &self.antigravity,
        };
        let Some(program) = find_program(program) else {
            return Err(RuntimeError::ProgramNotFound(program.display().to_string()));
        };
        let listing = async {
            match provider {
                Provider::Claude => claude_models(&program).await,
                Provider::Antigravity => antigravity_models(&program).await,
            }
        };
        let models = timeout(TIMEOUT, listing)
            .await
            .map_err(|_| RuntimeError::Unexpected("the CLI did not answer in time".into()))??;
        if models.is_empty() {
            return Err(RuntimeError::Unexpected("the CLI listed no models".into()));
        }
        Ok(models)
    }
}

/// Answers with the list kept in the database, so the CLI is asked only once per launch.
#[derive(Clone)]
pub struct CachedModels {
    cli: CliModels,
    database: Arc<SqliteDatabase>,
}

impl CachedModels {
    pub fn new(cli: CliModels, database: Arc<SqliteDatabase>) -> Self {
        Self { cli, database }
    }

    /// Asks the CLI and keeps its list. Returns the list only when it changed.
    pub async fn refresh(&self, provider: Provider) -> Result<Option<Vec<Model>>, RuntimeError> {
        let models = self.cli.list(provider).await?;
        if self.kept(provider)?.as_ref() == Some(&models) {
            return Ok(None);
        }
        self.database
            .keep_models(provider, &models)
            .map_err(|error| RuntimeError::Unexpected(error.to_string()))?;
        Ok(Some(models))
    }

    fn kept(&self, provider: Provider) -> Result<Option<Vec<Model>>, RuntimeError> {
        self.database
            .kept_models(provider)
            .map_err(|error| RuntimeError::Unexpected(error.to_string()))
    }
}

impl ModelCatalog for CachedModels {
    async fn list(&self, provider: Provider) -> Result<Vec<Model>, RuntimeError> {
        if let Some(models) = self.kept(provider)? {
            return Ok(models);
        }
        self.refresh(provider).await?;
        self.kept(provider)?
            .ok_or_else(|| RuntimeError::Unexpected("the CLI listed no models".into()))
    }
}

/// Opens a chat without sending any message: the levels of a model only show up once it is chosen.
async fn claude_models(program: &PathBuf) -> Result<Vec<Model>, RuntimeError> {
    Client
        .v1()
        .name("agenthub")
        .connect_with(
            AcpAgent::new(AcpAgentConfig::new(program)),
            async |connection: ConnectionTo<Agent>| read_claude_models(&connection).await,
        )
        .await
        .map_err(runtime_error)
}

async fn read_claude_models(connection: &ConnectionTo<Agent>) -> Result<Vec<Model>, Error> {
    connection
        .send_request(acp::InitializeRequest::new(ProtocolVersion::V1))
        .block_task()
        .await?;
    let chat = connection
        .send_request(acp::NewSessionRequest::new(env::temp_dir()))
        .block_task()
        .await?;
    let mut options = chat.config_options.unwrap_or_default();
    let mut models = Vec::new();
    for (id, name) in choices(&options, &acp::SessionConfigOptionCategory::Model) {
        let category = acp::SessionConfigOptionCategory::Model;
        options = set_option(connection, &chat.session_id, &options, &category, &id).await?;
        let efforts = choices(&options, &acp::SessionConfigOptionCategory::ThoughtLevel)
            .into_iter()
            .map(|(id, name)| Effort { id, name });
        models.push(Model {
            id,
            name,
            efforts: efforts.collect(),
        });
    }
    Ok(models)
}

fn choices(
    options: &ConfigOptions,
    category: &acp::SessionConfigOptionCategory,
) -> Vec<(String, String)> {
    let Some((_, select)) = find_select(options, category) else {
        return Vec::new();
    };
    let choices = match &select.options {
        acp::SessionConfigSelectOptions::Ungrouped(choices) => choices.clone(),
        acp::SessionConfigSelectOptions::Grouped(groups) => groups
            .iter()
            .flat_map(|group| group.options.clone())
            .collect(),
        _ => Vec::new(),
    };
    choices
        .into_iter()
        .map(|choice| (choice.value.to_string(), choice.name))
        .filter(|(id, _)| id != CLAUDE_DEFAULT)
        .collect()
}

/// Opening a chat would leave an empty conversation in the user's history, so this reads the
/// command made for people. It prints one line per model and level.
async fn antigravity_models(program: &PathBuf) -> Result<Vec<Model>, RuntimeError> {
    let output = Command::from(windowless(program))
        .arg("models")
        .stdin(Stdio::null())
        .kill_on_drop(true)
        .output()
        .await
        .map_err(|error| RuntimeError::Unexpected(error.to_string()))?;
    if !output.status.success() {
        let detail = String::from_utf8_lossy(&output.stderr).trim().to_owned();
        return Err(match detail.contains("sign in") {
            true => RuntimeError::LoginRequired,
            false => RuntimeError::Unexpected(detail),
        });
    }
    Ok(gemini_models(&String::from_utf8_lossy(&output.stdout)))
}

/// `gemini-4-neon-high<TAB>Gemini 4 Neon (High)` is the level `high` of `gemini-4-neon`.
/// Antigravity also lists Claude models, but the owner runs those on the Claude CLI.
fn gemini_models(listing: &str) -> Vec<Model> {
    let mut models: Vec<Model> = Vec::new();
    let lines = listing.lines().filter_map(|line| line.split_once('\t'));
    for (id, name) in lines.filter(|(id, _)| id.starts_with("gemini")) {
        let leveled = id.rsplit_once('-').zip(name.rsplit_once(" ("));
        let (model_id, model_name, effort) = match leveled {
            Some(((model_id, level), (model_name, _))) if ANTIGRAVITY_EFFORTS.contains(&level) => {
                (model_id, model_name, Some(level))
            }
            _ => (id, name, None),
        };
        let index = models
            .iter()
            .position(|model| model.id == model_id)
            .unwrap_or_else(|| {
                models.push(Model {
                    id: model_id.into(),
                    name: model_name.into(),
                    efforts: Vec::new(),
                });
                models.len() - 1
            });
        models[index].efforts.extend(effort.map(|level| Effort {
            id: level.into(),
            name: level.into(),
        }));
    }
    for model in &mut models {
        model.efforts.sort_by_key(|effort| {
            ANTIGRAVITY_EFFORTS
                .iter()
                .position(|level| *level == effort.id)
        });
    }
    models
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_only_the_gemini_models_of_antigravity() {
        let listing = "gemini-4-neon-low\tGemini 4 Neon (Low)\n\
                       gemini-4-neon-high\tGemini 4 Neon (High)\n\
                       claude-sonnet-5-5\tClaude Sonnet 5.5\n\
                       claude-opus-5-5-high\tClaude Opus 5.5 (High)\n";
        let models = gemini_models(listing);
        let ids: Vec<_> = models.iter().map(|model| model.id.as_str()).collect();
        assert_eq!(ids, ["gemini-4-neon"]);
        let efforts: Vec<_> = models[0]
            .efforts
            .iter()
            .map(|effort| effort.id.as_str())
            .collect();
        assert_eq!(efforts, ["low", "high"]);
    }
}
