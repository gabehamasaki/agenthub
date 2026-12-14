use std::{
    collections::HashMap,
    path::Path,
    sync::{Arc, Mutex, MutexGuard},
    time::Duration,
};

use serde::Deserialize;
use tokio_util::sync::CancellationToken;

use super::{
    hire_team::{HireTeamError, NewMember, build_agents},
    ports::{
        AgentRuntime, PermissionQuestion, PlanAccounts, RuntimeError, TurnObserver, TurnOutcome,
        TurnRequest, TurnUpdate,
    },
    project_files::list_project_files,
};
use crate::domain::{
    agent::{AgentProfile, Outfit, Provider},
    agent_name::suggest_name,
    project::{Project, ProjectId},
    repositories::{AgentRepository, ProjectRepository, RepositoryError},
};

const ROLE: &str = "You set up teams of coding agents. You look at a software project and decide \
which roles would help its owner the most. You only read: never create, change or delete files, \
and never run commands that do.";

/// Someone the scout suggests for the team, and why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
    pub member: NewMember,
    pub reason: String,
}

#[derive(Debug, thiserror::Error)]
pub enum ProposeTeamError {
    #[error("project not found")]
    ProjectNotFound,
    #[error("the project is already being scanned")]
    AlreadyScanning,
    #[error("could not list the project files: {0}")]
    UnreadableDirectory(#[from] std::io::Error),
    #[error("the scan was cancelled")]
    Cancelled,
    #[error("the CLI stopped at its token or request limit")]
    LimitReached,
    #[error("the agent did not answer with a valid team: {0}")]
    InvalidAnswer(String),
    #[error(transparent)]
    Runtime(#[from] RuntimeError),
    #[error(transparent)]
    Repository(#[from] RepositoryError),
}

/// Sends an agent to read a project and suggest a team for it.
pub struct TeamScout<R, A> {
    runtime: R,
    accounts: A,
    scans: Mutex<HashMap<ProjectId, CancellationToken>>,
}

impl<R: AgentRuntime, A: PlanAccounts> TeamScout<R, A> {
    pub fn new(runtime: R, accounts: A) -> Self {
        Self {
            runtime,
            accounts,
            scans: Mutex::default(),
        }
    }

    /// Saves nothing: the user reviews the candidates before hiring them.
    pub async fn propose_team(
        &self,
        store: &(impl ProjectRepository + AgentRepository),
        project_id: ProjectId,
        provider: Provider,
    ) -> Result<Vec<Candidate>, ProposeTeamError> {
        let project =
            ProjectRepository::find(store, project_id)?.ok_or(ProposeTeamError::ProjectNotFound)?;
        let ceo_name = store.find_ceo()?.map(|ceo| ceo.profile().name.clone());
        let cancel = CancellationToken::new();
        {
            let mut scans = self.scans();
            if scans.contains_key(&project_id) {
                return Err(ProposeTeamError::AlreadyScanning);
            }
            scans.insert(project_id, cancel.clone());
        }
        let candidates = self.scan(&project, provider, ceo_name, cancel).await;
        self.scans().remove(&project_id);
        candidates
    }

    pub fn cancel(&self, project_id: ProjectId) {
        if let Some(cancel) = self.scans().get(&project_id) {
            cancel.cancel();
        }
    }

    /// Cancels every scan and waits for the agents' processes to end.
    pub async fn shut_down(&self) {
        for cancel in self.scans().values() {
            cancel.cancel();
        }
        while !self.scans().is_empty() {
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    }

    async fn scan(
        &self,
        project: &Project,
        provider: Provider,
        ceo_name: Option<String>,
        cancel: CancellationToken,
    ) -> Result<Vec<Candidate>, ProposeTeamError> {
        let providers = tokio::select! {
            providers = self.usable_providers(provider) => providers,
            () = cancel.cancelled() => return Err(ProposeTeamError::Cancelled),
        };
        let files = list_project_files(project.path(), |_| true)?;
        let request = TurnRequest {
            provider,
            model: None,
            directory: project.path().to_owned(),
            role_instructions: ROLE.into(),
            session_id: None,
            prompt: scan_prompt(project.path(), &files, &providers),
        };
        let listener = Arc::new(AnswerListener::default());
        let outcome = self
            .runtime
            .run_turn(request, cancel.clone(), Arc::clone(&listener))
            .await;
        if cancel.is_cancelled() {
            return Err(ProposeTeamError::Cancelled);
        }
        match outcome? {
            TurnOutcome::Completed => {
                read_candidates(&listener.answer(), project, &providers, ceo_name)
            }
            TurnOutcome::Cancelled => Err(ProposeTeamError::Cancelled),
            TurnOutcome::LimitReached => Err(ProposeTeamError::LimitReached),
            TurnOutcome::Refused => Err(ProposeTeamError::InvalidAnswer("it refused".into())),
        }
    }

    /// The CLI that scans, plus the other one when the user can use it.
    async fn usable_providers(&self, scanning: Provider) -> Vec<Provider> {
        let other = match scanning {
            Provider::Claude => Provider::Antigravity,
            Provider::Antigravity => Provider::Claude,
        };
        match self.accounts.limits(other).await {
            Err(RuntimeError::ProgramNotFound(_) | RuntimeError::LoginRequired) => vec![scanning],
            // Not knowing the limits does not keep the CLI from working.
            Ok(_) | Err(RuntimeError::ModelUnavailable(_) | RuntimeError::Unexpected(_)) => {
                vec![scanning, other]
            }
        }
    }

    fn scans(&self) -> MutexGuard<'_, HashMap<ProjectId, CancellationToken>> {
        self.scans.lock().expect("a scan operation panicked")
    }
}

fn scan_prompt(directory: &Path, files: &[String], providers: &[Provider]) -> String {
    let clis: Vec<_> = providers
        .iter()
        .map(|provider| format!("\"{}\"", provider_key(*provider)))
        .collect();
    let clis = clis.join(" or ");
    format!(
        "Read the project in {directory} and propose the team of agents that should work on it.\n\
         \n\
         Read the documentation, the manifests and a few representative source files and tests, \
         choosing from the list of files at the end. Be quick: this is an overview, not a review. \
         Never run terminal commands, not even ls, find, cat or git: they are denied and end your \
         turn. Use only your own tools for searching and reading files.\n\
         \n\
         Then propose from 2 to 5 agents. Prefer few agents with clear, separate responsibilities. \
         Exactly one of them leads the team and reports to nobody; everyone else reports, directly \
         or not, to the leader. Base every choice on what you saw in this project.\n\
         \n\
         Reply with the JSON alone, without comments or code fences, in this format:\n\
         {{\"agents\": [{{\"key\": \"lead\", \"role\": \"...\", \"instructions\": \"...\", \
         \"outfit\": \"leader\", \"cli\": \"{first}\", \"reportsTo\": null, \"reason\": \"...\"}}]}}\n\
         \n\
         - key: short unique identifier, used by reportsTo.\n\
         - role: job title with at most 4 words.\n\
         - instructions: what the agent is responsible for, how to work in this project (real \
         commands, folders and conventions) and what to avoid, in at most 120 words.\n\
         - outfit: \"leader\", \"dev\", \"qa\" or \"designer\".\n\
         - cli: {clis}.\n\
         - reason: one sentence telling the user why this project needs this agent.\n\
         \n\
         Write role, instructions and reason in Brazilian Portuguese. Do not name the agents.\n\
         \n\
         Files, without dependencies and build results (a long list is cut):\n{files}",
        directory = directory.display(),
        first = provider_key(providers[0]),
        files = files.join("\n"),
    )
}

fn provider_key(provider: Provider) -> &'static str {
    match provider {
        Provider::Claude => "claude",
        Provider::Antigravity => "antigravity",
    }
}

#[derive(Deserialize)]
struct Answer {
    agents: Vec<AnsweredAgent>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct AnsweredAgent {
    key: String,
    role: String,
    instructions: String,
    outfit: AnsweredOutfit,
    cli: String,
    reports_to: Option<String>,
    reason: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum AnsweredOutfit {
    Leader,
    Dev,
    Qa,
    Designer,
}

fn read_candidates(
    answer: &str,
    project: &Project,
    providers: &[Provider],
    ceo_name: Option<String>,
) -> Result<Vec<Candidate>, ProposeTeamError> {
    let invalid = |detail: String| ProposeTeamError::InvalidAnswer(detail);
    // Models sometimes wrap the JSON in a code fence or a sentence, even when told not to.
    let json = answer
        .find('{')
        .zip(answer.rfind('}'))
        .and_then(|(start, end)| answer.get(start..=end))
        .ok_or_else(|| invalid("no JSON in the answer".into()))?;
    let answer: Answer = serde_json::from_str(json).map_err(|error| invalid(error.to_string()))?;
    if answer.agents.is_empty() {
        return Err(invalid("the team is empty".into()));
    }

    let mut names: Vec<String> = ceo_name.into_iter().collect();
    let mut candidates = Vec::new();
    for agent in answer.agents {
        let provider = providers
            .iter()
            .copied()
            .find(|provider| provider_key(*provider) == agent.cli)
            .ok_or_else(|| invalid(format!("unavailable CLI: {}", agent.cli)))?;
        let taken: Vec<&str> = names.iter().map(String::as_str).collect();
        let name = suggest_name(&taken);
        names.push(name.clone());
        candidates.push(Candidate {
            member: NewMember {
                key: agent.key,
                profile: AgentProfile {
                    name,
                    role_title: agent.role,
                    instructions: agent.instructions,
                    outfit: match agent.outfit {
                        AnsweredOutfit::Leader => Outfit::Leader,
                        AnsweredOutfit::Dev => Outfit::Dev,
                        AnsweredOutfit::Qa => Outfit::Qa,
                        AnsweredOutfit::Designer => Outfit::Designer,
                    },
                    provider,
                    model: None,
                },
                manager: agent.reports_to,
            },
            reason: agent.reason,
        });
    }
    let members = candidates.iter().map(|candidate| candidate.member.clone());
    build_agents(project.team_id(), members.collect())
        .map_err(|error: HireTeamError| invalid(error.to_string()))?;
    Ok(candidates)
}

/// Keeps the agent's final answer and denies everything that needs permission.
#[derive(Default)]
struct AnswerListener(Mutex<String>);

impl AnswerListener {
    fn answer(&self) -> MutexGuard<'_, String> {
        self.0.lock().expect("a scan update panicked")
    }
}

impl TurnObserver for AnswerListener {
    fn on_update(&self, update: TurnUpdate) {
        match update {
            TurnUpdate::Text(chunk) => self.answer().push_str(&chunk),
            // Whatever came before a tool call was not the final answer.
            TurnUpdate::Tool { .. } => self.answer().clear(),
            TurnUpdate::ChatOpened { .. } | TurnUpdate::ContextMeasured(_) => {}
        }
    }

    async fn ask_permission(&self, question: PermissionQuestion) -> Option<String> {
        question.reject_option()
    }
}
