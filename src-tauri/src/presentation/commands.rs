use std::{path::PathBuf, sync::Arc};

use tauri::{
    AppHandle, Emitter, Manager, State, WebviewWindow,
    ipc::{InvokeBody, Request, Response},
};
use tauri_plugin_updater::UpdaterExt;
use uuid::Uuid;

use super::{
    dto::{
        AgentDto, AgentInput, ApprovalRequestDto, AttachmentDto, ChangedFileDto, CliExtensionsDto,
        CommentDraftInput, CommentDto, ContextUsageDto, DailySpendDto, DependencyDto,
        DownloadProgressDto, EntryDto, FileDiffDto, GitStatusDto, GodotStatusDto, LiveAgentDto,
        MeetingDto, MeetingMessageDto, MemoryDto, MissingVoicesDto, ModelChoiceDto, ModelDto,
        NewMemberInput, PermissionsDto, PlanLimitDto, PlaybookDto, PluginDto, ProjectBriefDto,
        ProjectDto, ProjectSkillDto, PromptDto, ProposalDto, ProviderDto, ReportedTaskDto,
        ReviewCommentDto, TaskDto, TeamChoiceInput, TeamDto, WorkItemDraftInput, WorkItemDto,
        WorkItemEditInput, WorkflowDto,
    },
    error::CommandError,
    events::TauriEvents,
};
use crate::{
    application::{
        self,
        approvals::{ApprovalAnswer, Approvals},
        commit_changes::{CommitError, CommitScope, commit_changes},
        meetings::Meetings,
        ports::{ModelCatalog, OfficeEvents, PlanAccounts},
        task_runner::TaskRunner,
    },
    application::{
        dag_proposal::{DagProposal, DagProposalRepository, approve_dag, materialize_dag},
        playbooks::{self, PLAYBOOKS},
    },
    context::memory_hygiene::{
        DEFAULT_BUDGET_BYTES, MAX_BUDGET_BYTES, MIN_BUDGET_BYTES, MemoryPushRepository,
        ScopeChange, save_note,
    },
    domain::{
        agent::AgentId,
        agent_name,
        hiring::Proposal,
        meeting::{MeetingId, MeetingTaskKind},
        memory::Memory,
        plugin::Plugin,
        project::ProjectId,
        repositories::{
            AgentRepository, AttachmentRepository, ChatRepository, CommentRepository,
            ConversationRepository, MeetingRepository, MemoryRepository, PluginRepository,
            ProjectRepository, ProjectSkillRepository, ProposalRepository, ReviewRepository,
            TaskRepository, TeamRepository, UsageRepository, WorkItemRepository,
        },
        review_comment::ReviewCommentId,
        seat::Seat,
        task::TaskId,
        team::TeamId,
        work_item::{WorkItem, WorkItemId, WorkItemStatus},
    },
    infrastructure::{
        acp::AcpRuntime,
        attachments::{PastedImageError, PastedImages, read_image as read_image_file},
        cli_installer::CliInstaller,
        git::{GitError, clone_repository, read_git_status, repository_folder_name},
        git_changes::{read_changed_files, read_file_diff},
        git_sync,
        models::CachedModels,
        plans::CliPlans,
        sqlite::SqliteDatabase,
        voice::{DownloadProgress, VoiceKit, VoicePart},
    },
    orchestration::{
        dependency_graph::{Dependency, DependencyRepository, add_dependency},
        merge_queue::{MergeOutcome, MergeSettings, advance_merge_queue},
        sandbox::SandboxRepository,
        verification_runner::GateRepository,
        workflow_engine::{
            AutonomyMode, Reopen, WorkRunRepository, WorkflowEngine, WorkflowSettings,
        },
        workspace_manager::{WorkspaceManager, protected_changes, shared_env},
    },
};

pub type OfficeRunner = TaskRunner<SqliteDatabase, AcpRuntime, TauriEvents>;

fn seat(project_id: Uuid, agent_id: Uuid) -> Seat {
    Seat {
        project_id: ProjectId(project_id),
        agent_id: AgentId(agent_id),
    }
}

#[tauri::command(async)]
pub fn list_projects(
    database: State<'_, Arc<SqliteDatabase>>,
) -> Result<Vec<ProjectDto>, CommandError> {
    Ok(database.list()?.into_iter().map(Into::into).collect())
}

#[tauri::command(async)]
pub fn create_project(
    database: State<'_, Arc<SqliteDatabase>>,
    name: String,
    path: String,
    team: TeamChoiceInput,
) -> Result<ProjectDto, CommandError> {
    let project = application::create_project::create_project(
        &**database,
        &**database,
        &name,
        path.into(),
        team.into(),
    )?;
    Ok(project.into())
}

/// Clones the repository into a new folder of `parent` and opens it as a project.
#[tauri::command(async)]
pub fn clone_project(
    database: State<'_, Arc<SqliteDatabase>>,
    url: String,
    parent: PathBuf,
    name: Option<String>,
    team: TeamChoiceInput,
) -> Result<ProjectDto, CommandError> {
    let folder = repository_folder_name(&url).ok_or_else(|| GitError::InvalidUrl(url.clone()))?;
    let path = parent.join(&folder);
    clone_repository(&url, &path)?;
    let name = name
        .filter(|name| !name.trim().is_empty())
        .unwrap_or(folder);
    let project = application::create_project::create_project(
        &**database,
        &**database,
        &name,
        path,
        team.into(),
    )?;
    Ok(project.into())
}

#[tauri::command(async)]
pub fn change_team(
    database: State<'_, Arc<SqliteDatabase>>,
    project_id: Uuid,
    team: TeamChoiceInput,
) -> Result<ProjectDto, CommandError> {
    let project = application::change_team::change_team(
        &**database,
        &**database,
        &**database,
        ProjectId(project_id),
        team.into(),
    )?;
    Ok(project.into())
}

#[tauri::command(async)]
pub fn list_teams(database: State<'_, Arc<SqliteDatabase>>) -> Result<Vec<TeamDto>, CommandError> {
    Ok(database.list_teams()?.into_iter().map(Into::into).collect())
}

/// `except` is the name on screen, so asking again always brings another one.
/// Without a team, the name is for the CEO.
#[tauri::command(async)]
pub fn suggest_agent_name(
    database: State<'_, Arc<SqliteDatabase>>,
    team_id: Option<Uuid>,
    except: String,
) -> Result<String, CommandError> {
    let team = match team_id {
        Some(team_id) => database.list_by_team(TeamId(team_id))?,
        None => Vec::new(),
    };
    let ceo = database.find_ceo()?;
    let mut taken: Vec<&str> = team
        .iter()
        .chain(&ceo)
        .map(|agent| agent.profile().name.as_str())
        .collect();
    taken.push(&except);
    Ok(agent_name::suggest_name(&taken))
}

#[tauri::command(async)]
pub fn find_ceo(
    database: State<'_, Arc<SqliteDatabase>>,
) -> Result<Option<AgentDto>, CommandError> {
    Ok(database.find_ceo()?.map(Into::into))
}

