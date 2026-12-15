//! The tools that the agents use to talk to the app. `infrastructure::hub_server` offers them
//! through MCP.

use std::{collections::HashMap, sync::Arc};

use serde::{Deserialize, de::DeserializeOwned};
use serde_json::{Value, json};
use uuid::Uuid;

use super::{
    describe_project::{DescribeProjectError, describe_project},
    hire_team::{HireTeamError, build_agents},
    ports::{Model, ModelCatalog, OfficeEvents, PlanAccounts, RuntimeError},
    project_files::list_project_files,
    prompts::{render, skills_for},
    task_runner::TaskRunnerError,
};
use crate::domain::{
    agent::{Agent, AgentId, AgentProfile, ModelChoice, Provider},
    agent_name::suggest_name,
    hiring::{Candidate, NewMember, Proposal},
    project::Project,
    repositories::{
        AgentRepository, ProjectRepository, PromptRepository, ProposalRepository, RepositoryError,
    },
    seat::Seat,
    team::Team,
};

const VIEW_PROJECT: &str = "view_project";
const LIST_FILES: &str = "list_files";
const USE_SKILL: &str = "use_skill";
const DESCRIBE_PROJECT: &str = "describe_project";
const REQUEST_HIRE: &str = "request_hire";
const DELEGATE_TASK: &str = "delegate_task";

/// Every tool of the hub, whoever may use it.
pub const TOOL_NAMES: &[&str] = &[
    VIEW_PROJECT,
    LIST_FILES,
    USE_SKILL,
    DESCRIBE_PROJECT,
    REQUEST_HIRE,
    DELEGATE_TASK,
];

pub struct HubTool {
    pub name: &'static str,
    pub description: String,
    /// JSON Schema of the arguments.
    pub input: Value,
}

#[derive(Debug, thiserror::Error)]
pub enum HubError {
    /// The agent reads the message and can correct the call.
    #[error("{0}")]
    Refused(String),
    #[error(transparent)]
    Repository(#[from] RepositoryError),
}

pub trait HubStore:
    ProjectRepository + AgentRepository + ProposalRepository + PromptRepository + Send + Sync + 'static
{
}

impl<T> HubStore for T where
    T: ProjectRepository
        + AgentRepository
        + ProposalRepository
        + PromptRepository
        + Send
        + Sync
        + 'static
{
}

/// Passes work to someone who answers to the agent of the seat.
pub trait Delegation: Send + Sync {
    fn delegate_task(
        &self,
        seat: Seat,
        to: AgentId,
        description: &str,
    ) -> Result<(), TaskRunnerError>;
}

pub struct Hub<S, A, M, E> {
    store: Arc<S>,
    accounts: A,
    models: M,
    events: E,
    delegation: Box<dyn Delegation>,
}

impl<S: HubStore, A: PlanAccounts, M: ModelCatalog, E: OfficeEvents> Hub<S, A, M, E> {
    pub fn new(
        store: Arc<S>,
        accounts: A,
        models: M,
        events: E,
        delegation: Box<dyn Delegation>,
    ) -> Self {
        Self {
            store,
            accounts,
            models,
            events,
            delegation,
        }
    }

    pub fn tools(&self, seat: Seat) -> Result<Vec<HubTool>, HubError> {
        let agent = self.agent(seat)?;
        let is_ceo = agent.is_ceo();
        let mut tools = vec![
            HubTool {
                name: VIEW_PROJECT,
                description: "Shows what this project is, who works on it and, for the CEO, the \
                              CLIs that can run new agents and the open hiring proposal."
                    .into(),
                input: json!({ "type": "object", "properties": {} }),
            },
            HubTool {
                name: LIST_FILES,
                description: "Lists the files of this project, without dependencies and build \
                              results. At most 400, from the root down. Use it instead of the \
                              terminal."
                    .into(),
                input: json!({ "type": "object", "properties": {} }),
            },
            HubTool {
                name: USE_SKILL,
                description: format!(
                    "Returns the steps of one of the owner's skills. Follow them. Skills:\n{}",
                    describe_skills(is_ceo)
                ),
                input: json!({
                    "type": "object",
                    "properties": {
                        "name": {
                            "type": "string",
                            "enum": skills_for(is_ceo).map(|skill| skill.id).collect::<Vec<_>>(),
                        },
                    },
                    "required": ["name"],
                }),
            },
        ];
        if is_ceo {
            tools.extend([describe_project_tool(), request_hire_tool()]);
        }
        let reports = self.reports_of(&agent, &self.project(seat)?)?;
        if !reports.is_empty() {
            tools.push(delegate_task_tool(&reports));
        }
        Ok(tools)
    }

