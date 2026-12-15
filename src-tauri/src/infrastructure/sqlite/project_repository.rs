use std::path::{Path, PathBuf};

use rusqlite::{OptionalExtension, Row, params};

use super::{SqliteDatabase, invalid_column, parse_uuid};
use crate::domain::{
    project::{Permissions, Project, ProjectBrief, ProjectId},
    repositories::{ProjectRepository, RepositoryError},
    team::TeamId,
};

/// The tags come as a JSON list, in order.
const SELECT_PROJECTS: &str = "
    SELECT project.id, project.team_id, project.name, project.path, project.kind, project.scope,
           project.permissions, project.cycle_cost_cap_micros,
           project.resumes_after_limit,
           (SELECT json_group_array(tag) FROM
               (SELECT tag FROM project_tags WHERE project_id = project.id ORDER BY position)),
           project.ceo_updates, project.idle_renewal_percent
    FROM projects AS project";

impl ProjectRepository for SqliteDatabase {
    fn save(&self, project: &Project) -> Result<(), RepositoryError> {
        let id = project.id().0.to_string();
        let brief = project.brief();
        let mut connection = self.connection();
        let transaction = connection.transaction()?;
        transaction.execute(
            "INSERT INTO projects (id, team_id, name, path, kind, scope, permissions,
                                  cycle_cost_cap_micros, resumes_after_limit, ceo_updates, idle_renewal_percent)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
             ON CONFLICT (id) DO UPDATE SET
                 team_id = excluded.team_id, name = excluded.name, path = excluded.path,
                 kind = excluded.kind, scope = excluded.scope,
                 permissions = excluded.permissions,
                 cycle_cost_cap_micros = excluded.cycle_cost_cap_micros,
                 resumes_after_limit = excluded.resumes_after_limit,
                 ceo_updates = excluded.ceo_updates,
                 idle_renewal_percent = excluded.idle_renewal_percent",
            params![
                id,
                project.team_id().0.to_string(),
                project.name(),
                path_text(project.path())?,
                brief.map(ProjectBrief::kind),
                brief.map_or("", ProjectBrief::scope),
                permissions_key(project.permissions()),
                project.cycle_cost_cap().map(u64::cast_signed),
                project.resumes_after_limit(),
                project.ceo_updates(),
                project.idle_renewal_percent(),
            ],
        )?;
        transaction.execute("DELETE FROM project_tags WHERE project_id = ?1", [&id])?;
        let tags = brief.map_or(&[][..], ProjectBrief::tags);
        for (position, tag) in (0_i64..).zip(tags) {
            transaction.execute(
                "INSERT INTO project_tags (project_id, position, tag) VALUES (?1, ?2, ?3)",
                params![id, position, tag],
            )?;
        }
        Ok(transaction.commit()?)
    }

    fn find(&self, id: ProjectId) -> Result<Option<Project>, RepositoryError> {
        Ok(self
            .connection()
            .query_row(
                &format!("{SELECT_PROJECTS} WHERE project.id = ?1"),
                [id.0.to_string()],
                read_project,
            )
            .optional()?)
    }

    fn find_by_path(&self, path: &Path) -> Result<Option<Project>, RepositoryError> {
        Ok(self
            .connection()
            .query_row(
                &format!("{SELECT_PROJECTS} WHERE project.path = ?1"),
                [path_text(path)?],
                read_project,
            )
            .optional()?)
    }

    fn list(&self) -> Result<Vec<Project>, RepositoryError> {
        let connection = self.connection();
        let mut statement = connection.prepare(&format!(
            "{SELECT_PROJECTS} ORDER BY project.created_at, project.rowid"
        ))?;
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
    let kind: Option<String> = row.get(4)?;
    let scope: String = row.get(5)?;
    let tags: String = row.get(9)?;
    let tags: Vec<String> =
        serde_json::from_str(&tags).map_err(|error| invalid_column(9, error))?;
    let brief = kind
        .map(|kind| ProjectBrief::new(&kind, &scope, &tags))
        .transpose()
        .map_err(|error| invalid_column(4, error))?;
    let permissions: String = row.get(6)?;
    let permissions = read_permissions(&permissions)
        .ok_or_else(|| invalid_column(6, format!("unknown permissions: {permissions}")))?;
    Ok(Project::restore(
        ProjectId(parse_uuid(0, &id)?),
        TeamId(parse_uuid(1, &team_id)?),
        row.get(2)?,
        PathBuf::from(path),
        brief,
        permissions,
    )
    .with_cycle_cost_cap(row.get::<_, Option<i64>>(7)?.map(i64::cast_unsigned))
    .with_resumes_after_limit(row.get(8)?)
    .with_ceo_updates(row.get(10)?)
    .with_idle_renewal_percent(row.get(11)?))
}

fn permissions_key(permissions: Permissions) -> &'static str {
    match permissions {
        Permissions::Ask => "ask",
        Permissions::InsideProject => "inside_project",
        Permissions::Everything => "everything",
    }
}

fn read_permissions(key: &str) -> Option<Permissions> {
    [
        Permissions::Ask,
        Permissions::InsideProject,
        Permissions::Everything,
    ]
    .into_iter()
    .find(|permissions| permissions_key(*permissions) == key)
}