#[tauri::command(async)]
pub fn create_ceo(
    database: State<'_, Arc<SqliteDatabase>>,
    name: String,
    provider: ProviderDto,
    model: Option<ModelChoiceDto>,
) -> Result<AgentDto, CommandError> {
    let ceo = application::create_ceo::create_ceo(
        &**database,
        name,
        provider.into(),
        model.map(Into::into),
    )?;
    Ok(ceo.into())
}

#[tauri::command(async)]
pub fn list_agents(
    database: State<'_, Arc<SqliteDatabase>>,
    team_id: Uuid,
) -> Result<Vec<AgentDto>, CommandError> {
    let agents = database.list_by_team(TeamId(team_id))?;
    Ok(agents.into_iter().map(Into::into).collect())
}

#[tauri::command(async)]
pub fn create_agent(
    database: State<'_, Arc<SqliteDatabase>>,
    team_id: Uuid,
    agent: AgentInput,
) -> Result<AgentDto, CommandError> {
    let manager = agent.reports_to.map(AgentId);
    let created = application::create_agent::create_agent(
        &**database,
        &**database,
        TeamId(team_id),
        agent.profile.into(),
        manager,
    )?;
    Ok(created.into())
}

#[tauri::command(async)]
pub fn update_agent(
    database: State<'_, Arc<SqliteDatabase>>,
    agent_id: Uuid,
    agent: AgentInput,
) -> Result<AgentDto, CommandError> {
    let manager = agent.reports_to.map(AgentId);
    let updated = application::update_agent::update_agent(
        &**database,
        AgentId(agent_id),
        agent.profile.into(),
        manager,
    )?;
    Ok(updated.into())
}

#[tauri::command(async)]
pub fn describe_project(
    database: State<'_, Arc<SqliteDatabase>>,
    project_id: Uuid,
    brief: ProjectBriefDto,
) -> Result<ProjectDto, CommandError> {
    let ProjectBriefDto { kind, scope, tags } = brief;
    let project = application::describe_project::describe_project(
        &**database,
        ProjectId(project_id),
        &kind,
        &scope,
        &tags,
    )?;
    Ok(project.into())
}

#[tauri::command(async)]
pub fn list_candidates(
    database: State<'_, Arc<SqliteDatabase>>,
    project_id: Uuid,
) -> Result<ProposalDto, CommandError> {
    Ok(database.proposal_of(ProjectId(project_id))?.into())
}

#[tauri::command(async)]
pub fn discard_proposal(
    database: State<'_, Arc<SqliteDatabase>>,
    project_id: Uuid,
) -> Result<(), CommandError> {
    Ok(database.save_proposal(ProjectId(project_id), &Proposal::default())?)
}

#[tauri::command(async)]
pub fn hire_team(
    database: State<'_, Arc<SqliteDatabase>>,
    project_id: Uuid,
    new_team: Option<String>,
    members: Vec<NewMemberInput>,
) -> Result<(), CommandError> {
    Ok(application::hire_team::hire_team(
        &**database,
        ProjectId(project_id),
        new_team.as_deref(),
        members.into_iter().map(Into::into).collect(),
    )?)
}

#[tauri::command(async)]
pub fn list_prompts(
    database: State<'_, Arc<SqliteDatabase>>,
) -> Result<Vec<PromptDto>, CommandError> {
    let prompts = application::prompts::list_prompts(&**database)?;
    Ok(prompts.into_iter().map(Into::into).collect())
}

#[tauri::command(async)]
pub fn save_prompt(
    database: State<'_, Arc<SqliteDatabase>>,
    id: String,
    text: String,
) -> Result<(), CommandError> {
    Ok(application::prompts::save_prompt(&**database, &id, &text)?)
}

#[tauri::command(async)]
pub fn reset_prompt(
    database: State<'_, Arc<SqliteDatabase>>,
    id: String,
) -> Result<(), CommandError> {
    Ok(application::prompts::reset_prompt(&**database, &id)?)
}

/// `None` when the project's folder is not a git repository.
#[tauri::command(async)]
pub fn read_project_git(
    database: State<'_, Arc<SqliteDatabase>>,
    project_id: Uuid,
) -> Result<Option<GitStatusDto>, CommandError> {
    let project = ProjectRepository::find(&**database, ProjectId(project_id))?
        .ok_or_else(CommandError::project_not_found)?;
    Ok(read_git_status(project.path())?.map(Into::into))
}

/// `None` when the project's folder is not a git repository.
#[tauri::command(async)]
pub fn list_project_changes(
    database: State<'_, Arc<SqliteDatabase>>,
    project_id: Uuid,
) -> Result<Option<Vec<ChangedFileDto>>, CommandError> {
    let project = ProjectRepository::find(&**database, ProjectId(project_id))?
        .ok_or_else(CommandError::project_not_found)?;
    let Some(files) = read_changed_files(project.path())? else {
        return Ok(None);
    };
    let mut files: Vec<ChangedFileDto> = files.into_iter().map(Into::into).collect();
    let patterns = WorkRunRepository::protected_paths(&**database, ProjectId(project_id))?;
    let paths: Vec<String> = files.iter().map(|file| file.path().to_owned()).collect();
    let protected = protected_changes(project.path(), &patterns, &paths)
        .map_err(|error| CommandError::from(CommitError::from(error)))?;
    for file in files
        .iter_mut()
        .filter(|file| protected.iter().any(|path| path == file.path()))
    {
        file.mark_protected();
    }
    Ok(Some(files))
}

/// The commands that the agents of the project may not run. A best-effort guardrail against
/// slips, not a security boundary: a script or a subshell gets around it.
#[tauri::command(async)]
pub fn read_sandbox_rules(
    database: State<'_, Arc<SqliteDatabase>>,
    project_id: Uuid,
) -> Result<Vec<String>, CommandError> {
    let policy = SandboxRepository::denied_commands(&**database, ProjectId(project_id))?;
    Ok(policy.rules().to_vec())
}

#[tauri::command(async)]
pub fn save_sandbox_rules(
    database: State<'_, Arc<SqliteDatabase>>,
    project_id: Uuid,
    rules: Vec<String>,
) -> Result<(), CommandError> {
    Ok(SandboxRepository::set_denied_commands(
        &**database,
        ProjectId(project_id),
        &rules,
    )?)
}

/// The most effort that the agent may ask of its CLI on this card. `None` removes the cap.
#[tauri::command(async)]
pub fn set_work_item_max_effort(
    database: State<'_, Arc<SqliteDatabase>>,
    item_id: Uuid,
    max_effort: Option<String>,
) -> Result<(), CommandError> {
    Ok(SandboxRepository::set_max_effort(
        &**database,
        WorkItemId(item_id),
        max_effort.as_deref(),
    )?)
}

/// The globs of tracked files that agents may not change or commit.
#[tauri::command(async)]
pub fn read_protected_paths(
    database: State<'_, Arc<SqliteDatabase>>,
    project_id: Uuid,
) -> Result<Vec<String>, CommandError> {
    Ok(WorkRunRepository::protected_paths(
        &**database,
        ProjectId(project_id),
    )?)
}

#[tauri::command(async)]
pub fn save_protected_paths(
    database: State<'_, Arc<SqliteDatabase>>,
    project_id: Uuid,
    patterns: Vec<String>,
) -> Result<(), CommandError> {
    let patterns: Vec<String> = patterns
        .into_iter()
        .map(|pattern| pattern.trim().to_owned())
        .filter(|pattern| !pattern.is_empty())
        .collect();
    Ok(WorkRunRepository::set_protected_paths(
        &**database,
        ProjectId(project_id),
        &patterns,
    )?)
}

