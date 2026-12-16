//! The tools that the agents use to talk to the app. `infrastructure::hub_server` offers them
//! through MCP.

use std::{collections::HashMap, sync::Arc};

use serde::{Deserialize, de::DeserializeOwned};
use serde_json::{Value, json};
use uuid::Uuid;

use super::dag_proposal::{DagNode, DagProposal, DagProposalRepository};
use super::{
    approvals::{ApprovalAnswer, Approvals},
    describe_project::{DescribeProjectError, describe_project},
    godot,
    hire_team::{HireTeamError, build_agents},
    ports::{GodotRunner, Model, ModelCatalog, OfficeEvents, PlanAccounts, RuntimeError},
    project_files::{find_in_project, list_folder},
    project_skills::{SaveSkillError, save_project_skill},
    prompts::{render, skills_for},
    task_runner::TaskRunnerError,
    work_items::{
        WorkItemDraft, WorkItemEdit, WorkItemsError, add_comment, attach_document,
        create_work_item, edit_work_item,
    },
};
use crate::context::memory_hygiene::{ScopeChange, save_note};
use crate::domain::{
    agent::{Agent, AgentId, AgentProfile, ModelChoice, Provider},
    agent_name::suggest_name,
    hiring::{Candidate, NewMember, Proposal},
    memory::{Memory, cited_by, resolve_link},
    plugin::Plugin,
    project::Project,
    project_skill::ProjectSkill,
    repositories::{
        AgentRepository, AttachmentRepository, CommentRepository, GodotSettingsRepository,
        MemoryRepository, PluginRepository, ProjectRepository, ProjectSkillRepository,
        PromptRepository, ProposalRepository, RepositoryError, WorkItemRepository,
    },
    seat::Seat,
    team::Team,
    work_item::{WorkItem, WorkItemId, WorkItemKind, WorkItemStatus},
};
use crate::orchestration::workspace_manager::build_globset;

const VIEW_PROJECT: &str = "view_project";
const LIST_FILES: &str = "list_files";
const FIND_FILES: &str = "find_files";
const USE_SKILL: &str = "use_skill";
const CREATE_SKILL: &str = "create_skill";
const DELETE_SKILL: &str = "delete_skill";
const REMEMBER: &str = "remember";
const RECALL: &str = "recall";
const FORGET: &str = "forget";
const DESCRIBE_PROJECT: &str = "describe_project";
const REQUEST_HIRE: &str = "request_hire";
const PROPOSE_DAG: &str = "propose_dag";
const DELEGATE_TASK: &str = "delegate_task";
const ASK_PEER: &str = "ask_peer";
const HANDOFF_ASSIST: &str = "handoff_assist";
const REPORT_BACK: &str = "report_back";
const REQUEST_STAFF: &str = "request_staff";
const UPDATE_TEAM_MEMBER: &str = "update_team_member";
const LIST_WORK_ITEMS: &str = "list_work_items";
const CREATE_WORK_ITEM: &str = "create_work_item";
const UPDATE_WORK_ITEM: &str = "update_work_item";
const ATTACH_DOCUMENT: &str = "attach_document";
const COMMENT_WORK_ITEM: &str = "comment_work_item";
const ASK_APPROVAL: &str = "ask_approval";
const GODOT_RUN_SCENE: &str = "godot_run_scene";
const GODOT_RUN_TESTS: &str = "godot_run_tests";
const GODOT_SCENE_TREE: &str = "godot_scene_tree";
const GODOT_IMPORT: &str = "godot_import";

