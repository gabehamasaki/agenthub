use std::path::{Path, PathBuf};

use rusqlite::{OptionalExtension, Row, params};

use super::{SqliteDatabase, parse_uuid};
use crate::domain::{
    project::{Project, ProjectId},
    repositories::{ProjectRepository, RepositoryError},
    team::TeamId,
};

impl ProjectRepository for SqliteDatabase {
    fn save(&self, project: &Project) -> Result<(), RepositoryError> {
        self.connection().execute(
            "INSERT INTO projects (id, team_id, name, path) VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT (id) DO UPDATE SET
                 team_id = excluded.team_id, name = excluded.name, path = excluded.path",
            params![
                project.id().0.to_string(),
                project.team_id().0.to_string(),
                project.name(),
                path_text(project.path())?
            ],
        )?;
        Ok(())
    }

    fn find(&self, id: ProjectId) -> Result<Option<Project>, RepositoryError> {
        Ok(self
            .connection()
            .query_row(
                "SELECT id, team_id, name, path FROM projects WHERE id = ?1",
                [id.0.to_string()],
                read_project,
            )
            .optional()?)
    }

    fn find_by_path(&self, path: &Path) -> Result<Option<Project>, RepositoryError> {
        Ok(self
            .connection()
            .query_row(
                "SELECT id, team_id, name, path FROM projects WHERE path = ?1",
                [path_text(path)?],
                read_project,
            )
            .optional()?)
    }

    fn list(&self) -> Result<Vec<Project>, RepositoryError> {
        let connection = self.connection();
        let mut statement = connection
            .prepare("SELECT id, team_id, name, path FROM projects ORDER BY created_at, rowid")?;
        let projects = statement
            .query_map([], read_project)?
            .collect::<Result<_, _>>()?;
        Ok(projects)
    }
}

fn path_text(path: &Path) -> Result<&str, RepositoryError> {
    path.to_str()
        .ok_or_else(|| RepositoryError(format!("path is not valid UTF-8: {path:?}").into()))
}

fn read_project(row: &Row) -> rusqlite::Result<Project> {
    let id: String = row.get(0)?;
    let team_id: String = row.get(1)?;
    let path: String = row.get(3)?;
    Ok(Project::restore(
        ProjectId(parse_uuid(0, &id)?),
        TeamId(parse_uuid(1, &team_id)?),
        row.get(2)?,
        PathBuf::from(path),
    ))
}