/// Commits the chosen `files` of the project's folder, or everything in the worktree of `run_id`.
/// Without one of the two there is nothing to commit: the folder is never added whole.
#[tauri::command(async)]
pub fn commit_project_changes(
    database: State<'_, Arc<SqliteDatabase>>,
    project_id: Uuid,
    message: String,
    files: Option<Vec<String>>,
    run_id: Option<Uuid>,
) -> Result<(), CommandError> {
    let project = ProjectRepository::find(&**database, ProjectId(project_id))?
        .ok_or_else(CommandError::project_not_found)?;
    let scope = match run_id {
        Some(run_id) => CommitScope::Run(run_id),
        None => CommitScope::Files(files.unwrap_or_default()),
    };
    Ok(commit_changes(
        &**database,
        ProjectId(project_id),
        project.path(),
        scope,
        &message,
    )?)
}

/// The agent writes the message, and the person edits it before committing.
#[tauri::command]
pub async fn suggest_commit_message(
    database: State<'_, Arc<SqliteDatabase>>,
    runner: State<'_, Arc<OfficeRunner>>,
    project_id: Uuid,
    agent_id: Uuid,
) -> Result<String, CommandError> {
    let project = ProjectRepository::find(&**database, ProjectId(project_id))?
        .ok_or_else(CommandError::project_not_found)?;
    let changes = git_sync::describe_changes(project.path())?;
    Ok(runner
        .write_commit_message(seat(project_id, agent_id), &changes)
        .await?)
}

#[tauri::command(async)]
pub fn push_project(
    database: State<'_, Arc<SqliteDatabase>>,
    project_id: Uuid,
) -> Result<(), CommandError> {
    let project = ProjectRepository::find(&**database, ProjectId(project_id))?
        .ok_or_else(CommandError::project_not_found)?;
    Ok(git_sync::push(project.path())?)
}

#[tauri::command(async)]
pub fn pull_project(
    database: State<'_, Arc<SqliteDatabase>>,
    project_id: Uuid,
) -> Result<(), CommandError> {
    let project = ProjectRepository::find(&**database, ProjectId(project_id))?
        .ok_or_else(CommandError::project_not_found)?;
    Ok(git_sync::pull(project.path())?)
}

#[tauri::command(async)]
pub fn read_project_diff(
    database: State<'_, Arc<SqliteDatabase>>,
    project_id: Uuid,
    path: String,
) -> Result<FileDiffDto, CommandError> {
    let project = ProjectRepository::find(&**database, ProjectId(project_id))?
        .ok_or_else(CommandError::project_not_found)?;
    Ok(read_file_diff(project.path(), &path)?.into())
}

#[tauri::command(async)]
pub fn list_memories(
    database: State<'_, Arc<SqliteDatabase>>,
    project_id: Uuid,
) -> Result<Vec<MemoryDto>, CommandError> {
    let memories = database.memories_of(ProjectId(project_id))?;
    let name_of = |id: Option<AgentId>| -> Result<Option<String>, CommandError> {
        let Some(id) = id else {
            return Ok(None);
        };
        let agent = AgentRepository::find(&**database, id)?;
        Ok(agent.map(|agent| agent.profile().name.clone()))
    };
    memories
        .iter()
        .map(|memory| {
            let author = name_of(memory.author_id())?;
            let owner = name_of(memory.owner_id())?;
            Ok(MemoryDto::new(memory, author, owner))
        })
        .collect()
}

/// Replaces the memory with the same owner and title. Without `owner_id` it is the project's.
#[tauri::command(async)]
pub fn save_memory(
    database: State<'_, Arc<SqliteDatabase>>,
    project_id: Uuid,
    owner_id: Option<Uuid>,
    title: String,
    text: String,
) -> Result<(), CommandError> {
    let project = ProjectRepository::find(&**database, ProjectId(project_id))?
        .ok_or_else(CommandError::project_not_found)?;
    let project_id = ProjectId(project_id);
    let memory = match owner_id {
        Some(owner) => Memory::personal(project_id, AgentId(owner), &title, &text)?,
        None => Memory::new(project_id, &title, &text, None)?,
    };
    // Editing the text keeps the files the note is about.
    Ok(save_note(
        &**database,
        project.path(),
        memory,
        ScopeChange::default(),
    )?)
}

/// What the notes pushed to an agent may take of its prompt, in bytes.
#[tauri::command(async)]
pub fn read_memory_budget(
    database: State<'_, Arc<SqliteDatabase>>,
    project_id: Uuid,
) -> Result<usize, CommandError> {
    let chosen = MemoryPushRepository::inject_budget(&**database, ProjectId(project_id))?;
    Ok(chosen.unwrap_or(DEFAULT_BUDGET_BYTES))
}

#[tauri::command(async)]
pub fn save_memory_budget(
    database: State<'_, Arc<SqliteDatabase>>,
    project_id: Uuid,
    bytes: usize,
) -> Result<(), CommandError> {
    let bytes = bytes.clamp(MIN_BUDGET_BYTES, MAX_BUDGET_BYTES);
    Ok(MemoryPushRepository::set_inject_budget(
        &**database,
        ProjectId(project_id),
        Some(bytes),
    )?)
}

#[tauri::command(async)]
pub fn delete_memory(
    database: State<'_, Arc<SqliteDatabase>>,
    project_id: Uuid,
    owner_id: Option<Uuid>,
    title: String,
) -> Result<(), CommandError> {
    database.delete_memory(ProjectId(project_id), owner_id.map(AgentId), &title)?;
    Ok(())
}

#[tauri::command(async)]
pub fn list_project_skills(
    database: State<'_, Arc<SqliteDatabase>>,
    project_id: Uuid,
) -> Result<Vec<ProjectSkillDto>, CommandError> {
    let skills = database.project_skills_of(ProjectId(project_id))?;
    Ok(skills.iter().map(Into::into).collect())
}

/// Replaces the skill with the same name.
#[tauri::command(async)]
pub fn save_project_skill(
    database: State<'_, Arc<SqliteDatabase>>,
    project_id: Uuid,
    name: String,
    description: String,
    steps: String,
) -> Result<(), CommandError> {
    application::project_skills::save_project_skill(
        &**database,
        ProjectId(project_id),
        &name,
        &description,
        &steps,
    )?;
    Ok(())
}

#[tauri::command(async)]
pub fn delete_project_skill(
    database: State<'_, Arc<SqliteDatabase>>,
    project_id: Uuid,
    name: String,
) -> Result<(), CommandError> {
    database.delete_project_skill(ProjectId(project_id), &name)?;
    Ok(())
}

#[tauri::command(async)]
pub fn list_review_comments(
    database: State<'_, Arc<SqliteDatabase>>,
    project_id: Uuid,
) -> Result<Vec<ReviewCommentDto>, CommandError> {
    let comments = database.review_comments_of(ProjectId(project_id))?;
    Ok(comments.iter().map(Into::into).collect())
}