/// Every tool of the hub, whoever may use it.
pub const TOOL_NAMES: &[&str] = &[
    VIEW_PROJECT,
    LIST_FILES,
    FIND_FILES,
    USE_SKILL,
    REMEMBER,
    RECALL,
    FORGET,
    ASK_APPROVAL,
    ASK_PEER,
    HANDOFF_ASSIST,
    LIST_WORK_ITEMS,
    CREATE_WORK_ITEM,
    COMMENT_WORK_ITEM,
    ATTACH_DOCUMENT,
    UPDATE_WORK_ITEM,
    DESCRIBE_PROJECT,
    REQUEST_HIRE,
    PROPOSE_DAG,
    CREATE_SKILL,
    DELETE_SKILL,
    DELEGATE_TASK,
    REPORT_BACK,
    REQUEST_STAFF,
    UPDATE_TEAM_MEMBER,
    GODOT_RUN_SCENE,
    GODOT_RUN_TESTS,
    GODOT_SCENE_TREE,
    GODOT_IMPORT,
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
    ProjectRepository
    + AgentRepository
    + ProposalRepository
    + DagProposalRepository
    + PromptRepository
    + MemoryRepository
    + ProjectSkillRepository
    + WorkItemRepository
    + AttachmentRepository
    + CommentRepository
    + PluginRepository
    + GodotSettingsRepository
    + Send
    + Sync
    + 'static
{
}

impl<T> HubStore for T where
    T: ProjectRepository
        + AgentRepository
        + ProposalRepository
        + DagProposalRepository
        + PromptRepository
        + MemoryRepository
        + ProjectSkillRepository
        + WorkItemRepository
        + AttachmentRepository
        + CommentRepository
        + PluginRepository
        + GodotSettingsRepository
        + Send
        + Sync
        + 'static
{
}

/// A colleague's answer, which takes as long as their session does.
pub type PeerAnswer<'a> = std::pin::Pin<
    Box<dyn std::future::Future<Output = Result<String, TaskRunnerError>> + Send + 'a>,
>;

/// Passes work to someone who answers to the agent of the seat.
/// `card` is the one that the task carries out, which follows it.
pub trait Delegation: Send + Sync {
    fn delegate_task(
        &self,
        seat: Seat,
        to: AgentId,
        description: &str,
        card: Option<WorkItemId>,
    ) -> Result<(), TaskRunnerError>;

    /// Saves what the agent reports about the task it is working on.
    fn report_back(&self, seat: Seat, report: &str) -> Result<(), TaskRunnerError>;

    /// Asks the CEO, in the project of the seat, for a decision on the task the agent is working on.
    fn ask_ceo(&self, seat: Seat, request: &str) -> Result<(), TaskRunnerError>;

    /// Asks a colleague a short question, in a session of theirs that reads and changes nothing.
    fn ask_peer<'a>(&'a self, seat: Seat, peer: AgentId, question: &'a str) -> PeerAnswer<'a>;

    /// A colleague does a piece of the work in the worktree of the agent's run, after a checkpoint
    /// and, unless the card is autonomous, the user's quick approval.
    fn handoff_assist<'a>(&'a self, seat: Seat, peer: AgentId, task: &'a str) -> PeerAnswer<'a>;
}

pub struct Hub<S, A, M, E> {
    store: Arc<S>,
    accounts: A,
    models: M,
    events: E,
    delegation: Box<dyn Delegation>,
    approvals: Arc<Approvals>,
    /// Without it the Godot tools do not exist, as when the app runs on a machine with no Godot.
    godot: Option<Arc<dyn GodotRunner>>,
}

impl<S: HubStore, A: PlanAccounts, M: ModelCatalog, E: OfficeEvents> Hub<S, A, M, E> {
    pub fn new(
        store: Arc<S>,
        accounts: A,
        models: M,
        events: E,
        delegation: Box<dyn Delegation>,
        approvals: Arc<Approvals>,
    ) -> Self {
        Self {
            store,
            accounts,
            models,
            events,
            delegation,
            approvals,
            godot: None,
        }
    }

    pub fn with_godot(mut self, runner: Arc<dyn GodotRunner>) -> Self {
        self.godot = Some(runner);
        self
    }

    pub fn tools(&self, seat: Seat) -> Result<Vec<HubTool>, HubError> {
        let agent = self.agent(seat)?;
        let project = self.project(seat)?;
        let project_skills = self.store.project_skills_of(project.id())?;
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
                              results, from the root down. At most 400: when there are more, \
                              it says so, and you list one folder at a time with `folder`. Use \
                              it instead of the terminal."
                    .into(),
                input: json!({
                    "type": "object",
                    "properties": {
                        "folder": {
                            "type": "string",
                            "description": "A folder of the project, relative to its root",
                        },
                    },
                }),
            },
            HubTool {
                name: FIND_FILES,
                description: "Finds files of this project by part of the path (`name`) or by \
                              text inside them (`text`), ignoring case. Text matches come as \
                              path:line: content. Cheaper than reading files to look for \
                              something. Use it instead of the terminal."
                    .into(),
                input: json!({
                    "type": "object",
                    "properties": {
                        "name": { "type": "string" },
                        "text": { "type": "string" },
                        "folder": {
                            "type": "string",
                            "description": "Search only this folder, relative to the project root",
                        },
                    },
                }),
            },
            HubTool {
                name: USE_SKILL,
                description: format!(
                    "Returns the steps of one of the owner's skills. Follow them. Skills:\n{}",
                    describe_skills(is_ceo, &project_skills)
                ),
                input: json!({
                    "type": "object",
                    "properties": {
                        "name": {
                            "type": "string",
                            "enum": skills_for(is_ceo)
                                .map(|skill| skill.id)
                                .chain(project_skills.iter().map(ProjectSkill::name))
                                .collect::<Vec<_>>(),
                        },
                    },
                    "required": ["name"],
                }),
            },
        ];
        tools.extend(memory_tools());
        tools.push(ask_approval_tool());
        let mut colleagues = self.store.list_by_team(project.team_id())?;
        colleagues.retain(|member| member.id() != agent.id());
        if !colleagues.is_empty() {
            tools.push(ask_peer_tool(&colleagues));
            tools.push(handoff_assist_tool(&colleagues));
        }
        if self.godot.is_some() && self.has_plugin(&project, Plugin::Godot)? {
            tools.extend(godot_tools());
        }
        let reports = self.reports_of(&agent, &project)?;
        tools.extend(work_item_tools(&agent, &reports));
        if is_ceo {
            tools.extend([
                describe_project_tool(),
                request_hire_tool(),
                propose_dag_tool(),
                create_skill_tool(),
                delete_skill_tool(),
            ]);
        }
        if !is_ceo {
            tools.push(report_back_tool());
        }
        if !reports.is_empty() {
            tools.push(delegate_task_tool(&reports));
            if !is_ceo {
                tools.push(request_staff_tool());
            }
            tools.push(update_team_member_tool(is_ceo));
        }
        Ok(tools)
    }

    pub async fn call(&self, seat: Seat, name: &str, arguments: Value) -> Result<String, HubError> {
        let agent = self.agent(seat)?;
        let project = self.project(seat)?;
        match name {
            VIEW_PROJECT => self.view_project(&agent, &project).await,
            LIST_FILES => list_files(&project, &read_arguments(arguments)?),
            FIND_FILES => find_files(&project, &read_arguments(arguments)?),
            USE_SKILL => self.use_skill(&agent, &project, read_arguments(arguments)?),
            CREATE_SKILL if agent.is_ceo() => {
                self.create_skill(&project, read_arguments(arguments)?)
            }
            DELETE_SKILL if agent.is_ceo() => {
                self.delete_skill(&project, read_arguments(arguments)?)
            }
            ASK_APPROVAL => {
                self.ask_approval(seat, &project, read_arguments(arguments)?)
                    .await
            }
            GODOT_RUN_SCENE => {
                self.godot_run_scene(&project, read_arguments(arguments)?)
                    .await
            }
            GODOT_RUN_TESTS => {
                self.godot_run_tests(&project, read_arguments(arguments)?)
                    .await
            }
            GODOT_SCENE_TREE => {
                let input: GodotSceneTreeInput = read_arguments(arguments)?;
                godot::scene_tree(&*self.store, &project, &input.scene, input.node.as_deref())
                    .map_err(HubError::Refused)
            }
            GODOT_IMPORT => {
                self.godot_import(&project, read_arguments(arguments)?)
                    .await
            }
            REMEMBER => self.remember(&agent, &project, read_arguments(arguments)?),
            RECALL => self.recall(&agent, &project, read_arguments(arguments)?),
            FORGET => self.forget(&agent, &project, read_arguments(arguments)?),
            DELEGATE_TASK => self.delegate_task(&agent, &project, &read_arguments(arguments)?),
            ASK_PEER => {
                self.ask_peer(&agent, &project, read_arguments(arguments)?)
                    .await
            }
            HANDOFF_ASSIST => {
                self.handoff_assist(&agent, &project, read_arguments(arguments)?)
                    .await
            }
            REPORT_BACK if !agent.is_ceo() => {
                self.report_back(&agent, &project, &read_arguments(arguments)?)
            }
            REQUEST_STAFF if !agent.is_ceo() => {
                self.request_staff(&agent, &project, &read_arguments(arguments)?)
            }
            UPDATE_TEAM_MEMBER => {
                self.update_team_member(&agent, &project, read_arguments(arguments)?)
                    .await
            }
            LIST_WORK_ITEMS => self.list_work_items(&project, &read_arguments(arguments)?),
            CREATE_WORK_ITEM => self.create_work_item(&agent, &project, read_arguments(arguments)?),
            UPDATE_WORK_ITEM => self.update_work_item(&agent, &project, read_arguments(arguments)?),
            ATTACH_DOCUMENT => self.attach_document(&agent, &project, read_arguments(arguments)?),
            COMMENT_WORK_ITEM => {
                self.comment_work_item(&agent, &project, read_arguments(arguments)?)
            }
            DESCRIBE_PROJECT if agent.is_ceo() => {
                self.describe_project(&project, &read_arguments(arguments)?)
            }
            PROPOSE_DAG if agent.is_ceo() => {
                self.propose_dag(&agent, &project, read_arguments(arguments)?)
            }
            REQUEST_HIRE if agent.is_ceo() => {
                self.request_hire(&agent, &project, read_arguments(arguments)?)
                    .await
            }
            _ => Err(HubError::Refused(format!("unknown tool: {name}"))),
        }
    }

    fn has_plugin(&self, project: &Project, plugin: Plugin) -> Result<bool, HubError> {
        Ok(self
            .store
            .enabled_plugins_of(project.id())?
            .contains(&plugin))
    }

    /// The run takes seconds, so it goes to a thread that may block.
    async fn run_godot<T: Send + 'static>(
        &self,
        work: impl FnOnce(&S, &dyn GodotRunner) -> Result<T, String> + Send + 'static,
    ) -> Result<T, HubError> {
        let runner = self
            .godot
            .clone()
            .ok_or_else(|| HubError::Refused("unknown tool".into()))?;
        let store = Arc::clone(&self.store);
        tokio::task::spawn_blocking(move || work(&store, &*runner))
            .await
            .map_err(|error| HubError::Refused(error.to_string()))?
            .map_err(HubError::Refused)
    }

    async fn godot_run_scene(
        &self,
        project: &Project,
        input: GodotRunSceneInput,
    ) -> Result<String, HubError> {
        let project = project.clone();
        self.run_godot(move |store, runner| {
            let request = godot::SceneRequest {
                scene: &input.scene,
                frames: input.frames,
                timeout_seconds: input.timeout_seconds,
            };
            godot::run_scene(store, runner, &project, &request)
        })
        .await
    }

    async fn godot_import(
        &self,
        project: &Project,
        input: GodotImportInput,
    ) -> Result<String, HubError> {
        let project = project.clone();
        self.run_godot(move |store, runner| {
            godot::import_assets(store, runner, &project, input.timeout_seconds)
        })
        .await
    }

    async fn godot_run_tests(
        &self,
        project: &Project,
        input: GodotRunTestsInput,
    ) -> Result<String, HubError> {
        let project = project.clone();
        self.run_godot(move |store, runner| {
            godot::run_tests(
                store,
                runner,
                &project,
                input.folder.as_deref(),
                input.frames,
                input.timeout_seconds,
            )
        })
        .await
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

    fn report_back(
        &self,
        agent: &Agent,
        project: &Project,
        input: &ReportInput,
    ) -> Result<String, HubError> {
        let done = validate_report(&input)?;
        let mut report = format!("**Feito:** {done}");
        let sections = [
            ("Ficou de fora", &input.left_out),
            ("Para conferir", &input.to_check),
            ("Riscos e dúvidas", &input.risks),
        ];
        for (label, text) in sections {
            let text = text
                .as_deref()
                .map(str::trim)
                .filter(|text| !text.is_empty());
            report.push_str(&format!("\n\n**{label}:** {}", text.unwrap_or("nada")));
        }
        report.push_str(&structured_sections(&input));
        self.delegation
            .report_back(Seat::of(agent, project), &report)
            .map_err(|error| HubError::Refused(error.to_string()))?;
        Ok("Report saved. Now end your turn with a short closing message.".into())
    }

    /// Creates no card: the owner approves, edits or discards the graph on the board.
    fn propose_dag(
        &self,
        agent: &Agent,
        project: &Project,
        input: ProposeDagInput,
    ) -> Result<String, HubError> {
        let people = self.own_people(agent, project)?;
        let mut nodes = Vec::new();
        for node in input.nodes {
            let assignee_id = match &node.assignee {
                Some(name) => Some(self.find_person(&people, name)?.id().0),
                None => None,
            };
            nodes.push(DagNode {
                key: node.key,
                kind: node.kind,
                title: node.title,
                description: node.description.unwrap_or_default(),
                assignee_id,
                depends_on: node.depends_on.unwrap_or_default(),
                autonomy: node.autonomy,
            });
        }
        let proposal = DagProposal { nodes };
        proposal
            .validate()
            .map_err(|error| HubError::Refused(error.to_string()))?;
        self.store
            .save_dag_proposal(project.id(), Some(&proposal))?;
        self.events.dag_proposal_changed(project.id());
        Ok("The owner is reviewing the graph on the board. No card was created yet.".into())
    }

    /// Waits for as long as the owner takes: the agent has nothing else to do without the answer.
    async fn ask_approval(
        &self,
        seat: Seat,
        project: &Project,
        input: AskApprovalInput,
    ) -> Result<String, HubError> {
        if input.title.trim().is_empty() {
            return Err(HubError::Refused("say what to approve in title".into()));
        }
        let mut files = Vec::new();
        for file in &input.files {
            let path = project.path().join(file);
            if !path.is_file() {
                return Err(HubError::Refused(format!(
                    "no such file in the project: {file}"
                )));
            }
            files.push(path.display().to_string());
        }
        let (request, answer) = self.approvals.open(
            seat,
            input.title.trim().to_owned(),
            input.description.unwrap_or_default(),
            files,
        );
        let _stops_waiting = StopsWaiting(&self.approvals, request.id);
        self.events.approval_requested(&request);
        let ApprovalAnswer { approved, comment } = answer
            .await
            .map_err(|_| HubError::Refused("the request was cancelled".into()))?;
        let comment = comment.trim();
        let comment = if comment.is_empty() {
            "No comment.".to_owned()
        } else {
            format!("The owner wrote: {comment}")
        };
        Ok(if approved {
            format!("APPROVED. {comment}")
        } else {
            format!(
                "NOT APPROVED. {comment} Adjust what they asked and, if it still needs their \
                 yes, ask again."
            )
        })
    }

    fn request_staff(
        &self,
        agent: &Agent,
        project: &Project,
        input: &StaffRequestInput,
    ) -> Result<String, HubError> {
        if self.reports_of(agent, project)?.is_empty() {
            return Err(HubError::Refused(
                "only whoever leads a team asks for more people".into(),
            ));
        }
        if input.role.trim().is_empty() || input.reason.trim().is_empty() {
            return Err(HubError::Refused(
                "say which role you need and why in role and reason".into(),
            ));
        }
        let request = format!(
            "{} ({}) pede mais gente para o time dele.\n\nFunção: {}\nPor quê: {}\n\nAvalie o \
             pedido. Se concordar, proponha a contratação com `request_hire`, com `reportsTo` \
             igual a {}: o dono aprova na tela. Se não concordar, diga por quê no relatório.",
            agent.profile().name,
            agent.profile().role_title,
            input.role.trim(),
            input.reason.trim(),
            agent.profile().name,
        );
        self.delegation
            .ask_ceo(Seat::of(agent, project), &request)
            .map_err(|error| match error {
                TaskRunnerError::Repository(error) => HubError::Repository(error),
                error => HubError::Refused(error.to_string()),
            })?;
        Ok(
            "The CEO has your request. End your turn when you have nothing else to do: you get \
            their answer in a message."
                .into(),
        )
    }

    async fn ask_peer(
        &self,
        agent: &Agent,
        project: &Project,
        input: PeerQuestionInput,
    ) -> Result<String, HubError> {
        let team = self.store.list_by_team(project.team_id())?;
        let peer = team
            .iter()
            .find(|member| member.profile().name == input.to)
            .ok_or_else(|| {
                HubError::Refused(format!("nobody is called {} in this team", input.to))
            })?;
        let answer = self
            .delegation
            .ask_peer(Seat::of(agent, project), peer.id(), &input.question)
            .await
            .map_err(|error| match error {
                TaskRunnerError::Repository(error) => HubError::Repository(error),
                error => HubError::Refused(error.to_string()),
            })?;
        Ok(format!("{} answers:\n\n{answer}", input.to))
    }

    async fn handoff_assist(
        &self,
        agent: &Agent,
        project: &Project,
        input: HandoffAssistInput,
    ) -> Result<String, HubError> {
        let team = self.store.list_by_team(project.team_id())?;
        let peer = team
            .iter()
            .find(|member| member.profile().name == input.to)
            .ok_or_else(|| {
                HubError::Refused(format!("nobody is called {} in this team", input.to))
            })?;
        let answer = self
            .delegation
            .handoff_assist(Seat::of(agent, project), peer.id(), &input.task)
            .await
            .map_err(|error| match error {
                TaskRunnerError::Repository(error) => HubError::Repository(error),
                error => HubError::Refused(error.to_string()),
            })?;
        Ok(format!("{} finished:\n\n{answer}", input.to))
    }

    fn delegate_task(
        &self,
        agent: &Agent,
        project: &Project,
        input: &DelegationInput,
    ) -> Result<String, HubError> {
        let mut card = None;
        let reports = self.reports_of(agent, project)?;
        let assignee = reports
            .iter()
            .find(|member| member.profile().name == input.to)
            .ok_or_else(|| HubError::Refused(format!("{} does not report to you", input.to)))?;
        // Outside a meeting, planning comes first: no work is passed on without a card that plans it.
        // The task runner refuses a task without a card unless it is a meeting round.
        let description = match input.item {
            Some(number) => {
                let item = self.take_work_item(project, number, assignee)?;
                card = Some(item.id());
                format!(
                    "{}\n\nEste é o card #{} do quadro, \"{}\".",
                    input.task,
                    item.number(),
                    item.title()
                )
            }
            None => input.task.clone(),
        };
        self.delegation
            .delegate_task(Seat::of(agent, project), assignee.id(), &description, card)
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

    /// The CEO reorganizes anyone; a manager only the people below them, and only under their own branch.
    async fn update_team_member(
        &self,
        agent: &Agent,
        project: &Project,
        input: TeamMemberInput,
    ) -> Result<String, HubError> {
        let team = self.store.list_by_team(project.team_id())?;
        let refuse = |reason: String| HubError::Refused(reason);
        let mut member = team
            .iter()
            .find(|member| member.profile().name == input.name)
            .cloned()
            .ok_or_else(|| refuse(format!("nobody is called {} in this team", input.name)))?;
        // The branch of the agent: everyone below them, at any depth.
        let mut branch = vec![agent.id()];
        loop {
            let deeper: Vec<_> = team
                .iter()
                .filter(|other| other.reports_to().is_some_and(|id| branch.contains(&id)))
                .map(Agent::id)
                .filter(|id| !branch.contains(id))
                .collect();
            if deeper.is_empty() {
                break;
            }
            branch.extend(deeper);
        }
        let is_ceo = agent.is_ceo();
        if !is_ceo && !branch.contains(&member.id()) {
            return Err(refuse(format!("{} is not below you", input.name)));
        }
        let mut profile = member.profile().clone();
        if let Some(role) = input.role {
            profile.role_title = role;
        }
        if let Some(area) = input.area {
            profile.area = Some(area);
        }
        if input.cli.is_some() || input.model.is_some() || input.effort.is_some() {
            self.change_engine(agent, &input.cli, &input.model, &input.effort, &mut profile)
                .await?;
        }
        member
            .change_profile(profile)
            .map_err(|error| refuse(error.to_string()))?;
        if let Some(manager_name) = input.reports_to {
            let manager = match manager_name.as_str() {
                name if name == agent.profile().name && is_ceo => None,
                name => Some(
                    team.iter()
                        .find(|other| other.profile().name == name)
                        .ok_or_else(|| refuse(format!("nobody is called {name} in this team")))?,
                ),
            };
            if !is_ceo && !manager.is_none_or(|other| branch.contains(&other.id())) {
                return Err(refuse(
                    "you can only move people under you or your reports".into(),
                ));
            }
            if !is_ceo && manager.is_none() {
                return Err(refuse("only the CEO can send someone to the top".into()));
            }
            member
                .change_manager(manager.map(Agent::id), &team)
                .map_err(|error| refuse(error.to_string()))?;
        }
        AgentRepository::save(&*self.store, &member)?;
        self.events.team_changed(project.team_id());
        Ok(format!(
            "{} is now {}, in the area {}, reporting to {}.",
            member.profile().name,
            member.profile().role_title,
            member.profile().area.as_deref().unwrap_or("none"),
            team.iter()
                .find(|other| Some(other.id()) == member.reports_to())
                .map_or("the CEO", |other| other.profile().name.as_str()),
        ))
    }

    /// Switches the CLI, model and effort of a profile, checking them against what each CLI lists.
    async fn change_engine(
        &self,
        agent: &Agent,
        cli: &Option<String>,
        model: &Option<String>,
        effort: &Option<String>,
        profile: &mut AgentProfile,
    ) -> Result<(), HubError> {
        let usable = self.usable_providers(agent.profile().provider).await;
        let provider = match cli {
            None => profile.provider,
            Some(key) => usable
                .iter()
                .copied()
                .find(|provider| provider_key(*provider) == key)
                .ok_or_else(|| HubError::Refused(format!("unavailable CLI: {key}")))?,
        };
        let current = profile
            .model
            .as_ref()
            .filter(|_| provider == profile.provider);
        let model_id = match model.as_deref() {
            Some("") => None,
            Some(id) => Some(id.to_owned()),
            None => current.map(|choice| choice.model.clone()),
        };
        let effort_id = match (effort.as_deref(), model.is_some()) {
            (Some(""), _) => None,
            (Some(id), _) => Some(id.to_owned()),
            (None, false) => current.and_then(|choice| choice.effort.clone()),
            (None, true) => None,
        };
        let catalog = match model_id {
            Some(_) => Some(self.models.list(provider).await.map_err(|error| {
                HubError::Refused(format!("could not list the models: {error}"))
            })?),
            None => None,
        };
        let choice = CandidateInput {
            key: String::new(),
            role: String::new(),
            area: None,
            instructions: String::new(),
            cli: provider_key(provider).into(),
            model: model_id,
            effort: effort_id,
            reports_to: None,
            reason: String::new(),
        };
        profile.model = choose_model(&choice, catalog.as_ref())?;
        profile.provider = provider;
        Ok(())
    }

    /// Gives a card to whoever receives the delegated task, which puts it in progress.
    fn take_work_item(
        &self,
        project: &Project,
        number: u32,
        assignee: &Agent,
    ) -> Result<WorkItem, HubError> {
        let item = self.work_item(project, number)?;
        let edit = WorkItemEdit {
            title: item.title().to_owned(),
            description: item.description().to_owned(),
            status: WorkItemStatus::InProgress,
            assignee_id: Some(assignee.id()),
        };
        let item = edit_work_item(&*self.store, item.id(), edit).map_err(refuse_work_item)?;
        self.events.work_item_changed(&item);
        Ok(item)
    }

    fn work_item(&self, project: &Project, number: u32) -> Result<WorkItem, HubError> {
        self.store
            .find_work_item_by_number(project.id(), number)?
            .ok_or_else(|| HubError::Refused(format!("there is no card #{number}")))
    }

    /// The agent and everyone who reports to them, who are the people they may give cards to.
    fn own_people(&self, agent: &Agent, project: &Project) -> Result<Vec<Agent>, HubError> {
        let mut people = self.reports_of(agent, project)?;
        people.push(agent.clone());
        Ok(people)
    }

    fn find_person(&self, people: &[Agent], name: &str) -> Result<Agent, HubError> {
        people
            .iter()
            .find(|person| person.profile().name == name)
            .cloned()
            .ok_or_else(|| {
                HubError::Refused(format!(
                    "{name} is neither you nor someone who reports to you"
                ))
            })
    }

    fn list_work_items(&self, project: &Project, input: &ListInput) -> Result<String, HubError> {
        let items = self.store.work_items_of(project.id())?;
        let team = self.store.list_by_team(project.team_id())?;
        let ceo = self.store.find_ceo()?;
        let name_of = |id| {
            team.iter()
                .chain(&ceo)
                .find(|member| Some(member.id()) == id)
                .map(|member| member.profile().name.clone())
        };
        let number_of = |id| {
            items
                .iter()
                .find(|item| Some(item.id()) == id)
                .map(WorkItem::number)
        };
        let summary = |item: &WorkItem| {
            json!({
                "number": item.number(),
                "kind": kind_key(item.kind()),
                "title": item.title(),
                "status": status_key(item.status()),
                "parent": number_of(item.parent_id()),
                "assignee": name_of(item.assignee_id()),
            })
        };
        let Some(number) = input.number else {
            if items.is_empty() {
                return Ok("The board is empty.".into());
            }
            let all: Vec<_> = items.iter().map(summary).collect();
            return Ok(format!("{:#}", Value::from(all)));
        };
        let item = items
            .iter()
            .find(|item| item.number() == number)
            .ok_or_else(|| HubError::Refused(format!("there is no card #{number}")))?;
        let mut view = summary(item);
        view["description"] = json!(item.description());
        view["reporter"] = json!(name_of(item.reporter_id()).unwrap_or_else(|| "owner".into()));
        let children = items
            .iter()
            .filter(|child| child.parent_id() == Some(item.id()))
            .map(summary);
        view["children"] = children.collect();
        let attachments = self.store.attachments_of(item.id())?;
        let comments = self.store.comments_of(item.id())?;
        view["comments"] = comments
            .iter()
            .map(|comment| {
                json!({
                    "author": name_of(comment.author_id()).unwrap_or_else(|| "owner".into()),
                    "at": comment.created_at(),
                    "body": comment.body(),
                })
            })
            .collect();
        view["documents"] = attachments
            .iter()
            .map(|document| json!({ "name": document.name(), "content": document.content() }))
            .collect();
        Ok(format!("{view:#}"))
    }

    fn create_work_item(
        &self,
        agent: &Agent,
        project: &Project,
        input: CreateItemInput,
    ) -> Result<String, HubError> {
        let parent_id = match input.parent {
            Some(number) => Some(self.work_item(project, number)?.id()),
            None => None,
        };
        let assignee_id = match &input.assignee {
            Some(name) => Some(
                self.find_person(&self.own_people(agent, project)?, name)?
                    .id(),
            ),
            None => None,
        };
        let draft = WorkItemDraft {
            kind: read_kind(&input.kind)?,
            title: input.title,
            description: input.description.unwrap_or_default(),
            parent_id,
            assignee_id,
        };
        let item = create_work_item(&*self.store, project.id(), Some(agent.id()), draft)
            .map_err(refuse_work_item)?;
        self.events.work_item_changed(&item);
        let item = self.start_if_assigned(agent, project, item)?;
        Ok(format!("Created card #{}.", item.number()))
    }

    /// The CEO changes any card; others, those they created or that belong to them or their people.
    fn update_work_item(
        &self,
        agent: &Agent,
        project: &Project,
        input: UpdateItemInput,
    ) -> Result<String, HubError> {
        let item = self.work_item(project, input.number)?;
        let people = self.own_people(agent, project)?;
        self.ensure_theirs(agent, &item, &people)?;
        let assignee_id = match &input.assignee {
            Some(name) => Some(self.find_person(&people, name)?.id()),
            None => item.assignee_id(),
        };
        let status = match &input.status {
            Some(status) => read_status(status)?,
            None => item.status(),
        };
        let mut rejected = false;
        let was_open = item.status() != WorkItemStatus::Done;
        let mut description = input
            .description
            .unwrap_or_else(|| item.description().to_owned());
        if status != item.status() {
            if !item.status().follows(status) {
                return Err(HubError::Refused(format!(
                    "card #{} is in {} and cannot go straight to {}: cards go forward one stage at \
                     a time (todo, in_progress, testing, ready_to_deploy, done) and come back only \
                     to in_progress, with a reason",
                    item.number(),
                    status_key(item.status()),
                    status_key(status),
                )));
            }
            if item.status().is_rejection(status) {
                rejected = true;
                let reason = input.reason.as_deref().map(str::trim).unwrap_or_default();
                if reason.is_empty() {
                    return Err(HubError::Refused(
                        "say in reason what must be fixed before the card comes back".into(),
                    ));
                }
                description = format!(
                    "{}\n\n## Devolvido de {}\n{reason}",
                    description.trim_end(),
                    status_key(item.status())
                );
            }
        }
        let edit = WorkItemEdit {
            title: input.title.unwrap_or_else(|| item.title().to_owned()),
            description,
            status,
            assignee_id,
        };
        let item = edit_work_item(&*self.store, item.id(), edit).map_err(refuse_work_item)?;
        self.events.work_item_changed(&item);
        if rejected {
            return self.send_back(agent, project, &item);
        }
        let item = self.start_if_assigned(agent, project, item)?;
        let mut answer = format!("Updated card #{}.", item.number());
        if item.kind() == WorkItemKind::Epic && item.status() == WorkItemStatus::Done && was_open {
            answer.push_str(&format!(
                " The epic is done: save a short retrospective with remember, titled \"Retro: {}\", \
                 with what worked, what got stuck and what to do differently next time. Three lines \
                 at most.",
                item.title()
            ));
        }
        Ok(answer)
    }

    fn ensure_theirs(
        &self,
        agent: &Agent,
        item: &WorkItem,
        people: &[Agent],
    ) -> Result<(), HubError> {
        let is_theirs = agent.is_ceo()
            || item.reporter_id() == Some(agent.id())
            || people
                .iter()
                .any(|person| Some(person.id()) == item.assignee_id());
        if is_theirs {
            return Ok(());
        }
        Err(HubError::Refused(format!(
            "card #{} belongs to someone who does not report to you",
            item.number()
        )))
    }

    /// Anyone on the project may comment: it is how a tester or a fixer tells what happened.
    fn comment_work_item(
        &self,
        agent: &Agent,
        project: &Project,
        input: CommentInput,
    ) -> Result<String, HubError> {
        let item = self.work_item(project, input.number)?;
        let comment = add_comment(&*self.store, item.id(), Some(agent.id()), &input.body)
            .map_err(refuse_work_item)?;
        self.events.comment_added(&comment);
        Ok(format!("Commented on card #{}.", item.number()))
    }

    /// Same reach as `update_work_item`. Writing a name that the card already has replaces it.
    fn attach_document(
        &self,
        agent: &Agent,
        project: &Project,
        input: AttachDocumentInput,
    ) -> Result<String, HubError> {
        let item = self.work_item(project, input.number)?;
        let people = self.own_people(agent, project)?;
        self.ensure_theirs(agent, &item, &people)?;
        let document = attach_document(
            &*self.store,
            item.id(),
            Some(agent.id()),
            &input.name,
            &input.content,
        )
        .map_err(refuse_work_item)?;
        self.events.attachment_changed(&document);
        Ok(format!(
            "Attached \"{}\" to card #{}.",
            document.name(),
            item.number()
        ))
    }

    /// A rejected card goes back to whoever was on it, with the reason in its description, so that
    /// they fix it without waiting to be asked.
    fn send_back(
        &self,
        agent: &Agent,
        project: &Project,
        item: &WorkItem,
    ) -> Result<String, HubError> {
        let number = item.number();
        let Some(assignee_id) = item.assignee_id().filter(|id| *id != agent.id()) else {
            return Ok(format!("Card #{number} is back in in_progress."));
        };
        match self.hand_over(agent, project, item, assignee_id) {
            Ok(()) => Ok(format!(
                "Card #{number} is back in in_progress and was sent back to whoever had it."
            )),
            Err(HubError::Refused(reason)) => Ok(format!(
                "Card #{number} is back in in_progress, but nobody was sent to fix it ({reason}). Ask whoever manages them to."
            )),
            Err(error) => Err(error),
        }
    }

    /// A delegation, so the results come back to whoever gave the card.
    fn hand_over(
        &self,
        agent: &Agent,
        project: &Project,
        item: &WorkItem,
        assignee_id: AgentId,
    ) -> Result<(), HubError> {
        let description = format!(
            "{}\n\nEste é o card #{} do quadro, \"{}\".",
            item.description(),
            item.number(),
            item.title()
        );
        self.delegation
            .delegate_task(
                Seat::of(agent, project),
                assignee_id,
                description.trim(),
                Some(item.id()),
            )
            .map_err(|error| match error {
                TaskRunnerError::Repository(error) => HubError::Repository(error),
                error => HubError::Refused(error.to_string()),
            })
    }

    /// A card to do that belongs to someone else is work for them: they take it without waiting
    /// to be asked, in parallel with everyone else, and the results come back to whoever gave it.
    /// Cards you keep for yourself stay as they are.
    fn start_if_assigned(
        &self,
        agent: &Agent,
        project: &Project,
        item: WorkItem,
    ) -> Result<WorkItem, HubError> {
        let Some(assignee_id) = item.assignee_id().filter(|id| *id != agent.id()) else {
            return Ok(item);
        };
        if item.status() != WorkItemStatus::Todo {
            return Ok(item);
        }
        self.hand_over(agent, project, &item, assignee_id)?;
        let edit = WorkItemEdit {
            title: item.title().to_owned(),
            description: item.description().to_owned(),
            status: WorkItemStatus::InProgress,
            assignee_id: Some(assignee_id),
        };
        let item = edit_work_item(&*self.store, item.id(), edit).map_err(refuse_work_item)?;
        self.events.work_item_changed(&item);
        Ok(item)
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
                    "area": profile.area,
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
                        "area": member.profile.area,
                        "reportsTo": member.manager,
                        "reason": reason,
                    })
                });
            view["openProposal"] = proposed.collect();
            let mut clis = Vec::new();
            for provider in self.usable_providers(agent.profile().provider).await {
                clis.push(match self.models.list(provider).await {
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

    fn remember(
        &self,
        agent: &Agent,
        project: &Project,
        input: RememberInput,
    ) -> Result<String, HubError> {
        let memory = match input.scope.unwrap_or_default() {
            MemoryScope::Project => {
                Memory::new(project.id(), &input.title, &input.text, Some(agent.id()))
            }
            MemoryScope::Me => {
                Memory::personal(project.id(), agent.id(), &input.title, &input.text)
            }
        }
        .map_err(|error| HubError::Refused(error.to_string()))?;
        if let Some(paths) = &input.paths {
            build_globset(paths).map_err(|error| HubError::Refused(error.to_string()))?;
        }
        let title = memory.title().to_owned();
        let change = ScopeChange {
            paths: input.paths,
            always_inject: input.always,
        };
        save_note(&*self.store, project.path(), memory, change)?;
        Ok(format!("Remembered \"{title}\"."))
    }

    /// The agent's own note wins over the project's with the same title, unless `scope` says which.
    fn find_note(
        &self,
        agent: &Agent,
        project: &Project,
        title: &str,
        scope: Option<MemoryScope>,
    ) -> Result<Option<Memory>, HubError> {
        let title = title.trim();
        let own = || {
            self.store
                .find_memory(project.id(), Some(agent.id()), title)
        };
        let shared = || self.store.find_memory(project.id(), None, title);
        Ok(match scope {
            Some(MemoryScope::Me) => own()?,
            Some(MemoryScope::Project) => shared()?,
            None => match own()? {
                Some(memory) => Some(memory),
                None => shared()?,
            },
        })
    }

    fn recall(
        &self,
        agent: &Agent,
        project: &Project,
        input: RecallInput,
    ) -> Result<String, HubError> {
        if let Some(title) = input.title {
            let memory = self.find_note(agent, project, &title, input.scope)?;
            let memory =
                memory.ok_or_else(|| HubError::Refused(format!("no memory titled \"{title}\"")))?;
            self.store
                .record_recall(project.id(), memory.owner_id(), memory.title())?;
            let visible = self.visible_memories(agent, project)?;
            return Ok(with_links(&memory, &visible));
        }
        let memories = self.store.memories_of(project.id())?;
        let titles = |own: bool| -> Vec<String> {
            memories
                .iter()
                .filter(|memory| match memory.owner_id() {
                    None => !own,
                    Some(owner) => own && owner == agent.id(),
                })
                .map(|memory| format!("- {}", memory.title()))
                .collect()
        };
        let (shared, own) = (titles(false), titles(true));
        if shared.is_empty() && own.is_empty() {
            return Ok("Nothing was remembered about this project yet.".into());
        }
        let mut sections = Vec::new();
        if !shared.is_empty() {
            sections.push(format!("Project:\n{}", shared.join("\n")));
        }
        if !own.is_empty() {
            sections.push(format!("Yours:\n{}", own.join("\n")));
        }
        Ok(sections.join("\n\n"))
    }

    /// The project's notes and the agent's own: what the agent may read.
    fn visible_memories(&self, agent: &Agent, project: &Project) -> Result<Vec<Memory>, HubError> {
        let mut memories = self.store.memories_of(project.id())?;
        memories.retain(|memory| memory.owner_id().is_none_or(|owner| owner == agent.id()));
        Ok(memories)
    }

    fn forget(
        &self,
        agent: &Agent,
        project: &Project,
        input: ForgetInput,
    ) -> Result<String, HubError> {
        let memory = self.find_note(agent, project, &input.title, input.scope)?;
        let deleted = match memory {
            Some(memory) => {
                self.store
                    .delete_memory(project.id(), memory.owner_id(), memory.title())?
            }
            None => false,
        };
        if !deleted {
            return Err(HubError::Refused(format!(
                "no memory titled \"{}\"",
                input.title
            )));
        }
        Ok(format!("Forgot \"{}\".", input.title))
    }

    fn use_skill(
        &self,
        agent: &Agent,
        project: &Project,
        input: SkillInput,
    ) -> Result<String, HubError> {
        if let Some(skill) = self.store.find_project_skill(project.id(), &input.name)? {
            return Ok(skill.steps().to_owned());
        }
        let skill = skills_for(agent.is_ceo())
            .find(|skill| skill.id == input.name)
            .ok_or_else(|| HubError::Refused(format!("unknown skill: {}", input.name)))?;
        Ok(render(&*self.store, skill, &[])?)
    }

    fn create_skill(&self, project: &Project, input: CreateSkillInput) -> Result<String, HubError> {
        let skill = save_project_skill(
            &*self.store,
            project.id(),
            &input.name,
            &input.description,
            &input.steps,
        )
        .map_err(|error| match error {
            SaveSkillError::Repository(error) => HubError::Repository(error),
            other => HubError::Refused(other.to_string()),
        })?;
        Ok(format!(
            "Skill \"{0}\" saved. Everyone on the project can use it, and the owner can type /{0}.",
            skill.name()
        ))
    }

    fn delete_skill(&self, project: &Project, input: DeleteSkillInput) -> Result<String, HubError> {
        if !self
            .store
            .delete_project_skill(project.id(), input.name.trim())?
        {
            return Err(HubError::Refused(format!(
                "no skill of this project is named \"{}\"",
                input.name
            )));
        }
        Ok(format!("Skill \"{}\" deleted.", input.name))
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
            let models = self.models.list(provider).await.map_err(|error| {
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

    /// The CLI that runs the CEO, plus the other one when the user can use it.
    async fn usable_providers(&self, own: Provider) -> Vec<Provider> {
        let other = match own {
            Provider::Claude => Provider::Antigravity,
            Provider::Antigravity => Provider::Claude,
        };
        match self.accounts.limits(other).await {
            Err(RuntimeError::ProgramNotFound(_) | RuntimeError::LoginRequired) => vec![own],
            // Not knowing the limits does not keep the CLI from working.
            Ok(_)
            | Err(
                RuntimeError::ModelUnavailable(_)
                | RuntimeError::UsageLimit(_)
                | RuntimeError::Unexpected(_),
            ) => {
                vec![own, other]
            }
        }
    }
}

pub(super) fn describe_skills(is_ceo: bool, project_skills: &[ProjectSkill]) -> String {
    let lines: Vec<_> = skills_for(is_ceo)
        .map(|skill| format!("  - {}: {}", skill.id, skill.description))
        .chain(
            project_skills
                .iter()
                .map(|skill| format!("  - {}: {}", skill.name(), skill.description())),
        )
        .collect();
    lines.join("\n")
}

fn create_skill_tool() -> HubTool {
    HubTool {
        name: CREATE_SKILL,
        description: "Teaches every agent of this project a procedure, when the owner asks for \
                      a skill or a way of working that should be repeated. Write the steps as \
                      instructions to an agent that knows nothing else about it. A skill with \
                      the same name is replaced, so use it to edit one."
            .into(),
        input: json!({
            "type": "object",
            "properties": {
                "name": {
                    "type": "string",
                    "description": "Lowercase letters, digits and hyphens: the owner types it as /name.",
                },
                "description": {
                    "type": "string",
                    "description": "When to use it, in one line.",
                },
                "steps": { "type": "string" },
            },
            "required": ["name", "description", "steps"],
        }),
    }
}

fn delete_skill_tool() -> HubTool {
    HubTool {
        name: DELETE_SKILL,
        description: "Deletes a skill of this project that the owner no longer wants.".into(),
        input: json!({
            "type": "object",
            "properties": { "name": { "type": "string" } },
            "required": ["name"],
        }),
    }
}

/// The note, followed by where it leads and who leads to it.
fn with_links(memory: &Memory, visible: &[Memory]) -> String {
    let leads_to: Vec<_> = memory
        .links()
        .into_iter()
        .map(
            |title| match resolve_link(visible, memory.owner_id(), &title) {
                Some(found) => found.title().to_owned(),
                None => format!("{title} (no note yet)"),
            },
        )
        .collect();
    let led_from: Vec<_> = cited_by(visible, memory)
        .into_iter()
        .map(|note| note.title().to_owned())
        .collect();
    let mut text = memory.body().to_owned();
    if !leads_to.is_empty() {
        text.push_str(&format!("\n\nLinks to: {}", leads_to.join(", ")));
    }
    if !led_from.is_empty() {
        text.push_str(&format!("\n\nCited by: {}", led_from.join(", ")));
    }
    text
}

fn scope_property(what: &str) -> Value {
    json!({
        "type": "string",
        "enum": ["project", "me"],
        "description": what,
    })
}

#[derive(Deserialize)]
struct GodotRunSceneInput {
    scene: String,
    frames: Option<u32>,
    timeout_seconds: Option<u64>,
}

#[derive(Deserialize)]
struct GodotSceneTreeInput {
    scene: String,
    node: Option<String>,
}

#[derive(Deserialize)]
struct GodotImportInput {
    timeout_seconds: Option<u64>,
}

#[derive(Deserialize)]
struct GodotRunTestsInput {
    folder: Option<String>,
    frames: Option<u32>,
    timeout_seconds: Option<u64>,
}

fn godot_tools() -> [HubTool; 4] {
    let limits = json!({
        "frames": {
            "type": "integer",
            "description": "Godot quits after this many frames (default 60, at most 3600). More \
                            frames when the scene needs time to do its work.",
        },
        "timeout_seconds": {
            "type": "integer",
            "description": "Godot is killed if it is still running after this long (default 60, at most 300).",
        },
    });
    [
        HubTool {
            name: GODOT_RUN_SCENE,
            description: "Runs one scene of the project's Godot game without a window and \
                          tells whether it ran clean: the exit code, the errors and warnings \
                          of the log (each once, with where it happened) and, if it failed, the \
                          last lines. Use it instead of running Godot in the terminal and \
                          reading its whole log."
                .into(),
            input: json!({
                "type": "object",
                "properties": {
                    "scene": {
                        "type": "string",
                        "description": "res://path/to/scene.tscn, or the path without res://",
                    },
                    "frames": limits["frames"],
                    "timeout_seconds": limits["timeout_seconds"],
                },
                "required": ["scene"],
            }),
        },
        HubTool {
            name: GODOT_RUN_TESTS,
            description: "Runs every .tscn scene of a folder of the Godot project (tests by \
                          default), each without a window, and says which passed and which \
                          failed (a non-zero exit or an error in the log), with the problems \
                          of each. Use it instead of running the test scenes one by one in the \
                          terminal."
                .into(),
            input: json!({
                "type": "object",
                "properties": {
                    "folder": {
                        "type": "string",
                        "description": "Folder with the test scenes, inside the Godot project (default tests)",
                    },
                    "frames": limits["frames"],
                    "timeout_seconds": limits["timeout_seconds"],
                },
            }),
        },
        HubTool {
            name: GODOT_IMPORT,
            description: "Imports the assets of the project's Godot game (new or changed \
                          images, audio, models, fonts) the way the editor does when it opens, \
                          and tells whether it went clean. Run it after adding or replacing \
                          an asset file, before a scene uses it, because Godot imports only \
                          when the editor opens."
                .into(),
            input: json!({
                "type": "object",
                "properties": {
                    "timeout_seconds": {
                        "type": "integer",
                        "description": "Godot is killed if it is still importing after this long (default 180, at most 300).",
                    },
                },
            }),
        },
        HubTool {
            name: GODOT_SCENE_TREE,
            description: "Shows the nodes of a text scene (.tscn) of the Godot game as a tree: \
                          name, type, script, instanced scene and groups of each node, and the \
                          signal connections. With `node` it shows that node's properties \
                          instead. It reads the file, so it is instant and does not run Godot: \
                          use it instead of opening the .tscn to find a node, its script or how \
                          it is set up."
                .into(),
            input: json!({
                "type": "object",
                "properties": {
                    "scene": {
                        "type": "string",
                        "description": "res://path/to/scene.tscn, or the path without res://",
                    },
                    "node": {
                        "type": "string",
                        "description": "A node's path from the root (Player/Sprite; . is the root): shows its properties",
                    },
                },
                "required": ["scene"],
            }),
        },
    ]
}

fn memory_tools() -> [HubTool; 3] {
    [
        HubTool {
            name: REMEMBER,
            description: "Saves a note for every future chat. By default it is a note of the \
                          project, which every agent reads: a decision, a convention, where \
                          something lives, a mistake not to repeat. With scope \"me\" it is only \
                          yours: what you are doing, what you learned about your own work, how \
                          you prefer to proceed. Short and self-contained. Write [[Title]] to link \
                          to another note: recall then shows where a note leads and who cites it. \
                          A note with the same title and scope is replaced, so use it to correct one. Do not save what \
                          the board already says. A map of the code that saves the others from \
                          reading it is welcome."
                .into(),
            input: json!({
                "type": "object",
                "properties": {
                    "title": { "type": "string" },
                    "text": { "type": "string" },
                    "scope": scope_property("project (default): everyone reads it. me: only you."),
                    "paths": {
                        "type": "array",
                        "items": { "type": "string" },
                        "description": "Globs of the files the note is about, such as \
                                        src/auth/** or docs/api.md. Whoever starts a task about \
                                        those files is handed the note without asking, and it \
                                        stops being handed once they change: write it again then. \
                                        Leave out to keep the scope the note had.",
                    },
                    "always": {
                        "type": "boolean",
                        "description": "Hand the note to every task, whatever the files. Only for \
                                        rules that always apply, and short.",
                    },
                },
                "required": ["title", "text"],
            }),
        },
        HubTool {
            name: RECALL,
            description: "Without a title, lists the titles of the project's notes and of your \
                          own. With a title, returns that note: yours first, then the project's, \
                          unless you give a scope. Check it before looking into something that \
                          may have been looked into already."
                .into(),
            input: json!({
                "type": "object",
                "properties": {
                    "title": { "type": "string" },
                    "scope": scope_property("Only look among the project's notes or only among yours."),
                },
            }),
        },
        HubTool {
            name: FORGET,
            description: "Deletes a note that is wrong or out of date: yours first, then the \
                          project's, unless you give a scope."
                .into(),
            input: json!({
                "type": "object",
                "properties": {
                    "title": { "type": "string" },
                    "scope": scope_property("Which notes to delete from: project or me."),
                },
                "required": ["title"],
            }),
        },
    ]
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
                "item": {
                    "type": "integer",
                    "description": "Number of the board's card that this task carries out. The \
                                    card goes to them, in progress. Create the card first. Only \
                                    a question in a meeting with the owner goes without a card",
                },
            },
            "required": ["to", "task"],
        }),
    }
}

fn ask_approval_tool() -> HubTool {
    HubTool {
        name: ASK_APPROVAL,
        description: "Asks the owner, on a pop-up in the middle of their screen, to approve \
                      something before you go on: a design, a briefing, a plan. It shows the \
                      images you attach, with Approve and Do not approve buttons and a field for \
                      comments. It waits for the answer, and returns it with what the owner \
                      wrote. Use it only when you need their yes; for the result of your work, \
                      end your turn instead."
            .into(),
        input: json!({
            "type": "object",
            "properties": {
                "title": { "type": "string", "description": "What is to approve, in a few words" },
                "description": {
                    "type": "string",
                    "description": "Markdown: what it is, and what you want the owner to judge",
                },
                "files": {
                    "type": "array",
                    "items": { "type": "string" },
                    "description": "Images (png, jpg, gif, webp) and other files of the \
                                    project to show, as paths from its root",
                },
            },
            "required": ["title"],
        }),
    }
}

fn report_back_tool() -> HubTool {
    HubTool {
        name: REPORT_BACK,
        description:
            "Hands in the report of the task someone passed to you: it is what they read, \
                      not your last message. Call it once, when you finish, then end your turn."
                .into(),
        input: json!({
            "type": "object",
            "properties": {
                "done": {
                    "type": "string",
                    "description": "What is ready, result first, in up to 5 lines. If you could \
                                    not finish: what you tried, the likely cause, what you need",
                },
                "leftOut": { "type": "string", "description": "What you did not do, and why" },
                "toCheck": {
                    "type": "string",
                    "description": "PR, files and test commands for the reviewer",
                },
                "risks": {
                    "type": "string",
                    "description": "What may go wrong and what depends on someone",
                },
                "summary": {
                    "type": "string",
                    "description": "Same as done; send one of the two",
                },
                "filesTouched": { "type": "array", "items": { "type": "string" } },
                "decisionsMade": { "type": "array", "items": { "type": "string" } },
                "openQuestions": { "type": "array", "items": { "type": "string" } },
                "verificationStatus": {
                    "type": "string",
                    "enum": VERIFICATION_STATUSES,
                    "description": "Whether the checks of the task passed",
                },
                "nextStepAcceptanceCriteria": {
                    "type": "array",
                    "items": { "type": "string" },
                    "description": "How whoever picks this up knows the next step is done",
                },
            },
            "required": [],
        }),
    }
}

fn propose_dag_tool() -> HubTool {
    HubTool {
        name: PROPOSE_DAG,
        description: "Proposes several cards that depend on each other, for the owner to \
                      approve, edit or discard on the board. Replaces the open proposal. \
                      Creates nothing yet."
            .into(),
        input: json!({
            "type": "object",
            "properties": {
                "nodes": {
                    "type": "array",
                    "items": {
                        "type": "object",
                        "properties": {
                            "key": {
                                "type": "string",
                                "description": "Short identifier, unique in this proposal",
                            },
                            "kind": { "type": "string", "enum": ["epic", "story", "task", "bug"] },
                            "title": { "type": "string" },
                            "description": { "type": "string" },
                            "assignee": {
                                "type": "string",
                                "description": "Name of someone in your team",
                            },
                            "dependsOn": {
                                "type": "array",
                                "items": { "type": "string" },
                                "description": "Keys of the cards that must be done first",
                            },
                            "autonomy": {
                                "type": "string",
                                "enum": ["ask", "plan", "supervised", "autonomous"],
                            },
                        },
                        "required": ["key", "kind", "title"],
                    },
                },
            },
            "required": ["nodes"],
        }),
    }
}

fn ask_peer_tool(colleagues: &[Agent]) -> HubTool {
    HubTool {
        name: ASK_PEER,
        description: "Asks a colleague one short question and gets the answer right away, without \
                      creating a card or a task. Use it for a quick fact only they know, such as how \
                      their part works. To pass work on, use delegate_task; to ask for another \
                      person in the team, request_staff. The colleague answers from what they know \
                      and can read: they change nothing. Each question costs a session, and a task \
                      may ask only a few."
            .into(),
        input: json!({
            "type": "object",
            "properties": {
                "to": {
                    "type": "string",
                    "enum": colleagues
                        .iter()
                        .map(|member| member.profile().name.clone())
                        .collect::<Vec<_>>(),
                },
                "question": {
                    "type": "string",
                    "description": "What you need to know, in a few lines, with the context they lack",
                },
            },
            "required": ["to", "question"],
        }),
    }
}

fn handoff_assist_tool(colleagues: &[Agent]) -> HubTool {
    HubTool {
        name: HANDOFF_ASSIST,
        description: "Asks a colleague to do one small piece of work right inside your own \
                      worktree, then gives the result back to you. Use it when the piece needs \
                      their skill (for example art or tests) and not a card of its own. A \
                      checkpoint is saved first so you can undo it, and the owner may be asked \
                      to approve it. It only works while your card runs in a worktree. To pass \
                      work on for good, use delegate_task."
            .into(),
        input: json!({
            "type": "object",
            "properties": {
                "to": {
                    "type": "string",
                    "enum": colleagues
                        .iter()
                        .map(|member| member.profile().name.clone())
                        .collect::<Vec<_>>(),
                },
                "task": {
                    "type": "string",
                    "description": "The piece of work, with the files and context they need",
                },
            },
            "required": ["to", "task"],
        }),
    }
}

fn request_staff_tool() -> HubTool {
    HubTool {
        name: REQUEST_STAFF,
        description: "Asks the CEO for one more person in your team when the work is more than \
                      the people who report to you can do. It hires no one: the CEO decides and, \
                      if they agree, proposes the hire for the owner to approve. Then end your \
                      turn: you get the answer in a new message. Ask only after splitting the \
                      work among everyone who reports to you."
            .into(),
        input: json!({
            "type": "object",
            "properties": {
                "role": {
                    "type": "string",
                    "description": "Job title of who you need, with at most 4 words",
                },
                "reason": {
                    "type": "string",
                    "description": "What work this person takes that your team cannot",
                },
            },
            "required": ["role", "reason"],
        }),
    }
}

fn update_team_member_tool(is_ceo: bool) -> HubTool {
    let scope = if is_ceo {
        "anyone in the team, and may name the CEO (yourself) in reportsTo to put someone at the top"
    } else {
        "only people below you, and only under you or one of your reports"
    };
    HubTool {
        name: UPDATE_TEAM_MEMBER,
        description: format!(
            "Reorganizes the team: changes who someone reports to, their area, their role title, \
             or the CLI, model and effort that run them (for instance when a model hit its usage \
             limit). You may change {scope}. Send only what changes. Nobody may report to \
             themselves or to one of their own reports. Use view_project to see the current chart."
        ),
        input: json!({
            "type": "object",
            "properties": {
                "name": { "type": "string", "description": "Name of the person to change" },
                "reportsTo": {
                    "type": "string",
                    "description": "Name of the new manager",
                },
                "area": {
                    "type": "string",
                    "description": "New area, such as Engenharia. Empty takes them out of any area",
                },
                "role": { "type": "string", "description": "New role title" },
                "cli": {
                    "type": "string",
                    "enum": ["claude", "antigravity"],
                    "description": "CLI that runs them. Antigravity runs Gemini models only",
                },
                "model": {
                    "type": "string",
                    "description": "Model id from view_project's list for that CLI. Empty uses the CLI's default. Changing the CLI without a model also drops the old model",
                },
                "effort": {
                    "type": "string",
                    "description": "Effort level of the model, from view_project's list",
                },
            },
            "required": ["name"],
        }),
    }
}

const KINDS: [&str; 5] = ["epic", "story", "task", "subtask", "bug"];
const STATUSES: [&str; 6] = [
    "backlog",
    "todo",
    "in_progress",
    "testing",
    "ready_to_deploy",
    "done",
];

/// Everyone sees the board; only who has reports or cards of their own changes it.
fn work_item_tools(agent: &Agent, reports: &[Agent]) -> [HubTool; 5] {
    let mut people: Vec<_> = reports.iter().map(|agent| &agent.profile().name).collect();
    people.push(&agent.profile().name);
    [
        HubTool {
            name: LIST_WORK_ITEMS,
            description: "Shows the board of this project: epics, stories, tasks, subtasks and \
                          bugs, with their number, status, parent and assignee. With a number, \
                          shows that card with its description and children."
                .into(),
            input: json!({
                "type": "object",
                "properties": { "number": { "type": "integer" } },
            }),
        },
        HubTool {
            name: CREATE_WORK_ITEM,
            description: "Adds a card to the board to plan work. Epics group stories, tasks and \
                          bugs; a subtask splits a story, task or bug. A card with no \
                          assignee only plans. Giving a to-do card to someone else starts their work \
                          on it right away, in parallel with the others, and moves it to \
                          in_progress: do that only once the plan is approved, and do not also \
                          delegate_task the same card. Like delegate_task, it brings you the \
                          results in a new message once everyone finishes, so end your turn \
                          after passing the cards. Write in the owner's language."
                .into(),
            input: json!({
                "type": "object",
                "properties": {
                    "kind": { "type": "string", "enum": KINDS },
                    "title": { "type": "string" },
                    "description": {
                        "type": "string",
                        "description": "What is expected and how to know it is done",
                    },
                    "parent": { "type": "integer", "description": "Number of the parent card" },
                    "assignee": { "type": "string", "enum": people },
                },
                "required": ["kind", "title"],
            }),
        },
        HubTool {
            name: COMMENT_WORK_ITEM,
            description: "Writes a comment on a card, such as what you did to fix a bug or why \
                          you rejected it. Any card of the project; comments are never edited. \
                          list_work_items with the card's number shows its comments. Write in \
                          the owner's language."
                .into(),
            input: json!({
                "type": "object",
                "properties": {
                    "number": { "type": "integer", "description": "Number of the card" },
                    "body": { "type": "string" },
                },
                "required": ["number", "body"],
            }),
        },
        HubTool {
            name: ATTACH_DOCUMENT,
            description: "Attaches a document to a card, such as the PRD of an epic or the TDD of \
                          a story or subtask. Same reach as update_work_item. Using the name of \
                          a document that the card already has replaces it. Write in Markdown and \
                          in the owner's language. list_work_items with the card's number shows \
                          its documents."
                .into(),
            input: json!({
                "type": "object",
                "properties": {
                    "number": { "type": "integer", "description": "Number of the card" },
                    "name": { "type": "string", "description": "For example PRD or TDD" },
                    "content": { "type": "string" },
                },
                "required": ["number", "name", "content"],
            }),
        },
        HubTool {
            name: UPDATE_WORK_ITEM,
            description: "Changes a card that you created or that belongs to you or to someone \
                          who reports to you. Leave out what does not change. Park a card that is not ready to be worked on in backlog. Cards follow the \
                          pipeline one stage at a time: todo, in_progress, testing while its work \
                          is checked, ready_to_deploy once it waits in a pull request, done when \
                          it is finished. Whoever checks a card may reject it back to in_progress \
                          with a reason."
                .into(),
            input: json!({
                "type": "object",
                "properties": {
                    "number": { "type": "integer" },
                    "title": { "type": "string" },
                    "description": { "type": "string" },
                    "status": { "type": "string", "enum": STATUSES },
                    "assignee": { "type": "string", "enum": people },
                    "reason": {
                        "type": "string",
                        "description": "Required to bring a card back from testing or \
                                        ready_to_deploy to in_progress: what must be fixed",
                    },
                },
                "required": ["number"],
            }),
        },
    ]
}

fn read_kind(kind: &str) -> Result<WorkItemKind, HubError> {
    match kind {
        "epic" => Ok(WorkItemKind::Epic),
        "story" => Ok(WorkItemKind::Story),
        "task" => Ok(WorkItemKind::Task),
        "subtask" => Ok(WorkItemKind::Subtask),
        "bug" => Ok(WorkItemKind::Bug),
        _ => Err(HubError::Refused(format!("unknown kind: {kind}"))),
    }
}

fn kind_key(kind: WorkItemKind) -> &'static str {
    match kind {
        WorkItemKind::Epic => "epic",
        WorkItemKind::Story => "story",
        WorkItemKind::Task => "task",
        WorkItemKind::Subtask => "subtask",
        WorkItemKind::Bug => "bug",
    }
}