    pub async fn call(&self, seat: Seat, name: &str, arguments: Value) -> Result<String, HubError> {
        let agent = self.agent(seat)?;
        let project = self.project(seat)?;
        match name {
            VIEW_PROJECT => self.view_project(&agent, &project).await,
            LIST_FILES => list_files(&project),
            USE_SKILL => self.use_skill(&agent, read_arguments(arguments)?),
            DELEGATE_TASK => self.delegate_task(&agent, &project, &read_arguments(arguments)?),
            DESCRIBE_PROJECT if agent.is_ceo() => {
                self.describe_project(&project, &read_arguments(arguments)?)
            }
            REQUEST_HIRE if agent.is_ceo() => {
                self.request_hire(&agent, &project, read_arguments(arguments)?)
                    .await
            }
            _ => Err(HubError::Refused(format!("unknown tool: {name}"))),
        }
    }

    fn agent(&self, seat: Seat) -> Result<Agent, HubError> {
        AgentRepository::find(&*self.store, seat.agent_id)?
            .ok_or_else(|| HubError::Refused("this agent no longer exists".into()))
    }

    fn project(&self, seat: Seat) -> Result<Project, HubError> {
        ProjectRepository::find(&*self.store, seat.project_id)?
            .ok_or_else(|| HubError::Refused("this project no longer exists".into()))
    }

    /// Who the agent may pass work to.
    fn reports_of(&self, agent: &Agent, project: &Project) -> Result<Vec<Agent>, HubError> {
        let mut team = self.store.list_by_team(project.team_id())?;
        team.retain(|member| member.answers_to(agent));
        Ok(team)
    }

    fn delegate_task(
        &self,
        agent: &Agent,
        project: &Project,
        input: &DelegationInput,
    ) -> Result<String, HubError> {
        let reports = self.reports_of(agent, project)?;
        let assignee = reports
            .iter()
            .find(|member| member.profile().name == input.to)
            .ok_or_else(|| HubError::Refused(format!("{} does not report to you", input.to)))?;
        self.delegation
            .delegate_task(Seat::of(agent, project), assignee.id(), &input.task)
            .map_err(|error| match error {
                TaskRunnerError::Repository(error) => HubError::Repository(error),
                error => HubError::Refused(error.to_string()),
            })?;
        Ok(format!(
            "{} has the task. End your turn when you have nothing else to pass on: you get a \
             message with the results once everyone finishes.",
            input.to
        ))
    }

    async fn view_project(&self, agent: &Agent, project: &Project) -> Result<String, HubError> {
        let team = self.store.list_by_team(project.team_id())?;
        let ceo = self.store.find_ceo()?;
        let name_of = |id| {
            team.iter()
                .find(|member| Some(member.id()) == id)
                .or(ceo.as_ref())
                .map(|member| member.profile().name.clone())
        };
        let members: Vec<_> = team
            .iter()
            .map(|member| {
                let profile = member.profile();
                json!({
                    "name": profile.name,
                    "role": profile.role_title,
                    "cli": provider_key(profile.provider),
                    "model": profile.model.as_ref().map(|choice| &choice.model),
                    "effort": profile.model.as_ref().and_then(|choice| choice.effort.as_ref()),
                    "reportsTo": name_of(member.reports_to()),
                    "instructions": profile.instructions,
                })
            })
            .collect();
        let description = project.brief().map(
            |brief| json!({ "kind": brief.kind(), "scope": brief.scope(), "tags": brief.tags() }),
        );
        let shared_with: Vec<_> = ProjectRepository::list(&*self.store)?
            .into_iter()
            .filter(|other| other.team_id() == project.team_id() && other.id() != project.id())
            .map(|other| other.name().to_owned())
            .collect();
        let mut view = json!({
            "project": project.name(),
            "teamAlsoWorksOn": shared_with,
            "description": description,
            "ceo": ceo.as_ref().map(|ceo| &ceo.profile().name),
            "team": members,
        });
        if agent.is_ceo() {
            let proposal = self.store.proposal_of(project.id())?;
            view["openProposalNewTeam"] = json!(proposal.new_team);
            let proposed = proposal
                .candidates
                .iter()
                .map(|Candidate { member, reason }| {
                    json!({
                        "key": member.key,
                        "role": member.profile.role_title,
                        "reportsTo": member.manager,
                        "reason": reason,
                    })
                });
            view["openProposal"] = proposed.collect();
            let mut clis = Vec::new();
            for provider in self.usable_providers(agent.profile().provider).await {
                clis.push(match self.models_to_hire(provider).await {
                    Ok(models) => {
                        json!({ "cli": provider_key(provider), "models": describe_models(&models) })
                    }
                    Err(error) => json!({
                        "cli": provider_key(provider),
                        "models": [],
                        "modelsError": format!("{error}. Leave model out for this CLI"),
                    }),
                });
            }
            view["availableClis"] = clis.into();
        }
        Ok(format!("{view:#}"))
    }