#[tauri::command(async)]
pub fn add_review_comment(
    database: State<'_, Arc<SqliteDatabase>>,
    project_id: Uuid,
    draft: CommentDraftInput,
) -> Result<ReviewCommentDto, CommandError> {
    let comment = application::review_comments::add_review_comment(
        &**database,
        ProjectId(project_id),
        draft.into(),
    )?;
    Ok((&comment).into())
}

#[tauri::command(async)]
pub fn reword_review_comment(
    database: State<'_, Arc<SqliteDatabase>>,
    id: Uuid,
    body: String,
) -> Result<ReviewCommentDto, CommandError> {
    let comment = application::review_comments::reword_review_comment(
        &**database,
        ReviewCommentId(id),
        &body,
    )?;
    Ok((&comment).into())
}

#[tauri::command(async)]
pub fn resolve_review_comment(
    database: State<'_, Arc<SqliteDatabase>>,
    id: Uuid,
    is_resolved: bool,
) -> Result<ReviewCommentDto, CommandError> {
    let comment = application::review_comments::resolve_review_comment(
        &**database,
        ReviewCommentId(id),
        is_resolved,
    )?;
    Ok((&comment).into())
}

#[tauri::command(async)]
pub fn delete_review_comment(
    database: State<'_, Arc<SqliteDatabase>>,
    id: Uuid,
) -> Result<(), CommandError> {
    Ok(application::review_comments::delete_review_comment(
        &**database,
        ReviewCommentId(id),
    )?)
}

#[tauri::command(async)]
pub fn list_cli_extensions(
    app: AppHandle,
    database: State<'_, Arc<SqliteDatabase>>,
    project_id: Uuid,
) -> Result<CliExtensionsDto, CommandError> {
    let home = app
        .path()
        .home_dir()
        .map_err(|error| CommandError::home_not_found(&error))?;
    let found = application::cli_extensions::list_cli_extensions(
        &**database,
        ProjectId(project_id),
        &home,
    )?;
    Ok(found.into())
}

#[tauri::command(async)]
pub fn list_plugins(
    database: State<'_, Arc<SqliteDatabase>>,
    project_id: Uuid,
) -> Result<Vec<PluginDto>, CommandError> {
    let plugins = application::plugins::list_plugins(&**database, ProjectId(project_id))?;
    Ok(plugins.into_iter().map(Into::into).collect())
}

#[tauri::command(async)]
pub fn get_godot_status(
    database: State<'_, Arc<SqliteDatabase>>,
    project_id: Uuid,
) -> Result<GodotStatusDto, CommandError> {
    let status = application::godot::godot_status(
        &**database,
        crate::infrastructure::godot::godot_version,
        ProjectId(project_id),
    )?;
    Ok(status.into())
}

/// A blank path forgets the saved one.
#[tauri::command(async)]
pub fn set_godot_executable(
    database: State<'_, Arc<SqliteDatabase>>,
    project_id: Uuid,
    executable_path: String,
) -> Result<GodotStatusDto, CommandError> {
    let status = application::godot::set_godot_executable(
        &**database,
        crate::infrastructure::godot::godot_version,
        ProjectId(project_id),
        &executable_path,
    )?;
    Ok(status.into())
}

/// Turns on the plugins that the folder of the project is for, once. Returns the ones that the
/// owner has not been told about yet.
#[tauri::command(async)]
pub fn detect_plugins(
    database: State<'_, Arc<SqliteDatabase>>,
    project_id: Uuid,
) -> Result<Vec<PluginDto>, CommandError> {
    let project_id = ProjectId(project_id);
    let project = ProjectRepository::find(&**database, project_id)?
        .ok_or_else(CommandError::project_not_found)?;
    let found = application::plugins::detect_plugins(&**database, project_id, project.path())?;
    Ok(found
        .into_iter()
        .map(|plugin| (plugin, true).into())
        .collect())
}

#[tauri::command(async)]
pub fn acknowledge_plugin_detection(
    database: State<'_, Arc<SqliteDatabase>>,
    project_id: Uuid,
    plugin_id: String,
) -> Result<(), CommandError> {
    let plugin = Plugin::from_id(&plugin_id).ok_or_else(CommandError::plugin_not_found)?;
    database.acknowledge_detection(ProjectId(project_id), plugin)?;
    Ok(())
}

#[tauri::command(async)]
pub fn set_plugin_enabled(
    database: State<'_, Arc<SqliteDatabase>>,
    project_id: Uuid,
    plugin_id: String,
    enabled: bool,
) -> Result<(), CommandError> {
    let plugin = Plugin::from_id(&plugin_id).ok_or_else(CommandError::plugin_not_found)?;
    application::plugins::set_plugin_enabled(&**database, ProjectId(project_id), plugin, enabled)?;
    Ok(())
}

#[tauri::command(async)]
pub fn list_documents(
    database: State<'_, Arc<SqliteDatabase>>,
    project_id: Uuid,
) -> Result<Vec<String>, CommandError> {
    let project_id = ProjectId(project_id);
    Ok(application::documents::list_documents(
        &**database,
        project_id,
    )?)
}

#[tauri::command(async)]
pub fn find_project_files(
    database: State<'_, Arc<SqliteDatabase>>,
    project_id: Uuid,
    query: String,
) -> Result<Vec<String>, CommandError> {
    let project_id = ProjectId(project_id);
    Ok(application::documents::find_files(
        &**database,
        project_id,
        &query,
    )?)
}

#[tauri::command(async)]
pub fn read_document(
    database: State<'_, Arc<SqliteDatabase>>,
    project_id: Uuid,
    path: PathBuf,
) -> Result<String, CommandError> {
    let project_id = ProjectId(project_id);
    Ok(application::documents::read_document(
        &**database,
        project_id,
        &path,
    )?)
}

#[tauri::command(async)]
pub fn list_tasks(
    database: State<'_, Arc<SqliteDatabase>>,
    project_id: Uuid,
    agent_id: Uuid,
    archived: Option<bool>,
) -> Result<Vec<TaskDto>, CommandError> {
    let tasks = database.tasks_shown(seat(project_id, agent_id), archived.unwrap_or(false))?;
    Ok(tasks.iter().map(Into::into).collect())
}

#[tauri::command(async)]
pub fn list_entries(
    database: State<'_, Arc<SqliteDatabase>>,
    project_id: Uuid,
    agent_id: Uuid,
    archived: Option<bool>,
) -> Result<Vec<EntryDto>, CommandError> {
    let seat = seat(project_id, agent_id);
    let entries = database.entries_shown(seat, archived.unwrap_or(false))?;
    Ok(entries
        .iter()
        .map(|entry| EntryDto::new(seat, entry))
        .collect())
}

#[tauri::command]
pub async fn assign_task(
    runner: State<'_, Arc<OfficeRunner>>,
    project_id: Uuid,
    agent_id: Uuid,
    description: String,
) -> Result<TaskDto, CommandError> {
    let task = runner.assign_task(seat(project_id, agent_id), &description)?;
    Ok((&task).into())
}

/// How many tasks the app took up again when it opened.
#[tauri::command]
pub fn recovered_task_count(runner: State<'_, Arc<OfficeRunner>>) -> usize {
    runner.recovered_count()
}