fn read_status(status: &str) -> Result<WorkItemStatus, HubError> {
    match status {
        "backlog" => Ok(WorkItemStatus::Backlog),
        "todo" => Ok(WorkItemStatus::Todo),
        "in_progress" => Ok(WorkItemStatus::InProgress),
        "testing" => Ok(WorkItemStatus::Testing),
        "ready_to_deploy" => Ok(WorkItemStatus::ReadyToDeploy),
        "done" => Ok(WorkItemStatus::Done),
        _ => Err(HubError::Refused(format!("unknown status: {status}"))),
    }
}

fn status_key(status: WorkItemStatus) -> &'static str {
    match status {
        WorkItemStatus::Backlog => "backlog",
        WorkItemStatus::Todo => "todo",
        WorkItemStatus::InProgress => "in_progress",
        WorkItemStatus::Testing => "testing",
        WorkItemStatus::ReadyToDeploy => "ready_to_deploy",
        WorkItemStatus::Done => "done",
    }
}

fn refuse_work_item(error: WorkItemsError) -> HubError {
    match error {
        WorkItemsError::Repository(error) => HubError::Repository(error),
        error => HubError::Refused(error.to_string()),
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
                            "area": {
                                "type": "string",
                                "description": "Part of the team this person works in, such as \
                                                Produto, Engenharia, Design or Qualidade. Use the \
                                                same name for everyone in the area",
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
struct CreateSkillInput {
    name: String,
    description: String,
    steps: String,
}

#[derive(Deserialize)]
struct DeleteSkillInput {
    name: String,
}

#[derive(Deserialize)]
struct RememberInput {
    title: String,
    text: String,
    scope: Option<MemoryScope>,
    /// Globs of the files the note is about.
    paths: Option<Vec<String>>,
    always: Option<bool>,
}

#[derive(Deserialize)]
struct RecallInput {
    title: Option<String>,
    scope: Option<MemoryScope>,
}

#[derive(Deserialize)]
struct ForgetInput {
    title: String,
    scope: Option<MemoryScope>,
}

/// Whose a note is: the whole project's, or only the agent's own.
#[derive(Deserialize, Default, Clone, Copy)]
#[serde(rename_all = "lowercase")]
enum MemoryScope {
    #[default]
    Project,
    Me,
}

#[derive(Deserialize)]
struct SkillInput {
    name: String,
}

#[derive(Deserialize)]
struct AskApprovalInput {
    title: String,
    description: Option<String>,
    #[serde(default)]
    files: Vec<String>,
}

/// The agent may be cancelled while it waits: its request leaves the screen's queue.
struct StopsWaiting<'a>(&'a Approvals, u64);

impl Drop for StopsWaiting<'_> {
    fn drop(&mut self) {
        self.0.close(self.1);
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ReportInput {
    #[serde(default)]
    done: String,
    /// The structured name of `done`: either one of them is enough.
    summary: Option<String>,
    left_out: Option<String>,
    to_check: Option<String>,
    risks: Option<String>,
    files_touched: Option<Vec<String>>,
    decisions_made: Option<Vec<String>>,
    open_questions: Option<Vec<String>>,
    verification_status: Option<String>,
    next_step_acceptance_criteria: Option<Vec<String>>,
}

const VERIFICATION_STATUSES: [&str; 4] = ["passed", "failed", "partial", "not_run"];

/// The text of `done`, or every problem of the report at once, as JSON the agent can act on.
fn validate_report(input: &ReportInput) -> Result<String, HubError> {
    let mut problems = Vec::new();
    let done = [Some(input.done.as_str()), input.summary.as_deref()]
        .into_iter()
        .flatten()
        .map(str::trim)
        .find(|text| !text.is_empty());
    if done.is_none() {
        problems
            .push(json!({ "field": "done", "message": "say what was done, in done or summary" }));
    }
    if let Some(status) = input.verification_status.as_deref()
        && !VERIFICATION_STATUSES.contains(&status)
    {
        problems.push(json!({
            "field": "verificationStatus",
            "message": format!("use one of: {}", VERIFICATION_STATUSES.join(", ")),
        }));
    }
    let lists = [
        ("filesTouched", &input.files_touched),
        ("decisionsMade", &input.decisions_made),
        ("openQuestions", &input.open_questions),
        (
            "nextStepAcceptanceCriteria",
            &input.next_step_acceptance_criteria,
        ),
    ];
    for (field, list) in lists {
        if list.iter().flatten().any(|entry| entry.trim().is_empty()) {
            problems.push(json!({ "field": field, "message": "no entry can be blank" }));
        }
    }
    match (done, problems.is_empty()) {
        (Some(done), true) => Ok(done.to_owned()),
        _ => Err(HubError::Refused(
            json!({ "error": "invalid_report", "problems": problems }).to_string(),
        )),
    }
}

/// What the structured fields add to the report; nothing when the agent used none of them.
fn structured_sections(input: &ReportInput) -> String {
    let lists = [
        ("Arquivos tocados", &input.files_touched),
        ("Decisões", &input.decisions_made),
        ("Perguntas em aberto", &input.open_questions),
        (
            "Critérios de aceite do próximo passo",
            &input.next_step_acceptance_criteria,
        ),
    ];
    let mut text = String::new();
    for (label, list) in lists {
        let Some(entries) = list.as_ref().filter(|entries| !entries.is_empty()) else {
            continue;
        };
        text.push_str(&format!("\n\n**{label}:**"));
        for entry in entries {
            text.push_str(&format!("\n- {}", entry.trim()));
        }
    }
    if let Some(status) = &input.verification_status {
        text.push_str(&format!("\n\n**Verificação:** {status}"));
    }
    text
}

#[derive(Deserialize)]
struct ProposeDagInput {
    nodes: Vec<ProposedNode>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ProposedNode {
    key: String,
    kind: String,
    title: String,
    description: Option<String>,
    assignee: Option<String>,
    depends_on: Option<Vec<String>>,
    autonomy: Option<String>,
}

#[derive(Deserialize)]
struct DelegationInput {
    to: String,
    task: String,
    item: Option<u32>,
}

#[derive(Deserialize)]
struct PeerQuestionInput {
    to: String,
    question: String,
}

#[derive(Deserialize)]
struct HandoffAssistInput {
    to: String,
    task: String,
}

#[derive(Deserialize)]
struct StaffRequestInput {
    role: String,
    reason: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct TeamMemberInput {
    name: String,
    reports_to: Option<String>,
    area: Option<String>,
    role: Option<String>,
    cli: Option<String>,
    model: Option<String>,
    effort: Option<String>,
}

#[derive(Deserialize)]
struct ListInput {
    number: Option<u32>,
}

#[derive(Deserialize)]
struct CreateItemInput {
    kind: String,
    title: String,
    description: Option<String>,
    parent: Option<u32>,
    assignee: Option<String>,
}

#[derive(Deserialize)]
struct UpdateItemInput {
    number: u32,
    title: Option<String>,
    description: Option<String>,
    status: Option<String>,
    assignee: Option<String>,
    reason: Option<String>,
}

#[derive(Deserialize)]
struct CommentInput {
    number: u32,
    body: String,
}

#[derive(Deserialize)]
struct AttachDocumentInput {
    number: u32,
    name: String,
    content: String,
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
    area: Option<String>,
    instructions: String,
    cli: String,
    model: Option<String>,
    effort: Option<String>,
    reports_to: Option<String>,
    reason: String,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct ListFilesInput {
    folder: Option<String>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct FindFilesInput {
    name: Option<String>,
    text: Option<String>,
    folder: Option<String>,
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
                    area: person.area,
                    instructions: person.instructions,
                    outfit: None,
                    provider,
                    model,
                    voice: None,
                    gender: None,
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

fn list_files(project: &Project, input: &ListFilesInput) -> Result<String, HubError> {
    let walked = list_folder(project.path(), input.folder.as_deref()).map_err(refuse_files)?;
    if walked.files.is_empty() {
        return Ok("The folder is empty.".into());
    }
    let mut text = walked.files.join("\n");
    if walked.truncated {
        text.push_str(&format!(
            "\n\nThere are more files than these {}: list one folder at a time with `folder`, or \
             use find_files.",
            walked.files.len()
        ));
    }
    Ok(text)
}

fn find_files(project: &Project, input: &FindFilesInput) -> Result<String, HubError> {
    let has = |value: &Option<String>| value.as_deref().is_some_and(|text| !text.trim().is_empty());
    if !has(&input.name) && !has(&input.text) {
        return Err(HubError::Refused("say a name or a text to look for".into()));
    }
    let found = find_in_project(
        project.path(),
        input.folder.as_deref(),
        input.name.as_deref().filter(|_| has(&input.name)),
        input.text.as_deref().filter(|_| has(&input.text)),
    )
    .map_err(refuse_files)?;
    if found.matches.is_empty() {
        return Ok("Nothing found.".into());
    }
    let mut text = found.matches.join("\n");
    if found.truncated {
        text.push_str("\n\nThere are more matches: narrow it with `folder` or a longer text.");
    }
    Ok(text)
}

fn refuse_files(error: std::io::Error) -> HubError {
    HubError::Refused(format!("could not read the files: {error}"))
}

fn provider_key(provider: Provider) -> &'static str {
    match provider {
        Provider::Claude => "claude",
        Provider::Antigravity => "antigravity",
    }
}