    fn use_skill(&self, agent: &Agent, input: SkillInput) -> Result<String, HubError> {
        let skill = skills_for(agent.is_ceo())
            .find(|skill| skill.id == input.name)
            .ok_or_else(|| HubError::Refused(format!("unknown skill: {}", input.name)))?;
        Ok(render(&*self.store, skill, &[])?)
    }

    fn describe_project(
        &self,
        project: &Project,
        input: &DescriptionInput,
    ) -> Result<String, HubError> {
        let DescriptionInput { kind, scope, tags } = input;
        let described =
            describe_project(&*self.store, project.id(), kind, scope, tags).map_err(|error| {
                match error {
                    DescribeProjectError::Repository(error) => HubError::Repository(error),
                    error => HubError::Refused(error.to_string()),
                }
            })?;
        self.events.project_changed(&described);
        Ok("Saved. The owner sees it and can correct it.".into())
    }

    /// Hires nobody: the user reviews the proposal first.
    async fn request_hire(
        &self,
        ceo: &Agent,
        project: &Project,
        input: HireInput,
    ) -> Result<String, HubError> {
        if input.agents.is_empty() {
            return Err(HubError::Refused("the proposal has nobody".into()));
        }
        let usable = self.usable_providers(ceo.profile().provider).await;
        let new_team = input
            .new_team
            .map(|name| name.trim().to_owned())
            .filter(|name| !name.is_empty());
        // People of a new team can only report to each other.
        let (team_id, team) = match &new_team {
            Some(name) => {
                let team =
                    Team::create(name).map_err(|error| HubError::Refused(error.to_string()))?;
                (team.id(), Vec::new())
            }
            None => (
                project.team_id(),
                self.store.list_by_team(project.team_id())?,
            ),
        };
        let mut catalogs = HashMap::new();
        for provider in usable.iter().copied() {
            let chooses_model = input
                .agents
                .iter()
                .any(|person| person.cli == provider_key(provider) && person.model.is_some());
            if !chooses_model {
                continue;
            }
            let models = self.models_to_hire(provider).await.map_err(|error| {
                HubError::Refused(format!(
                    "could not list the models: {error}. Leave model out"
                ))
            })?;
            catalogs.insert(provider, models);
        }
        let candidates = read_candidates(input.agents, ceo, &team, &usable, &catalogs)?;
        let members = candidates.iter().map(|candidate| candidate.member.clone());
        build_agents(team_id, &team, members.collect()).map_err(|error| match error {
            HireTeamError::Repository(error) => HubError::Repository(error),
            error => HubError::Refused(error.to_string()),
        })?;
        let proposal = Proposal {
            new_team,
            candidates,
        };
        self.store.save_proposal(project.id(), &proposal)?;
        self.events.proposal_changed(project.id());
        Ok("The owner is reviewing the proposal on screen. Nobody was hired yet.".into())
    }

    /// Antigravity also offers Claude models, but the owner keeps Claude for the Claude CLI and
    /// hires on Antigravity to use Gemini. When it lists no Gemini model, all of them stay.
    async fn models_to_hire(&self, provider: Provider) -> Result<Vec<Model>, RuntimeError> {
        let models = self.models.list(provider).await?;
        if provider != Provider::Antigravity {
            return Ok(models);
        }
        let (gemini, others): (Vec<Model>, Vec<Model>) = models
            .into_iter()
            .partition(|model| model.id.starts_with("gemini"));
        match gemini.is_empty() {
            true => Ok(others),
            false => Ok(gemini),
        }
    }