#[tauri::command]
pub async fn send_task_now(
    runner: State<'_, Arc<OfficeRunner>>,
    task_id: Uuid,
) -> Result<(), CommandError> {
    Ok(runner.send_now(TaskId(task_id))?)
}

#[tauri::command(async)]
pub fn cancel_all_tasks(runner: State<'_, Arc<OfficeRunner>>) -> Result<(), CommandError> {
    Ok(runner.cancel_all()?)
}

/// Forgets the conversation with the agent, which starts a new chat with its next task.
#[tauri::command(async)]
pub fn clear_chat(
    runner: State<'_, Arc<OfficeRunner>>,
    project_id: Uuid,
    agent_id: Uuid,
) -> Result<(), CommandError> {
    Ok(runner.clear_chat(seat(project_id, agent_id))?)
}

#[tauri::command(async)]
pub fn cancel_task(
    runner: State<'_, Arc<OfficeRunner>>,
    task_id: Uuid,
) -> Result<(), CommandError> {
    Ok(runner.cancel_task(TaskId(task_id))?)
}

/// Everything done for the user's request that `task_id` is part of.
#[tauri::command(async)]
pub fn cycle_report(
    database: State<'_, Arc<SqliteDatabase>>,
    task_id: Uuid,
) -> Result<Vec<ReportedTaskDto>, CommandError> {
    let report = application::cycle_report::cycle_report(&**database, TaskId(task_id))?;
    Ok(report.into_iter().map(Into::into).collect())
}

#[tauri::command(async)]
pub fn list_working_agents(runner: State<'_, Arc<OfficeRunner>>) -> Vec<LiveAgentDto> {
    runner.working_agents().iter().map(Into::into).collect()
}

#[tauri::command(async)]
pub fn list_context_usage(
    database: State<'_, Arc<SqliteDatabase>>,
) -> Result<Vec<ContextUsageDto>, CommandError> {
    let chats = database.current_chats()?;
    Ok(chats
        .iter()
        .map(|chat| ContextUsageDto::new(chat.seat, chat.context))
        .collect())
}

/// `days` counts back from now; `None` reads everything.
#[tauri::command(async)]
pub fn list_daily_spends(
    database: State<'_, Arc<SqliteDatabase>>,
    days: Option<u32>,
    utc_offset_minutes: i32,
) -> Result<Vec<DailySpendDto>, CommandError> {
    let spends = database.daily_spends(days, utc_offset_minutes)?;
    Ok(spends.into_iter().map(Into::into).collect())
}

#[tauri::command]
pub fn list_pending_approvals(approvals: State<'_, Arc<Approvals>>) -> Vec<ApprovalRequestDto> {
    approvals.pending().iter().map(Into::into).collect()
}

/// `false` when the agent already gave up waiting, so that the screen just drops the request.
#[tauri::command]
pub fn answer_approval(
    approvals: State<'_, Arc<Approvals>>,
    id: u64,
    approved: bool,
    comment: String,
) -> bool {
    approvals.answer(id, ApprovalAnswer { approved, comment })
}

#[tauri::command(async)]
pub fn answer_permission(
    runner: State<'_, Arc<OfficeRunner>>,
    project_id: Uuid,
    agent_id: Uuid,
    permission_id: u64,
    option_id: String,
) -> Result<(), CommandError> {
    Ok(runner.answer_permission(seat(project_id, agent_id), permission_id, option_id)?)
}

#[tauri::command(async)]
pub fn set_permissions(
    runner: State<'_, Arc<OfficeRunner>>,
    project_id: Uuid,
    permissions: PermissionsDto,
) -> Result<ProjectDto, CommandError> {
    Ok(runner
        .set_permissions(ProjectId(project_id), permissions.into())?
        .into())
}

/// `None` takes the limit off.
#[tauri::command(async)]
pub fn set_cycle_cost_cap(
    runner: State<'_, Arc<OfficeRunner>>,
    project_id: Uuid,
    micros: Option<u64>,
) -> Result<ProjectDto, CommandError> {
    Ok(runner
        .set_cycle_cost_cap(ProjectId(project_id), micros)?
        .into())
}

#[tauri::command(async)]
pub fn set_idle_renewal_percent(
    runner: State<'_, Arc<OfficeRunner>>,
    project_id: Uuid,
    percent: u8,
) -> Result<ProjectDto, CommandError> {
    Ok(runner
        .set_idle_renewal_percent(ProjectId(project_id), percent)?
        .into())
}

/// Renews the chat of every idle agent of the project now. Returns how many were renewed.
#[tauri::command]
pub async fn renew_idle_chats(
    runner: State<'_, Arc<OfficeRunner>>,
    project_id: Uuid,
) -> Result<usize, CommandError> {
    Ok(runner.renew_idle_chats(Some(ProjectId(project_id))).await?)
}

#[tauri::command]
pub async fn renew_agent_chat(
    runner: State<'_, Arc<OfficeRunner>>,
    project_id: Uuid,
    agent_id: Uuid,
) -> Result<bool, CommandError> {
    Ok(runner.renew_agent_chat(seat(project_id, agent_id)).await?)
}

#[tauri::command(async)]
pub fn set_ceo_updates(
    runner: State<'_, Arc<OfficeRunner>>,
    project_id: Uuid,
    on: bool,
) -> Result<ProjectDto, CommandError> {
    Ok(runner.set_ceo_updates(ProjectId(project_id), on)?.into())
}

#[tauri::command(async)]
pub fn set_resumes_after_limit(
    runner: State<'_, Arc<OfficeRunner>>,
    project_id: Uuid,
    resumes: bool,
) -> Result<ProjectDto, CommandError> {
    Ok(runner
        .set_resumes_after_limit(ProjectId(project_id), resumes)?
        .into())
}

#[tauri::command]
pub async fn list_models(
    models: State<'_, CachedModels>,
    provider: ProviderDto,
) -> Result<Vec<ModelDto>, CommandError> {
    let models = ModelCatalog::list(&*models, provider.into()).await?;
    Ok(models.into_iter().map(Into::into).collect())
}

#[tauri::command]
pub async fn list_plan_limits(
    plans: State<'_, CliPlans>,
    provider: ProviderDto,
    fresh: Option<bool>,
) -> Result<Vec<PlanLimitDto>, CommandError> {
    let limits = match fresh {
        Some(true) => plans.fresh_limits(provider.into()).await?,
        _ => plans.limits(provider.into()).await?,
    };
    Ok(limits.into_iter().map(Into::into).collect())
}

#[tauri::command]
pub async fn install_cli(
    installer: State<'_, CliInstaller>,
    provider: ProviderDto,
) -> Result<(), CommandError> {
    Ok(installer.install(provider.into()).await?)
}

#[tauri::command]
pub async fn start_login(
    plans: State<'_, CliPlans>,
    provider: ProviderDto,
) -> Result<String, CommandError> {
    Ok(plans.start_login(provider.into()).await?)
}

#[tauri::command]
pub async fn finish_login(
    plans: State<'_, CliPlans>,
    provider: ProviderDto,
    code: String,
) -> Result<(), CommandError> {
    Ok(plans.finish_login(provider.into(), &code).await?)
}

/// Megabytes still to download before dictating, or `None` when it is ready.
#[tauri::command]
pub fn missing_dictation(voice: State<'_, Arc<VoiceKit>>) -> Option<u64> {
    megabytes(&voice.missing(&[VoicePart::Dictation]))
}

