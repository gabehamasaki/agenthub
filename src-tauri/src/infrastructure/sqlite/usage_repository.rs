use rusqlite::params;

use super::{SqliteDatabase, seat_params};
use crate::domain::{
    repositories::{RepositoryError, UsageRepository},
    seat::Seat,
    usage::TokenSpend,
};

impl UsageRepository for SqliteDatabase {
    fn record_spend(&self, seat: Seat, spends: &[TokenSpend]) -> Result<(), RepositoryError> {
        let mut connection = self.connection();
        let transaction = connection.transaction()?;
        let [project_id, agent_id] = seat_params(seat);
        {
            let mut insert = transaction.prepare(
                "INSERT INTO token_usage (project_id, agent_id, model, input_tokens, output_tokens,
                                          cache_read_tokens, cache_write_tokens)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            )?;
            for spend in spends {
                insert.execute(params![
                    project_id,
                    agent_id,
                    spend.model,
                    spend.input_tokens.cast_signed(),
                    spend.output_tokens.cast_signed(),
                    spend.cache_read_tokens.cast_signed(),
                    spend.cache_write_tokens.cast_signed(),
                ])?;
            }
        }
        transaction.commit()?;
        Ok(())
    }
}
