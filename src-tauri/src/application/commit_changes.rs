use std::path::Path;

use uuid::Uuid;

use crate::{
    domain::{project::ProjectId, repositories::RepositoryError},
    infrastructure::{
        git::GitError,
        git_changes::read_changed_files,
        git_sync::{commit_all, commit_files},
    },
    orchestration::{
        workflow_engine::WorkRunRepository,
        workspace_manager::{WorkspaceError, protected_changes},
    },
};

/// What a commit may take. There is no "everything in the project's folder": that is where the
/// person's own work lies, mixed with whatever the agents left.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CommitScope {
    /// Everything that changed in the worktree of this run.
    Run(Uuid),
    /// Only these files, relative to the project's folder.
    Files(Vec<String>),
}

#[derive(Debug, thiserror::Error)]
pub enum CommitError {
    #[error("choose which files to commit")]
    NoFilesChosen,
    #[error("not a path inside the project: {0}")]
    InvalidPath(String),
    #[error("the run does not exist")]
    RunNotFound,
    #[error("the run has no worktree")]
    RunWithoutWorkspace,
    #[error("protected files: {}", .0.join(", "))]
    ProtectedFiles(Vec<String>),
    #[error(transparent)]
    Git(#[from] GitError),
    #[error(transparent)]
    Workspace(WorkspaceError),
    #[error(transparent)]
    Storage(#[from] RepositoryError),
}

impl From<WorkspaceError> for CommitError {
    fn from(error: WorkspaceError) -> Self {
        match error {
            WorkspaceError::Git(error) => Self::Git(error),
            error => Self::Workspace(error),
        }
    }
}

pub fn commit_changes(
    runs: &impl WorkRunRepository,
    project_id: ProjectId,
    project_path: &Path,
    scope: CommitScope,
    message: &str,
) -> Result<(), CommitError> {
    let patterns = runs.protected_paths(project_id)?;
    match scope {
        CommitScope::Files(files) => {
            if files.is_empty() {
                return Err(CommitError::NoFilesChosen);
            }
            if let Some(path) = files.iter().find(|path| !is_inside_project(path)) {
                return Err(CommitError::InvalidPath(path.clone()));
            }
            refuse_protected(project_path, &patterns, &files)?;
            Ok(commit_files(project_path, &files, message)?)
        }
        CommitScope::Run(run_id) => {
            let run = runs.find_run(run_id)?.ok_or(CommitError::RunNotFound)?;
            if run.project_id != project_id {
                return Err(CommitError::RunNotFound);
            }
            let worktree = run.worktree_path.ok_or(CommitError::RunWithoutWorkspace)?;
            let changed: Vec<String> = read_changed_files(&worktree)?
                .unwrap_or_default()
                .into_iter()
                .map(|file| file.path)
                .collect();
            refuse_protected(&worktree, &patterns, &changed)?;
            Ok(commit_all(&worktree, message)?)
        }
    }
}

fn refuse_protected(
    folder: &Path,
    patterns: &[String],
    files: &[String],
) -> Result<(), CommitError> {
    let protected = protected_changes(folder, patterns, files)?;
    if protected.is_empty() {
        return Ok(());
    }
    Err(CommitError::ProtectedFiles(protected))
}

/// Relative, without `..` and not read by git as an option.
fn is_inside_project(path: &str) -> bool {
    let path = path.replace('\\', "/");
    !path.is_empty()
        && !path.starts_with(['/', '-'])
        && !path.contains('\0')
        && !path.contains(':')
        && !path.split('/').any(|part| part == "..")
}