/// Megabytes still to download before hearing the agent, or `None` when it is ready.
#[tauri::command(async)]
pub fn missing_speech(
    database: State<'_, Arc<SqliteDatabase>>,
    voice: State<'_, Arc<VoiceKit>>,
    agent_id: Uuid,
) -> Result<Option<u64>, CommandError> {
    let parts = speech_parts(&database, agent_id)?;
    Ok(megabytes(&voice.missing(&parts)))
}

/// For the first launch, before the user needs them.
#[tauri::command(async)]
pub fn missing_voices(voice: State<'_, Arc<VoiceKit>>) -> MissingVoicesDto {
    MissingVoicesDto {
        dictation: megabytes(&voice.missing(&[VoicePart::Dictation])),
        speech: megabytes(&voice.missing(&VoicePart::every_voice())),
    }
}

#[tauri::command]
pub async fn install_voices(
    app: AppHandle,
    voice: State<'_, Arc<VoiceKit>>,
    dictation: bool,
    speech: bool,
) -> Result<(), CommandError> {
    let mut parts = Vec::new();
    if dictation {
        parts.push(VoicePart::Dictation);
    }
    if speech {
        parts.extend(VoicePart::every_voice());
    }
    Ok(voice.install(&parts, report_download(app)).await?)
}

#[tauri::command]
pub async fn install_dictation(
    app: AppHandle,
    voice: State<'_, Arc<VoiceKit>>,
) -> Result<(), CommandError> {
    Ok(voice
        .install(&[VoicePart::Dictation], report_download(app))
        .await?)
}

#[tauri::command]
pub async fn install_speech(
    app: AppHandle,
    database: State<'_, Arc<SqliteDatabase>>,
    voice: State<'_, Arc<VoiceKit>>,
    agent_id: Uuid,
) -> Result<(), CommandError> {
    let parts = speech_parts(&database, agent_id)?;
    Ok(voice.install(&parts, report_download(app)).await?)
}

/// The body is the recording: mono, 16 kHz, 32-bit floats in little endian.
#[tauri::command]
pub async fn transcribe(
    voice: State<'_, Arc<VoiceKit>>,
    request: Request<'_>,
) -> Result<String, CommandError> {
    Ok(voice.transcribe(recording(&request)?).await?)
}

/// What the user said so far, while still recording. Same body as `transcribe`.
#[tauri::command]
pub async fn transcribe_draft(
    voice: State<'_, Arc<VoiceKit>>,
    request: Request<'_>,
) -> Result<String, CommandError> {
    Ok(voice.transcribe_draft(recording(&request)?).await?)
}

fn recording(request: &Request<'_>) -> Result<Vec<f32>, CommandError> {
    let InvokeBody::Raw(bytes) = request.body() else {
        return Err(CommandError::invalid_audio());
    };
    if bytes.len() % 4 != 0 {
        return Err(CommandError::invalid_audio());
    }
    Ok(bytes
        .as_chunks::<4>()
        .0
        .iter()
        .map(|sample| f32::from_le_bytes(*sample))
        .collect())
}

/// The body is the image. The `x-file-extension` header says which kind it is. Returns the path
/// where it was saved.
#[tauri::command(async)]
pub fn save_pasted_image(
    images: State<'_, Arc<PastedImages>>,
    request: Request<'_>,
) -> Result<String, CommandError> {
    let InvokeBody::Raw(bytes) = request.body() else {
        return Err(PastedImageError::Empty.into());
    };
    let extension = request
        .headers()
        .get("x-file-extension")
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default();
    Ok(images.save(extension, bytes)?.display().to_string())
}

/// Returns the bytes of an image on disk, so that the chat can show it.
#[tauri::command(async)]
pub fn read_image(path: PathBuf) -> Result<Response, CommandError> {
    Ok(Response::new(read_image_file(&path)?))
}

/// Returns a WAV file in the agent's voice.
#[tauri::command]
pub async fn read_aloud(
    database: State<'_, Arc<SqliteDatabase>>,
    voice: State<'_, Arc<VoiceKit>>,
    agent_id: Uuid,
    text: String,
) -> Result<Response, CommandError> {
    let wav = application::read_aloud::read_aloud(&**database, &**voice, AgentId(agent_id), &text)
        .await?;
    Ok(Response::new(wav))
}

fn speech_parts(database: &SqliteDatabase, agent_id: Uuid) -> Result<[VoicePart; 2], CommandError> {
    let agent = AgentRepository::find(database, AgentId(agent_id))?
        .ok_or_else(CommandError::agent_not_found)?;
    Ok(VoicePart::for_voice(agent.voice()))
}

fn megabytes(missing: &[VoicePart]) -> Option<u64> {
    let total = missing.iter().map(|part| part.megabytes()).sum();
    (total > 0).then_some(total)
}

fn report_download(app: AppHandle) -> impl Fn(DownloadProgress) + Send + Sync + 'static {
    move |progress| {
        let payload = DownloadProgressDto::from(progress);
        if let Err(error) = app.emit("voice-download", payload) {
            eprintln!("could not emit voice-download: {error}");
        }
    }
}

/// The version waiting on GitHub, or `None` when this one is the latest.
#[tauri::command]
pub async fn check_update(app: AppHandle) -> Result<Option<String>, CommandError> {
    let update = app.updater()?.check().await?;
    Ok(update.map(|update| update.version))
}

/// Downloads the latest version, installs it and opens it in place of this one.
#[tauri::command]
pub async fn install_update(app: AppHandle, window: WebviewWindow) -> Result<(), CommandError> {
    if window.label() != "main" {
        return Err(CommandError::not_main_window());
    }
    let update = app
        .updater()?
        .check()
        .await?
        .ok_or_else(CommandError::no_update)?;
    let package = update.download(|_, _| {}, || {}).await?;
    // The Windows installer closes the app as soon as it starts, leaving no time to stop the agents.
    #[cfg(windows)]
    crate::stop_agents(&app).await;
    update.install(package)?;
    crate::stop_agents(&app).await;
    app.restart();
}

#[tauri::command(async)]
pub fn list_work_items(
    database: State<'_, Arc<SqliteDatabase>>,
    project_id: Uuid,
) -> Result<Vec<WorkItemDto>, CommandError> {
    let items = database.work_items_of(ProjectId(project_id))?;
    Ok(items.iter().map(Into::into).collect())
}

#[tauri::command(async)]
pub fn list_comments(
    database: State<'_, Arc<SqliteDatabase>>,
    work_item_id: Uuid,
) -> Result<Vec<CommentDto>, CommandError> {
    let comments = database.comments_of(WorkItemId(work_item_id))?;
    Ok(comments.iter().map(Into::into).collect())
}

#[tauri::command(async)]
pub fn add_comment(
    database: State<'_, Arc<SqliteDatabase>>,
    work_item_id: Uuid,
    body: String,
) -> Result<CommentDto, CommandError> {
    let comment =
        application::work_items::add_comment(&**database, WorkItemId(work_item_id), None, &body)?;
    Ok((&comment).into())
}

