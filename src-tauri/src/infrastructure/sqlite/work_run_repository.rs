use std::path::{Path, PathBuf};

use rusqlite::{OptionalExtension, Row, params};
use uuid::Uuid;

use super::{SqliteDatabase, invalid_column, parse_uuid};
use crate::{
    domain::{
        agent::AgentId, project::ProjectId, repositories::RepositoryError, work_item::WorkItemId,
    },
    orchestration::workflow_engine::{
        PendingCleanup, RunCheckpoint, RunStatus, WorkRun, WorkRunRepository,
    },
};

const SELECT_RUNS: &str = "
    SELECT id, project_id, work_item_id, agent_id, variant_label, branch_name, base_commit,
           worktree_path, status, fix_attempts
    FROM work_runs";

impl WorkRunRepository for SqliteDatabase {
    fn save_run(&self, run: &WorkRun) -> Result<(), RepositoryError> {
        self.connection().execute(
            "INSERT INTO work_runs
                 (id, project_id, work_item_id, agent_id, variant_label, branch_name,
                  base_commit, worktree_path, status, fix_attempts)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)
             ON CONFLICT (id) DO UPDATE SET
                 branch_name = excluded.branch_name,
                 base_commit = excluded.base_commit,
                 worktree_path = excluded.worktree_path,
                 status = excluded.status,
                 fix_attempts = excluded.fix_attempts",
            params![
                run.id.to_string(),
                run.project_id.0.to_string(),
                run.work_item_id.0.to_string(),
                run.agent_id.0.to_string(),
                run.variant_label,
                run.branch_name,
                run.base_commit,
                run.worktree_path.as_deref().map(path_text),
                run.status.key(),
                run.fix_attempts,
            ],
        )?;
        Ok(())
    }

    fn find_run(&self, id: Uuid) -> Result<Option<WorkRun>, RepositoryError> {
        Ok(self
            .connection()
            .query_row(
                &format!("{SELECT_RUNS} WHERE id = ?1"),
                [id.to_string()],
                read_run,
            )
            .optional()?)
    }

    fn runs_of_item(&self, item: WorkItemId) -> Result<Vec<WorkRun>, RepositoryError> {
        let connection = self.connection();
        let mut statement = connection.prepare(&format!(
            "{SELECT_RUNS} WHERE work_item_id = ?1 ORDER BY started_at DESC, rowid DESC"
        ))?;
        let runs = statement
            .query_map([item.0.to_string()], read_run)?
            .collect::<Result<_, _>>()?;
        Ok(runs)
    }

    fn working_run_of_item(&self, item: WorkItemId) -> Result<Option<WorkRun>, RepositoryError> {
        Ok(self
            .connection()
            .query_row(
                &format!(
                    "{SELECT_RUNS} WHERE work_item_id = ?1 AND status = 'running'
                     ORDER BY started_at DESC LIMIT 1"
                ),
                [item.0.to_string()],
                read_run,
            )
            .optional()?)
    }

    fn set_run_status(&self, id: Uuid, status: RunStatus) -> Result<(), RepositoryError> {
        self.connection().execute(
            "UPDATE work_runs SET status = ?2 WHERE id = ?1",
            params![id.to_string(), status.key()],
        )?;
        Ok(())
    }

    fn set_fix_attempts(&self, id: Uuid, attempts: u32) -> Result<(), RepositoryError> {
        self.connection().execute(
            "UPDATE work_runs SET fix_attempts = ?2 WHERE id = ?1",
            params![id.to_string(), attempts],
        )?;
        Ok(())
    }

    fn add_checkpoint(
        &self,
        run_id: Uuid,
        git_tree_oid: &str,
        label: &str,
    ) -> Result<RunCheckpoint, RepositoryError> {
        let id = Uuid::new_v4();
        let step_index: u32 = self.connection().query_row(
            "INSERT INTO run_checkpoints (id, run_id, step_index, git_tree_oid, label)
             VALUES (?1, ?2,
                     (SELECT COALESCE(MAX(step_index) + 1, 0) FROM run_checkpoints
                      WHERE run_id = ?2),
                     ?3, ?4)
             RETURNING step_index",
            params![id.to_string(), run_id.to_string(), git_tree_oid, label],
            |row| row.get(0),
        )?;
        Ok(RunCheckpoint {
            id,
            run_id,
            step_index,
            git_tree_oid: git_tree_oid.to_owned(),
            label: label.to_owned(),
        })
    }

    fn list_checkpoints(&self, run_id: Uuid) -> Result<Vec<RunCheckpoint>, RepositoryError> {
        let connection = self.connection();
        let mut statement = connection.prepare(
            "SELECT id, run_id, step_index, git_tree_oid, label FROM run_checkpoints
             WHERE run_id = ?1 ORDER BY step_index",
        )?;
        let checkpoints = statement
            .query_map([run_id.to_string()], |row| {
                let id: String = row.get(0)?;
                let run_id: String = row.get(1)?;
                Ok(RunCheckpoint {
                    id: parse_uuid(0, &id)?,
                    run_id: parse_uuid(1, &run_id)?,
                    step_index: row.get(2)?,
                    git_tree_oid: row.get(3)?,
                    label: row.get(4)?,
                })
            })?
            .collect::<Result<_, _>>()?;
        Ok(checkpoints)
    }

    fn set_pending_note(&self, run_id: Uuid, note: Option<&str>) -> Result<(), RepositoryError> {
        self.connection().execute(
            "UPDATE work_runs SET pending_note = ?2 WHERE id = ?1",
            params![run_id.to_string(), note],
        )?;
        Ok(())
    }

    fn take_pending_note(&self, run_id: Uuid) -> Result<Option<String>, RepositoryError> {
        let mut connection = self.connection();
        let transaction = connection.transaction()?;
        let note: Option<Option<String>> = transaction
            .query_row(
                "SELECT pending_note FROM work_runs WHERE id = ?1",
                [run_id.to_string()],
                |row| row.get(0),
            )
            .optional()?;
        transaction.execute(
            "UPDATE work_runs SET pending_note = NULL WHERE id = ?1",
            [run_id.to_string()],
        )?;
        transaction.commit()?;
        Ok(note.flatten())
    }

    fn mark_cleanup_pending(&self, run_id: Uuid) -> Result<(), RepositoryError> {
        self.connection().execute(
            "UPDATE work_runs SET cleanup_pending = 1 WHERE id = ?1",
            [run_id.to_string()],
        )?;
        Ok(())
    }

    fn finish_cleanup(&self, run_id: Uuid) -> Result<(), RepositoryError> {
        self.connection().execute(
            "UPDATE work_runs SET cleanup_pending = 0, worktree_path = NULL WHERE id = ?1",
            [run_id.to_string()],
        )?;
        Ok(())
    }

    fn runs_pending_cleanup(&self) -> Result<Vec<PendingCleanup>, RepositoryError> {
        let connection = self.connection();
        let mut statement = connection.prepare(
            "SELECT run.id, project.path, run.worktree_path
             FROM work_runs AS run JOIN projects AS project ON project.id = run.project_id
             WHERE run.cleanup_pending = 1 AND run.worktree_path IS NOT NULL",
        )?;
        let pending = statement
            .query_map([], |row| {
                let id: String = row.get(0)?;
                let project_path: String = row.get(1)?;
                let worktree_path: String = row.get(2)?;
                Ok(PendingCleanup {
                    run_id: parse_uuid(0, &id)?,
                    project_path: PathBuf::from(project_path),
                    worktree_path: PathBuf::from(worktree_path),
                })
            })?
            .collect::<Result<_, _>>()?;
        Ok(pending)
    }

    fn touch_run(&self, id: Uuid, now: i64) -> Result<(), RepositoryError> {
        self.connection().execute(
            "UPDATE work_runs SET last_activity_at = ?2 WHERE id = ?1",
            params![id.to_string(), now],
        )?;
        Ok(())
    }

    fn active_run_count(&self, project_id: ProjectId) -> Result<usize, RepositoryError> {
        let count: i64 = self.connection().query_row(
            "SELECT count(*) FROM work_runs
             WHERE project_id = ?1 AND status IN ('provisioning_workspace', 'running', 'verifying')",
            [project_id.0.to_string()],
            |row| row.get(0),
        )?;
        Ok(count as usize)
    }

    fn stalled_runs(
        &self,
        project_id: ProjectId,
        quiet_since: i64,
    ) -> Result<Vec<WorkRun>, RepositoryError> {
        let connection = self.connection();
        let mut statement = connection.prepare(&format!(
            "{SELECT_RUNS}
             WHERE project_id = ?1 AND status = 'running' AND last_activity_at < ?2"
        ))?;
        let runs = statement
            .query_map(params![project_id.0.to_string(), quiet_since], read_run)?
            .collect::<Result<_, _>>()?;
        Ok(runs)
    }

    fn queue_for_merge(&self, id: Uuid, now: i64) -> Result<(), RepositoryError> {
        self.connection().execute(
            "UPDATE work_runs SET status = 'merge_queued', queued_for_merge_at = ?2 WHERE id = ?1",
            params![id.to_string(), now],
        )?;
        Ok(())
    }

    fn next_in_merge_queue(
        &self,
        project_id: ProjectId,
    ) -> Result<Option<WorkRun>, RepositoryError> {
        Ok(self
            .connection()
            .query_row(
                &format!(
                    "{SELECT_RUNS}
                     WHERE project_id = ?1 AND status = 'merge_queued'
                     ORDER BY queued_for_merge_at, id LIMIT 1"
                ),
                [project_id.0.to_string()],
                read_run,
            )
            .optional()?)
    }

    fn protected_paths(&self, project_id: ProjectId) -> Result<Vec<String>, RepositoryError> {
        let json: Option<String> = self
            .connection()
            .query_row(
                "SELECT protected_paths_json FROM projects WHERE id = ?1",
                [project_id.0.to_string()],
                |row| row.get(0),
            )
            .optional()?
            .flatten();
        let Some(json) = json else {
            return Ok(Vec::new());
        };
        serde_json::from_str(&json).map_err(|error| RepositoryError(error.into()))
    }

    fn set_protected_paths(
        &self,
        project_id: ProjectId,
        patterns: &[String],
    ) -> Result<(), RepositoryError> {
        let json =
            serde_json::to_string(patterns).map_err(|error| RepositoryError(error.into()))?;
        self.connection().execute(
            "UPDATE projects SET protected_paths_json = ?2 WHERE id = ?1",
            params![project_id.0.to_string(), json],
        )?;
        Ok(())
    }
}

fn path_text(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

fn read_run(row: &Row) -> rusqlite::Result<WorkRun> {
    let id: String = row.get(0)?;
    let project_id: String = row.get(1)?;
    let work_item_id: String = row.get(2)?;
    let agent_id: String = row.get(3)?;
    let worktree_path: Option<String> = row.get(7)?;
    let status: String = row.get(8)?;
    Ok(WorkRun {
        id: parse_uuid(0, &id)?,
        project_id: ProjectId(parse_uuid(1, &project_id)?),
        work_item_id: WorkItemId(parse_uuid(2, &work_item_id)?),
        agent_id: AgentId(parse_uuid(3, &agent_id)?),
        variant_label: row.get(4)?,
        branch_name: row.get(5)?,
        base_commit: row.get(6)?,
        worktree_path: worktree_path.map(PathBuf::from),
        status: RunStatus::from_key(&status)
            .ok_or_else(|| invalid_column(8, format!("unknown run status: {status}")))?,
        fix_attempts: row.get(9)?,
    })
}