    /// The CLI that runs the CEO, plus the other one when the user can use it.
    async fn usable_providers(&self, own: Provider) -> Vec<Provider> {
        let other = match own {
            Provider::Claude => Provider::Antigravity,
            Provider::Antigravity => Provider::Claude,
        };
        match self.accounts.limits(other).await {
            Err(RuntimeError::ProgramNotFound(_) | RuntimeError::LoginRequired) => vec![own],
            // Not knowing the limits does not keep the CLI from working.
            Ok(_) | Err(RuntimeError::ModelUnavailable(_) | RuntimeError::Unexpected(_)) => {
                vec![own, other]
            }
        }
    }
}

pub(super) fn describe_skills(is_ceo: bool) -> String {
    let lines: Vec<_> = skills_for(is_ceo)
        .map(|skill| format!("  - {}: {}", skill.id, skill.description))
        .collect();
    lines.join("\n")
}

fn delegate_task_tool(reports: &[Agent]) -> HubTool {
    let names: Vec<_> = reports.iter().map(|agent| &agent.profile().name).collect();
    let people: Vec<_> = reports
        .iter()
        .map(|agent| {
            format!(
                "  - {}: {}",
                agent.profile().name,
                agent.profile().role_title
            )
        })
        .collect();
    HubTool {
        name: DELEGATE_TASK,
        description: format!(
            "Passes work to someone who reports to you, who does it in this project and may pass \
             parts on to their own team. Call it once for each task; different people work at the \
             same time. Then end your turn: you get the results in a new message when everyone \
             finishes. Never do meanwhile what you passed on. Who reports to you:\n{}",
            people.join("\n")
        ),
        input: json!({
            "type": "object",
            "properties": {
                "to": { "type": "string", "enum": names },
                "task": {
                    "type": "string",
                    "description": "What to do and how to know it is done. They do not see your \
                                    conversation, so include everything they need",
                },
            },
            "required": ["to", "task"],
        }),
    }
}

fn describe_project_tool() -> HubTool {
    HubTool {
        name: DESCRIBE_PROJECT,
        description: "Saves what this project is, replacing the previous description. The owner \
                      sees it and can correct it. Write in the owner's language."
            .into(),
        input: json!({
            "type": "object",
            "properties": {
                "kind": { "type": "string", "description": "What the project is, in a few words" },
                "scope": {
                    "type": "string",
                    "description": "Who it is for, what it does and what it leaves out",
                },
                "tags": { "type": "array", "items": { "type": "string" } },
            },
            "required": ["kind", "scope", "tags"],
        }),
    }
}

fn request_hire_tool() -> HubTool {
    HubTool {
        name: REQUEST_HIRE,
        description: "Proposes people for the team of this project. The owner reviews, edits and \
                      approves them on screen. Replaces the open proposal, so send everyone in \
                      one call. Do not name them: the app does. Write in the owner's language."
            .into(),
        input: json!({
            "type": "object",
            "properties": {
                "agents": {
                    "type": "array",
                    "items": {
                        "type": "object",
                        "properties": {
                            "key": {
                                "type": "string",
                                "description": "Short identifier, unique in this proposal",
                            },
                            "role": {
                                "type": "string",
                                "description": "Job title with at most 4 words",
                            },
                            "instructions": { "type": "string" },
                            "cli": { "type": "string", "enum": ["claude", "antigravity"] },
                            "model": {
                                "type": "string",
                                "description": "Id of one of the models that view_project lists \
                                                for this CLI. Leave out to use the CLI's default",
                            },
                            "effort": {
                                "type": "string",
                                "description": "Id of one of the efforts of that model. Leave \
                                                out for the model's default",
                            },
                            "reportsTo": {
                                "type": "string",
                                "description": "Key of someone in this proposal or name of \
                                                someone in the team. Leave out for who reports \
                                                to you",
                            },
                            "reason": {
                                "type": "string",
                                "description": "One sentence telling the owner why the project \
                                                needs this person",
                            },
                        },
                        "required": ["key", "role", "instructions", "cli", "reason"],
                    },
                },
                "newTeam": {
                    "type": "string",
                    "description": "Name of a new team for this project only, when its current \
                                    team also works on other projects and this one needs other \
                                    people. Its people report only to each other or to you",
                },
            },
            "required": ["agents"],
        }),
    }
}

#[derive(Deserialize)]
struct SkillInput {
    name: String,
}

#[derive(Deserialize)]
struct DelegationInput {
    to: String,
    task: String,
}

#[derive(Deserialize)]
struct DescriptionInput {
    kind: String,
    scope: String,
    tags: Vec<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct HireInput {
    agents: Vec<CandidateInput>,
    new_team: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CandidateInput {
    key: String,
    role: String,
    instructions: String,
    cli: String,
    model: Option<String>,
    effort: Option<String>,
    reports_to: Option<String>,
    reason: String,
}

fn read_arguments<T: DeserializeOwned>(arguments: Value) -> Result<T, HubError> {
    serde_json::from_value(arguments).map_err(|error| HubError::Refused(error.to_string()))
}

fn read_candidates(
    proposed: Vec<CandidateInput>,
    ceo: &Agent,
    team: &[Agent],
    usable: &[Provider],
    catalogs: &HashMap<Provider, Vec<Model>>,
) -> Result<Vec<Candidate>, HubError> {
    let mut names: Vec<String> = team
        .iter()
        .chain([ceo])
        .map(|agent| agent.profile().name.clone())
        .collect();
    // The keys of the agent repeat between proposals, and the screen tells candidates apart by them.
    let mut keys = HashMap::new();
    for person in &proposed {
        let key = Uuid::new_v4().to_string();
        if keys.insert(person.key.clone(), key).is_some() {
            return Err(HubError::Refused(format!("repeated key: {}", person.key)));
        }
    }
    let manager_of = |reports_to: &str| {
        if let Some(key) = keys.get(reports_to) {
            return Ok(Some(key.clone()));
        }
        if reports_to == ceo.profile().name {
            return Ok(None);
        }
        team.iter()
            .find(|member| member.profile().name == reports_to)
            .map(|member| Some(member.id().0.to_string()))
            .ok_or_else(|| HubError::Refused(format!("nobody is called {reports_to}")))
    };
    let mut candidates = Vec::new();
    for person in proposed {
        let provider = usable
            .iter()
            .copied()
            .find(|provider| provider_key(*provider) == person.cli)
            .ok_or_else(|| HubError::Refused(format!("unavailable CLI: {}", person.cli)))?;
        let taken: Vec<&str> = names.iter().map(String::as_str).collect();
        let name = suggest_name(&taken);
        names.push(name.clone());
        let model = choose_model(&person, catalogs.get(&provider))?;
        let manager = match person.reports_to.as_deref() {
            None | Some("") => None,
            Some(reports_to) => manager_of(reports_to)?,
        };
        candidates.push(Candidate {
            member: NewMember {
                key: keys[&person.key].clone(),
                profile: AgentProfile {
                    name,
                    role_title: person.role,
                    instructions: person.instructions,
                    outfit: None,
                    provider,
                    model,
                    voice: None,
                },
                manager,
            },
            reason: person.reason,
        });
    }
    Ok(candidates)
}

fn choose_model(
    person: &CandidateInput,
    catalog: Option<&Vec<Model>>,
) -> Result<Option<ModelChoice>, HubError> {
    let Some(id) = &person.model else {
        if person.effort.is_some() {
            return Err(HubError::Refused("an effort needs a model".into()));
        }
        return Ok(None);
    };
    let model = catalog
        .into_iter()
        .flatten()
        .find(|model| &model.id == id)
        .ok_or_else(|| HubError::Refused(format!("{} has no model {id}", person.cli)))?;
    let Some(effort) = &person.effort else {
        return Ok(Some(ModelChoice {
            model: id.clone(),
            effort: None,
        }));
    };
    if !model.efforts.iter().any(|level| &level.id == effort) {
        return Err(HubError::Refused(format!("{id} has no effort {effort}")));
    }
    Ok(Some(ModelChoice {
        model: id.clone(),
        effort: Some(effort.clone()),
    }))
}

fn describe_models(models: &[Model]) -> Value {
    models
        .iter()
        .map(|model| {
            let efforts: Vec<_> = model.efforts.iter().map(|effort| &effort.id).collect();
            json!({ "id": model.id, "name": model.name, "efforts": efforts })
        })
        .collect()
}

fn list_files(project: &Project) -> Result<String, HubError> {
    let files = list_project_files(project.path(), |_| true)
        .map_err(|error| HubError::Refused(format!("could not list the files: {error}")))?;
    if files.is_empty() {
        return Ok("The folder is empty.".into());
    }
    Ok(files.join("\n"))
}

fn provider_key(provider: Provider) -> &'static str {
    match provider {
        Provider::Claude => "claude",
        Provider::Antigravity => "antigravity",
    }
}