#[tauri::command(async)]
pub fn list_attachments(
    database: State<'_, Arc<SqliteDatabase>>,
    work_item_id: Uuid,
) -> Result<Vec<AttachmentDto>, CommandError> {
    let attachments = database.attachments_of(WorkItemId(work_item_id))?;
    Ok(attachments.iter().map(Into::into).collect())
}

#[tauri::command(async)]
pub fn attach_document(
    database: State<'_, Arc<SqliteDatabase>>,
    work_item_id: Uuid,
    name: String,
    content: String,
) -> Result<AttachmentDto, CommandError> {
    let attachment = application::work_items::attach_document(
        &**database,
        WorkItemId(work_item_id),
        None,
        &name,
        &content,
    )?;
    Ok((&attachment).into())
}

#[tauri::command]
pub async fn create_work_item(
    database: State<'_, Arc<SqliteDatabase>>,
    runner: State<'_, Arc<OfficeRunner>>,
    project_id: Uuid,
    draft: WorkItemDraftInput,
) -> Result<WorkItemDto, CommandError> {
    let item = application::work_items::create_work_item(
        &**database,
        ProjectId(project_id),
        None,
        draft.into(),
    )?;
    let item = start_if_assigned(&database, &runner, item)?;
    Ok((&item).into())
}

#[tauri::command]
pub async fn edit_work_item(
    database: State<'_, Arc<SqliteDatabase>>,
    runner: State<'_, Arc<OfficeRunner>>,
    id: Uuid,
    edit: WorkItemEditInput,
) -> Result<WorkItemDto, CommandError> {
    let item = application::work_items::edit_work_item(&**database, WorkItemId(id), edit.into())?;
    let item = start_if_assigned(&database, &runner, item)?;
    Ok((&item).into())
}

/// A to-do card that has an owner is work for them, so they start it without being asked.
fn start_if_assigned(
    database: &Arc<SqliteDatabase>,
    runner: &Arc<OfficeRunner>,
    item: WorkItem,
) -> Result<WorkItem, CommandError> {
    let Some(assignee_id) = item
        .assignee_id()
        .filter(|_| item.status() == WorkItemStatus::Todo)
    else {
        return Ok(item);
    };
    let description = format!(
        "{}\n\nEste é o card #{} do quadro, \"{}\".",
        item.description(),
        item.number(),
        item.title()
    );
    let seat = Seat {
        project_id: item.project_id(),
        agent_id: assignee_id,
    };
    runner.assign_task(seat, description.trim())?;
    let edit = application::work_items::WorkItemEdit {
        title: item.title().to_owned(),
        description: item.description().to_owned(),
        status: WorkItemStatus::InProgress,
        assignee_id: Some(assignee_id),
    };
    Ok(application::work_items::edit_work_item(
        &**database,
        item.id(),
        edit,
    )?)
}

#[tauri::command(async)]
pub fn list_meetings(
    database: State<'_, Arc<SqliteDatabase>>,
    project_id: Uuid,
) -> Result<Vec<MeetingDto>, CommandError> {
    let meetings = database.meetings_of(ProjectId(project_id))?;
    meetings
        .iter()
        .map(|meeting| {
            let writing = database.is_writing_minutes(meeting.id())?;
            Ok(MeetingDto::from(meeting).writing_minutes(writing))
        })
        .collect()
}

/// The meeting that a task belongs to and whether the owner is waiting for it: only the CEO's
/// summary and minutes call for an alert, not the speeches that come before.
#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MeetingTaskDto {
    meeting_id: Uuid,
    awaits_owner: bool,
}

#[tauri::command(async)]
pub fn meeting_of_task(
    database: State<'_, Arc<SqliteDatabase>>,
    task_id: Uuid,
) -> Result<Option<MeetingTaskDto>, CommandError> {
    let meeting = database.meeting_of_task(TaskId(task_id))?;
    Ok(meeting.map(|(id, kind)| MeetingTaskDto {
        meeting_id: id.0,
        awaits_owner: matches!(kind, MeetingTaskKind::Round | MeetingTaskKind::Minutes),
    }))
}

#[tauri::command(async)]
pub fn list_meeting_messages(
    database: State<'_, Arc<SqliteDatabase>>,
    meeting_id: Uuid,
) -> Result<Vec<MeetingMessageDto>, CommandError> {
    let messages = database.meeting_messages_of(MeetingId(meeting_id))?;
    Ok(messages.iter().map(Into::into).collect())
}

#[tauri::command]
pub async fn open_meeting(
    database: State<'_, Arc<SqliteDatabase>>,
    runner: State<'_, Arc<OfficeRunner>>,
    project_id: Uuid,
    topic: String,
    participant_ids: Vec<Uuid>,
) -> Result<MeetingDto, CommandError> {
    let participants = participant_ids.into_iter().map(AgentId).collect();
    let meeting = Meetings {
        store: &**database,
        tasks: &*runner,
    }
    .open(ProjectId(project_id), &topic, participants)?;
    Ok((&meeting).into())
}

#[tauri::command]
pub async fn say_in_meeting(
    database: State<'_, Arc<SqliteDatabase>>,
    runner: State<'_, Arc<OfficeRunner>>,
    meeting_id: Uuid,
    text: String,
) -> Result<(), CommandError> {
    let meetings = Meetings {
        store: &**database,
        tasks: &*runner,
    };
    Ok(meetings.owner_says(MeetingId(meeting_id), &text)?)
}

#[tauri::command]
pub async fn request_meeting_minutes(
    database: State<'_, Arc<SqliteDatabase>>,
    runner: State<'_, Arc<OfficeRunner>>,
    meeting_id: Uuid,
) -> Result<(), CommandError> {
    let meetings = Meetings {
        store: &**database,
        tasks: &*runner,
    };
    Ok(meetings.request_minutes(MeetingId(meeting_id))?)
}

#[tauri::command]
pub async fn approve_meeting_minutes(
    database: State<'_, Arc<SqliteDatabase>>,
    runner: State<'_, Arc<OfficeRunner>>,
    meeting_id: Uuid,
) -> Result<(), CommandError> {
    let meetings = Meetings {
        store: &**database,
        tasks: &*runner,
    };
    Ok(meetings.approve_minutes(MeetingId(meeting_id))?)
}

#[tauri::command]
pub async fn close_meeting(
    database: State<'_, Arc<SqliteDatabase>>,
    runner: State<'_, Arc<OfficeRunner>>,
    meeting_id: Uuid,
) -> Result<(), CommandError> {
    let meetings = Meetings {
        store: &**database,
        tasks: &*runner,
    };
    Ok(meetings.close_meeting(MeetingId(meeting_id))?)
}

/// Every "waits for" edge of the project's board.
#[tauri::command(async)]
pub fn list_work_item_dependencies(
    database: State<'_, Arc<SqliteDatabase>>,
    project_id: Uuid,
) -> Result<Vec<DependencyDto>, CommandError> {
    let edges = database.dependencies_of_project(ProjectId(project_id))?;
    Ok(edges.into_iter().map(Into::into).collect())
}

#[tauri::command(async)]
pub fn add_work_item_dependency(
    database: State<'_, Arc<SqliteDatabase>>,
    project_id: Uuid,
    item_id: Uuid,
    depends_on_id: Uuid,
) -> Result<(), CommandError> {
    let edge = Dependency {
        item: WorkItemId(item_id),
        depends_on: WorkItemId(depends_on_id),
    };
    Ok(add_dependency(&**database, ProjectId(project_id), edge)?)
}

