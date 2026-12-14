use std::{
    fs,
    io::{self, ErrorKind},
    path::Path,
};

use super::project_files::list_project_files;
use crate::domain::{
    project::{Project, ProjectId},
    repositories::{ProjectRepository, RepositoryError},
};

/// Rendering a bigger text would freeze the screen.
const MAX_BYTES: u64 = 1024 * 1024;
/// Enough for a list under the composer.
const MAX_MATCHES: usize = 30;

#[derive(Debug, thiserror::Error)]
pub enum DocumentError {
    #[error("project not found")]
    ProjectNotFound,
    #[error("could not list the project files: {0}")]
    UnreadableDirectory(io::Error),
    #[error("document not found")]
    NotFound,
    #[error("the document is not a Markdown file of this project")]
    NotAllowed,
    #[error("the document has more than {MAX_BYTES} bytes")]
    TooLarge,
    #[error("could not read the document: {0}")]
    Unreadable(io::Error),
    #[error(transparent)]
    Repository(#[from] RepositoryError),
}

/// Paths of the Markdown files, relative to the project's folder.
pub fn list_documents(
    projects: &impl ProjectRepository,
    project_id: ProjectId,
) -> Result<Vec<String>, DocumentError> {
    let project = find_project(projects, project_id)?;
    list_project_files(project.path(), is_markdown).map_err(DocumentError::UnreadableDirectory)
}

/// Files of any kind whose path contains `query`, ignoring case, the shortest paths first.
pub fn find_files(
    projects: &impl ProjectRepository,
    project_id: ProjectId,
    query: &str,
) -> Result<Vec<String>, DocumentError> {
    let project = find_project(projects, project_id)?;
    let query = query.to_lowercase();
    let matches = |path: &Path| path.to_string_lossy().to_lowercase().contains(&query);
    let mut files =
        list_project_files(project.path(), matches).map_err(DocumentError::UnreadableDirectory)?;
    files.sort_by(|a, b| a.len().cmp(&b.len()).then_with(|| a.cmp(b)));
    files.truncate(MAX_MATCHES);
    Ok(files)
}

/// `path` may come from a link an agent wrote, so it is not trusted to stay in the project.
pub fn read_document(
    projects: &impl ProjectRepository,
    project_id: ProjectId,
    path: &Path,
) -> Result<String, DocumentError> {
    let project = find_project(projects, project_id)?;
    let root = project.path().canonicalize().map_err(not_readable)?;
    let file = root.join(path).canonicalize().map_err(not_readable)?;
    if !file.starts_with(&root) || !is_markdown(&file) {
        return Err(DocumentError::NotAllowed);
    }
    let metadata = fs::metadata(&file).map_err(not_readable)?;
    if !metadata.is_file() {
        return Err(DocumentError::NotAllowed);
    }
    if metadata.len() > MAX_BYTES {
        return Err(DocumentError::TooLarge);
    }
    fs::read_to_string(&file).map_err(not_readable)
}

fn find_project(
    projects: &impl ProjectRepository,
    project_id: ProjectId,
) -> Result<Project, DocumentError> {
    projects
        .find(project_id)?
        .ok_or(DocumentError::ProjectNotFound)
}

fn is_markdown(path: &Path) -> bool {
    path.extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("md"))
}

fn not_readable(error: io::Error) -> DocumentError {
    match error.kind() {
        ErrorKind::NotFound => DocumentError::NotFound,
        _ => DocumentError::Unreadable(error),
    }
}
