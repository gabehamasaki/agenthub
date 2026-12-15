use rusqlite::{OptionalExtension, Row, params};

use super::{SqliteDatabase, parse_uuid};
use crate::domain::{
    project::ProjectId,
    project_skill::{ProjectSkill, ProjectSkillId},
    repositories::{ProjectSkillRepository, RepositoryError},
};

const SELECT_SKILLS: &str = "SELECT id, project_id, name, description, steps FROM project_skills";

impl ProjectSkillRepository for SqliteDatabase {
    fn save_project_skill(&self, skill: &ProjectSkill) -> Result<(), RepositoryError> {
        self.connection().execute(
            "INSERT INTO project_skills (id, project_id, name, description, steps)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT (project_id, name) DO UPDATE SET
                 description = excluded.description,
                 steps = excluded.steps,
                 updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')",
            params![
                skill.id().0.to_string(),
                skill.project_id().0.to_string(),
                skill.name(),
                skill.description(),
                skill.steps(),
            ],
        )?;
        Ok(())
    }

    fn find_project_skill(
        &self,
        project_id: ProjectId,
        name: &str,
    ) -> Result<Option<ProjectSkill>, RepositoryError> {
        Ok(self
            .connection()
            .query_row(
                &format!("{SELECT_SKILLS} WHERE project_id = ?1 AND name = ?2"),
                params![project_id.0.to_string(), name],
                read_skill,
            )
            .optional()?)
    }

    fn project_skills_of(
        &self,
        project_id: ProjectId,
    ) -> Result<Vec<ProjectSkill>, RepositoryError> {
        let connection = self.connection();
        let mut statement = connection.prepare(&format!(
            "{SELECT_SKILLS} WHERE project_id = ?1 ORDER BY name"
        ))?;
        let skills = statement
            .query_map([project_id.0.to_string()], read_skill)?
            .collect::<Result<_, _>>()?;
        Ok(skills)
    }

    fn delete_project_skill(
        &self,
        project_id: ProjectId,
        name: &str,
    ) -> Result<bool, RepositoryError> {
        let deleted = self.connection().execute(
            "DELETE FROM project_skills WHERE project_id = ?1 AND name = ?2",
            params![project_id.0.to_string(), name],
        )?;
        Ok(deleted > 0)
    }
}

fn read_skill(row: &Row) -> rusqlite::Result<ProjectSkill> {
    let id: String = row.get(0)?;
    let project_id: String = row.get(1)?;
    Ok(ProjectSkill::restore(
        ProjectSkillId(parse_uuid(0, &id)?),
        ProjectId(parse_uuid(1, &project_id)?),
        row.get(2)?,
        row.get(3)?,
        row.get(4)?,
    ))
}