#[tauri::command(async)]
pub fn remove_work_item_dependency(
    database: State<'_, Arc<SqliteDatabase>>,
    item_id: Uuid,
    depends_on_id: Uuid,
) -> Result<(), CommandError> {
    let edge = Dependency {
        item: WorkItemId(item_id),
        depends_on: WorkItemId(depends_on_id),
    };
    Ok(database.delete_dependency(edge)?)
}

#[tauri::command(async)]
pub fn set_work_item_autonomy(
    database: State<'_, Arc<SqliteDatabase>>,
    item_id: Uuid,
    mode: String,
) -> Result<(), CommandError> {
    let mode =
        AutonomyMode::from_key(&mode).ok_or_else(|| CommandError::invalid_autonomy_mode(&mode))?;
    Ok(database.set_autonomy(WorkItemId(item_id), mode)?)
}

#[tauri::command(async)]
pub fn read_work_item_workflow(
    database: State<'_, Arc<SqliteDatabase>>,
    item_id: Uuid,
) -> Result<WorkflowDto, CommandError> {
    let item = WorkItemId(item_id);
    Ok(WorkflowDto::new(
        database.autonomy_of(item)?,
        database.runs_of_item(item)?,
    ))
}

#[tauri::command(async)]
pub fn read_workflow_enabled(
    database: State<'_, Arc<SqliteDatabase>>,
    project_id: Uuid,
) -> Result<bool, CommandError> {
    Ok(database.workflow_enabled(ProjectId(project_id))?)
}

#[tauri::command(async)]
pub fn save_workflow_enabled(
    database: State<'_, Arc<SqliteDatabase>>,
    project_id: Uuid,
    enabled: bool,
) -> Result<(), CommandError> {
    Ok(database.set_workflow_enabled(ProjectId(project_id), enabled)?)
}

#[tauri::command(async)]
pub fn read_auto_merge(
    database: State<'_, Arc<SqliteDatabase>>,
    project_id: Uuid,
) -> Result<bool, CommandError> {
    Ok(database.auto_merge_enabled(ProjectId(project_id))?)
}

#[tauri::command(async)]
pub fn save_auto_merge(
    database: State<'_, Arc<SqliteDatabase>>,
    project_id: Uuid,
    enabled: bool,
) -> Result<(), CommandError> {
    Ok(database.set_auto_merge_enabled(ProjectId(project_id), enabled)?)
}

/// Brings a failed run back: in the same worktree, or in a new one.
#[tauri::command(async)]
pub fn reopen_run(
    database: State<'_, Arc<SqliteDatabase>>,
    project_id: Uuid,
    run_id: Uuid,
    fresh_worktree: bool,
) -> Result<(), CommandError> {
    let project = ProjectRepository::find(&**database, ProjectId(project_id))?
        .ok_or_else(CommandError::project_not_found)?;
    let how = if fresh_worktree {
        Reopen::FreshWorktree
    } else {
        Reopen::SameWorktree
    };
    let workspaces = WorkspaceManager::default();
    let engine = WorkflowEngine {
        repository: &**database,
        workspaces: &workspaces,
    };
    engine.reopen(project.path(), run_id, how, unix_now())?;
    Ok(())
}

/// The person approves a run that waited for review: it joins the merge queue.
#[tauri::command(async)]
pub fn approve_run_merge(
    database: State<'_, Arc<SqliteDatabase>>,
    run_id: Uuid,
) -> Result<(), CommandError> {
    let workspaces = WorkspaceManager::default();
    let engine = WorkflowEngine {
        repository: &**database,
        workspaces: &workspaces,
    };
    Ok(engine.approve_merge(run_id, unix_now())?)
}

/// Merges the next run of the queue. Says why when it did not merge anything.
#[tauri::command]
pub async fn advance_project_merge_queue(
    database: State<'_, Arc<SqliteDatabase>>,
    project_id: Uuid,
) -> Result<String, CommandError> {
    let project = ProjectRepository::find(&**database, ProjectId(project_id))?
        .ok_or_else(CommandError::project_not_found)?;
    let workspaces = WorkspaceManager::default();
    let settings = MergeSettings {
        project_id: project.id(),
        project_root: project.path(),
        gates: database.project_gates(project.id())?,
        env: shared_env(project.path()),
    };
    let outcome = advance_merge_queue(&**database, &workspaces, settings).await?;
    Ok(match outcome {
        MergeOutcome::Idle => "idle",
        MergeOutcome::Merged => "merged",
        MergeOutcome::Conflict { .. } => "conflict",
        MergeOutcome::GateFailed { .. } => "gateFailed",
        MergeOutcome::Blocked { .. } => "blocked",
    }
    .to_owned())
}

fn unix_now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs() as i64)
}

/// The graph of cards that the CEO proposed, waiting for the user.
#[tauri::command(async)]
pub fn read_dag_proposal(
    database: State<'_, Arc<SqliteDatabase>>,
    project_id: Uuid,
) -> Result<Option<DagProposal>, CommandError> {
    Ok(database.dag_proposal_of(ProjectId(project_id))?)
}

/// Creates the cards of the graph as the user left it (edited or not).
#[tauri::command(async)]
pub fn approve_dag_proposal(
    database: State<'_, Arc<SqliteDatabase>>,
    app: AppHandle,
    project_id: Uuid,
    proposal: DagProposal,
) -> Result<(), CommandError> {
    let items = approve_dag(&**database, ProjectId(project_id), None, &proposal)?;
    let events = TauriEvents(app);
    for item in &items {
        events.work_item_changed(item);
    }
    events.dag_proposal_changed(ProjectId(project_id));
    Ok(())
}

#[tauri::command(async)]
pub fn discard_dag_proposal(
    database: State<'_, Arc<SqliteDatabase>>,
    app: AppHandle,
    project_id: Uuid,
) -> Result<(), CommandError> {
    database.save_dag_proposal(ProjectId(project_id), None)?;
    TauriEvents(app).dag_proposal_changed(ProjectId(project_id));
    Ok(())
}

/// The built-in playbooks, typed as `/id`.
#[tauri::command]
pub fn list_playbooks() -> Vec<PlaybookDto> {
    PLAYBOOKS.iter().map(Into::into).collect()
}

/// Creates the cards of a playbook for `subject`, with the waits between them.
#[tauri::command(async)]
pub fn run_playbook(
    database: State<'_, Arc<SqliteDatabase>>,
    app: AppHandle,
    project_id: Uuid,
    playbook_id: String,
    subject: String,
) -> Result<(), CommandError> {
    let playbook = playbooks::find(&playbook_id)
        .ok_or_else(|| CommandError::unknown_playbook(&playbook_id))?;
    if subject.trim().is_empty() {
        return Err(CommandError::blank_playbook_subject());
    }
    let proposal = playbook.instantiate(&subject);
    let items = materialize_dag(
        &**database,
        ProjectId(project_id),
        None,
        &proposal,
        Some(playbook.id),
    )?;
    let events = TauriEvents(app);
    for item in &items {
        events.work_item_changed(item);
    }
    Ok(())
}
