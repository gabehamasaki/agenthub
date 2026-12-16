use std::{
    collections::HashSet,
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    process::Command,
    thread,
    time::Duration,
};

use globset::{Glob, GlobSet, GlobSetBuilder};
use uuid::Uuid;

use super::workflow_engine::{RunCheckpoint, WorkRun, WorkRunRepository};
use crate::{
    domain::repositories::RepositoryError,
    infrastructure::{git::GitError, process::windowless},
};

/// Where the worktrees live inside the project: short, because Windows stops at 260 characters.
const WORKTREES_FOLDER: [&str; 2] = [".ah", "w"];
const CLEANUP_ATTEMPTS: u32 = 3;
const CLEANUP_FIRST_DELAY: Duration = Duration::from_millis(250);

#[derive(Debug, thiserror::Error)]
pub enum WorkspaceError {
    #[error(transparent)]
    Git(#[from] GitError),
    #[error("the project's folder is not a git repository")]
    NotARepository,
    #[error("the repository has no commit yet, so there is nothing to branch from")]
    NoCommits,
    #[error("the run has no workspace")]
    NoWorkspace,
    #[error("not a valid pattern: {0}")]
    InvalidPattern(String),
    #[error("could not use the filesystem: {0}")]
    Io(#[from] io::Error),
    #[error(transparent)]
    Storage(#[from] RepositoryError),
}

/// The isolated copy of the repository where one run works.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Workspace {
    pub path: PathBuf,
    pub branch: String,
    pub base_commit: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CleanupOutcome {
    Removed,
    /// Something still holds the folder; it is tried again at the next boot.
    Postponed,
}

pub struct WorkspaceManager {
    first_delay: Duration,
}

impl Default for WorkspaceManager {
    fn default() -> Self {
        Self {
            first_delay: CLEANUP_FIRST_DELAY,
        }
    }
}

impl WorkspaceManager {
    pub fn with_first_delay(first_delay: Duration) -> Self {
        Self { first_delay }
    }

    /// A worktree on a new branch of its own, cut from the commit that `HEAD` points to.
    pub fn provision(
        &self,
        project_root: &Path,
        run_id: Uuid,
    ) -> Result<Workspace, WorkspaceError> {
        if git(project_root, &["rev-parse", "--git-dir"]).is_err() {
            return Err(WorkspaceError::NotARepository);
        }
        let base_commit = git(project_root, &["rev-parse", "--verify", "HEAD"])
            .map_err(|_| WorkspaceError::NoCommits)?;
        let short_id = &run_id.simple().to_string()[..8];
        let path = WORKTREES_FOLDER
            .iter()
            .fold(project_root.to_path_buf(), |path, part| path.join(part))
            .join(short_id);
        let branch = format!("agenthub/run-{short_id}");

        // The agents never see `.ah`, and the project's own status stays clean of it.
        ignore_locally(project_root, ".ah/")?;
        git(project_root, &["config", "core.longpaths", "true"])?;
        fs::create_dir_all(path.parent().expect("the path has a parent"))?;
        git(
            project_root,
            &[
                "worktree",
                "add",
                "-b",
                &branch,
                &path.to_string_lossy(),
                &base_commit,
            ],
        )?;
        Ok(Workspace {
            path,
            branch,
            base_commit,
        })
    }

    /// Removes the worktree, trying again a few times because on Windows a program that was
    /// just closed may still hold a file. What stays is for the next boot.
    pub fn cleanup(
        &self,
        project_root: &Path,
        worktree: &Path,
    ) -> Result<CleanupOutcome, WorkspaceError> {
        let mut delay = self.first_delay;
        for attempt in 1..=CLEANUP_ATTEMPTS {
            let removed = git(
                project_root,
                &["worktree", "remove", "--force", &worktree.to_string_lossy()],
            );
            if removed.is_ok() || !worktree.exists() {
                // A folder that was already deleted by hand still shows in git's list.
                git(project_root, &["worktree", "prune"])?;
                return Ok(CleanupOutcome::Removed);
            }
            if attempt < CLEANUP_ATTEMPTS {
                thread::sleep(delay);
                delay *= 2;
            }
        }
        Ok(CleanupOutcome::Postponed)
    }

    /// Takes the cleanups that an earlier session had to leave; meant to run at boot.
    pub fn sweep_pending_cleanups(
        &self,
        runs: &impl WorkRunRepository,
    ) -> Result<usize, WorkspaceError> {
        let mut removed = 0;
        for pending in runs.runs_pending_cleanup()? {
            let outcome = self.cleanup(&pending.project_path, &pending.worktree_path)?;
            if outcome == CleanupOutcome::Removed {
                runs.finish_cleanup(pending.run_id)?;
                removed += 1;
            }
        }
        Ok(removed)
    }

    /// Cleans a run's worktree, leaving it marked for the next boot when it will not go.
    pub fn cleanup_run(
        &self,
        runs: &impl WorkRunRepository,
        project_root: &Path,
        run: &WorkRun,
    ) -> Result<CleanupOutcome, WorkspaceError> {
        let worktree = run
            .worktree_path
            .as_deref()
            .ok_or(WorkspaceError::NoWorkspace)?;
        let outcome = self.cleanup(project_root, worktree)?;
        match outcome {
            CleanupOutcome::Removed => runs.finish_cleanup(run.id)?,
            CleanupOutcome::Postponed => runs.mark_cleanup_pending(run.id)?,
        }
        Ok(outcome)
    }

    /// Saves the files of the worktree as they are now, untracked ones included and ignored ones
    /// left out, without touching the index or the working tree.
    pub fn checkpoint(
        &self,
        runs: &impl WorkRunRepository,
        run: &WorkRun,
        label: &str,
    ) -> Result<RunCheckpoint, WorkspaceError> {
        let worktree = run
            .worktree_path
            .as_deref()
            .ok_or(WorkspaceError::NoWorkspace)?;
        let oid = write_tree(worktree)?;
        Ok(runs.add_checkpoint(run.id, &oid, label)?)
    }

    /// Puts the files of the worktree back as the checkpoint saw them. The agent's conversation
    /// cannot be rewound, so its next turn is told what happened to the disk.
    pub fn restore(
        &self,
        runs: &impl WorkRunRepository,
        run: &WorkRun,
        checkpoint: &RunCheckpoint,
    ) -> Result<(), WorkspaceError> {
        let worktree = run
            .worktree_path
            .as_deref()
            .ok_or(WorkspaceError::NoWorkspace)?;
        let kept: HashSet<String> = git(
            worktree,
            &["ls-tree", "-r", "--name-only", &checkpoint.git_tree_oid],
        )?
        .lines()
        .map(str::to_owned)
        .collect();
        // `read-tree` removes what the index knows and the checkpoint does not; files that the
        // agent created since and never staged are removed here.
        let created_since = git(worktree, &["ls-files", "--others", "--exclude-standard"])?;
        for path in created_since.lines().filter(|path| !kept.contains(*path)) {
            fs::remove_file(worktree.join(path))?;
        }
        git(
            worktree,
            &["read-tree", "--reset", "-u", &checkpoint.git_tree_oid],
        )?;
        // The index follows the checkpoint, but the changes stay unstaged as the agent left them.
        git(worktree, &["reset", "--quiet", "--mixed", "HEAD"])?;
        runs.set_pending_note(run.id, Some(&checkpoint_restored_note(checkpoint)))?;
        Ok(())
    }
}

fn checkpoint_restored_note(checkpoint: &RunCheckpoint) -> String {
    format!(
        "<checkpoint_restored>The files were put back as they were at checkpoint {} (\"{}\"). \
         Anything you changed after it is gone from the disk; read the files again before editing.\
         </checkpoint_restored>",
        checkpoint.step_index, checkpoint.label
    )
}

/// The environment that every worktree of a project shares, to not build the same thing twice.
pub fn shared_env(project_root: &Path) -> Vec<(String, String)> {
    if !project_root.join("Cargo.toml").is_file() {
        return Vec::new();
    }
    vec![(
        "CARGO_TARGET_DIR".to_owned(),
        project_root.join("target").to_string_lossy().into_owned(),
    )]
}

/// What the worktrees under `.ah/w` take on the disk, in bytes.
pub fn worktrees_disk_usage(project_root: &Path) -> u64 {
    let folder = WORKTREES_FOLDER
        .iter()
        .fold(project_root.to_path_buf(), |path, part| path.join(part));
    folder_size(&folder)
}

fn folder_size(folder: &Path) -> u64 {
    let Ok(entries) = fs::read_dir(folder) else {
        return 0;
    };
    entries
        .flatten()
        .filter_map(|entry| Some((entry.path(), entry.file_type().ok()?)))
        .map(|(path, kind)| match kind {
            kind if kind.is_dir() => folder_size(&path),
            kind if kind.is_file() => path.metadata().map_or(0, |meta| meta.len()),
            _ => 0,
        })
        .sum()
}

/// Of the `candidates` (paths relative to the repository), the ones that a pattern protects and
/// that git tracks. An untracked file lives only in the worktree that made it, so it needs no guard.
pub fn protected_changes(
    folder: &Path,
    patterns: &[String],
    candidates: &[String],
) -> Result<Vec<String>, WorkspaceError> {
    if patterns.is_empty() || candidates.is_empty() {
        return Ok(Vec::new());
    }
    let protected = build_globset(patterns)?;
    let matching: Vec<&String> = candidates
        .iter()
        .filter(|path| protected.is_match(path.as_str()))
        .collect();
    if matching.is_empty() {
        return Ok(Vec::new());
    }
    let mut arguments = vec!["--literal-pathspecs", "ls-files", "-z", "--"];
    arguments.extend(matching.iter().map(|path| path.as_str()));
    let tracked: HashSet<String> = git_raw(folder, &arguments)?
        .split('\0')
        .filter(|path| !path.is_empty())
        .map(str::to_owned)
        .collect();
    Ok(matching
        .into_iter()
        .filter(|path| tracked.contains(path.as_str()))
        .cloned()
        .collect())
}

pub(crate) fn build_globset(patterns: &[String]) -> Result<GlobSet, WorkspaceError> {
    let mut builder = GlobSetBuilder::new();
    for pattern in patterns {
        let pattern = pattern.trim().replace('\\', "/");
        // `secrets/` protects everything under it.
        let pattern = match pattern.strip_suffix('/') {
            Some(folder) => format!("{folder}/**"),
            None => pattern,
        };
        let glob = Glob::new(&pattern)
            .map_err(|error| WorkspaceError::InvalidPattern(format!("{pattern}: {error}")))?;
        builder.add(glob);
    }
    builder
        .build()
        .map_err(|error| WorkspaceError::InvalidPattern(error.to_string()))
}

/// `git write-tree` on a copy of the index, which is thrown away.
fn write_tree(worktree: &Path) -> Result<String, WorkspaceError> {
    let index = git(worktree, &["rev-parse", "--git-path", "index"])?;
    let index = worktree.join(index);
    let copy = index.with_file_name("index.agenthub-checkpoint");
    match fs::copy(&index, &copy) {
        Ok(_) => {}
        // A repository with nothing staged may have no index file yet.
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            fs::File::create(&copy)?.flush()?;
        }
        Err(error) => return Err(error.into()),
    }
    let result = (|| {
        run_with_index(worktree, &copy, &["add", "--all"])?;
        run_with_index(worktree, &copy, &["write-tree"]).map(|oid| oid.trim().to_owned())
    })();
    let _ = fs::remove_file(&copy);
    Ok(result?)
}

fn run_with_index(folder: &Path, index: &Path, arguments: &[&str]) -> Result<String, GitError> {
    let mut command = windowless("git");
    command.arg("-C").arg(folder).args(arguments);
    command.env("GIT_INDEX_FILE", index);
    output_text(&mut command)
}

/// Keeps a path out of `git status` without editing a file the project versions.
pub(crate) fn ignore_locally(project_root: &Path, entry: &str) -> Result<(), WorkspaceError> {
    let exclude = git(project_root, &["rev-parse", "--git-path", "info/exclude"])?;
    let exclude = project_root.join(exclude);
    let current = fs::read_to_string(&exclude).unwrap_or_default();
    if current.lines().any(|line| line.trim() == entry) {
        return Ok(());
    }
    if let Some(folder) = exclude.parent() {
        fs::create_dir_all(folder)?;
    }
    let mut file = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(exclude)?;
    if !current.is_empty() && !current.ends_with('\n') {
        writeln!(file)?;
    }
    writeln!(file, "{entry}")?;
    Ok(())
}

pub(crate) fn git(folder: &Path, arguments: &[&str]) -> Result<String, GitError> {
    Ok(git_raw(folder, arguments)?.trim().to_owned())
}

fn git_raw(folder: &Path, arguments: &[&str]) -> Result<String, GitError> {
    let mut command = windowless("git");
    command.arg("-C").arg(folder).args(arguments);
    output_text(&mut command)
}

fn output_text(command: &mut Command) -> Result<String, GitError> {
    // Without a terminal, a password prompt would hang the call forever.
    let output = command
        .env("GIT_TERMINAL_PROMPT", "0")
        .output()
        .map_err(GitError::Unavailable)?;
    if !output.status.success() {
        return Err(GitError::SyncFailed(
            String::from_utf8_lossy(&output.stderr).trim().to_owned(),
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}
