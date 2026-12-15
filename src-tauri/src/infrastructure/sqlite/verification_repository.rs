use rusqlite::params;
use uuid::Uuid;

use super::{SqliteDatabase, parse_uuid};
use crate::{
    domain::{project::ProjectId, repositories::RepositoryError},
    orchestration::verification_runner::{Gate, GateExecution, GateRepository},
};

impl GateRepository for SqliteDatabase {
    fn project_gates(&self, project_id: ProjectId) -> Result<Vec<Gate>, RepositoryError> {
        let connection = self.connection();
        let mut statement = connection.prepare(
            "SELECT name, command, timeout_secs, required FROM project_gates
             WHERE project_id = ?1 ORDER BY sort_order",
        )?;
        let gates = statement
            .query_map([project_id.0.to_string()], |row| {
                Ok(Gate {
                    name: row.get(0)?,
                    command: row.get(1)?,
                    timeout_secs: row.get(2)?,
                    required: row.get(3)?,
                })
            })?
            .collect::<Result<_, _>>()?;
        Ok(gates)
    }

    fn save_project_gates(
        &self,
        project_id: ProjectId,
        gates: &[Gate],
    ) -> Result<(), RepositoryError> {
        let id = project_id.0.to_string();
        let mut connection = self.connection();
        let transaction = connection.transaction()?;
        transaction.execute("DELETE FROM project_gates WHERE project_id = ?1", [&id])?;
        for (position, gate) in (0_i64..).zip(gates) {
            transaction.execute(
                "INSERT INTO project_gates
                     (id, project_id, name, command, timeout_secs, required, sort_order)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![
                    Uuid::new_v4().to_string(),
                    id,
                    gate.name,
                    gate.command,
                    gate.timeout_secs,
                    gate.required,
                    position
                ],
            )?;
        }
        Ok(transaction.commit()?)
    }

    fn record_execution(&self, execution: &GateExecution) -> Result<(), RepositoryError> {
        self.connection().execute(
            "INSERT INTO gate_executions
                 (id, run_id, gate_name, attempt, exit_code, duration_ms, raw_bytes,
                  compacted_bytes, summary, full_log_path)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![
                Uuid::new_v4().to_string(),
                execution.run_id.to_string(),
                execution.gate_name,
                execution.attempt,
                execution.exit_code,
                execution.duration_ms,
                execution.raw_bytes,
                execution.compacted_bytes,
                execution.summary,
                execution.full_log_path,
            ],
        )?;
        Ok(())
    }

    fn list_executions(&self, run_id: Uuid) -> Result<Vec<GateExecution>, RepositoryError> {
        let connection = self.connection();
        let mut statement = connection.prepare(
            "SELECT run_id, gate_name, attempt, exit_code, duration_ms, raw_bytes,
                    compacted_bytes, summary, full_log_path
             FROM gate_executions WHERE run_id = ?1 ORDER BY executed_at, rowid",
        )?;
        let executions = statement
            .query_map([run_id.to_string()], |row| {
                let run_id: String = row.get(0)?;
                Ok(GateExecution {
                    run_id: parse_uuid(0, &run_id)?,
                    gate_name: row.get(1)?,
                    attempt: row.get(2)?,
                    exit_code: row.get(3)?,
                    duration_ms: row.get(4)?,
                    raw_bytes: row.get(5)?,
                    compacted_bytes: row.get(6)?,
                    summary: row.get(7)?,
                    full_log_path: row.get(8)?,
                })
            })?
            .collect::<Result<_, _>>()?;
        Ok(executions)
    }
}
