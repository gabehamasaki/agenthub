use rusqlite::{OptionalExtension, Row};

use super::{SqliteDatabase, parse_uuid};
use crate::domain::{
    repositories::{RepositoryError, TeamRepository},
    team::{Team, TeamId},
};

impl TeamRepository for SqliteDatabase {
    fn save_team(&self, team: &Team) -> Result<(), RepositoryError> {
        self.connection().execute(
            "INSERT INTO teams (id, name) VALUES (?1, ?2)
             ON CONFLICT (id) DO UPDATE SET name = excluded.name",
            [&team.id().0.to_string(), team.name()],
        )?;
        Ok(())
    }

    fn find_team(&self, id: TeamId) -> Result<Option<Team>, RepositoryError> {
        Ok(self
            .connection()
            .query_row(
                "SELECT id, name FROM teams WHERE id = ?1",
                [id.0.to_string()],
                read_team,
            )
            .optional()?)
    }

    fn list_teams(&self) -> Result<Vec<Team>, RepositoryError> {
        let connection = self.connection();
        let mut statement =
            connection.prepare("SELECT id, name FROM teams ORDER BY created_at, rowid")?;
        let teams = statement
            .query_map([], read_team)?
            .collect::<Result<_, _>>()?;
        Ok(teams)
    }
}

fn read_team(row: &Row) -> rusqlite::Result<Team> {
    let id: String = row.get(0)?;
    Ok(Team::restore(TeamId(parse_uuid(0, &id)?), row.get(1)?))
}
