use std::path::Path;

use super::{git::GitError, process::windowless};

/// Every function here works on any folder of a repository, so a worktree is as good as the main one.

/// Commits only `files`, whatever else is staged or changed. Paths are read literally: a `*` is
/// part of the name, never a wildcard.
pub fn commit_files(folder: &Path, files: &[String], message: &str) -> Result<(), GitError> {
    let message = message.trim();
    if message.is_empty() {
        return Err(GitError::BlankCommitMessage);
    }
    let mut add = vec!["--literal-pathspecs", "add", "--all", "--"];
    add.extend(files.iter().map(String::as_str));
    run(folder, &add)?;
    let mut commit = vec![
        "--literal-pathspecs",
        "commit",
        "--quiet",
        "-m",
        message,
        "--",
    ];
    commit.extend(files.iter().map(String::as_str));
    run(folder, &commit)?;
    Ok(())
}

/// Commits everything that changed, new files included. Meant for a run's own worktree: in the
/// project's folder, where the person's own changes lie, use `commit_files`.
pub fn commit_all(folder: &Path, message: &str) -> Result<(), GitError> {
    let message = message.trim();
    if message.is_empty() {
        return Err(GitError::BlankCommitMessage);
    }
    run(folder, &["add", "--all"])?;
    run(folder, &["commit", "--quiet", "-m", message])?;
    Ok(())
}

/// Publishes the current branch, creating it on `origin` when it is not there yet.
pub fn push(folder: &Path) -> Result<(), GitError> {
    run(folder, &["push", "--set-upstream", "origin", "HEAD"])?;
    Ok(())
}

/// Brings in what the branch has upstream, only when that needs no merge, so nothing is left half done.
pub fn pull(folder: &Path) -> Result<(), GitError> {
    run(folder, &["pull", "--ff-only"])?;
    Ok(())
}

/// What a commit of everything would hold, for whoever writes its message: the summary, the diff
/// cut at `MAX_CHANGES_BYTES` and the new files, which `git diff` does not show.
pub fn describe_changes(folder: &Path) -> Result<String, GitError> {
    // Before the first commit there is no `HEAD` to compare with, and everything is new.
    let diff =
        capture(folder, &["diff", "HEAD", "--stat", "--patch", "--no-color"]).unwrap_or_default();
    let new_files = capture(folder, &["ls-files", "--others", "--exclude-standard"])?;
    let mut text = diff;
    if !new_files.trim().is_empty() {
        text.push_str("\nNew files:\n");
        text.push_str(&new_files);
    }
    if text.trim().is_empty() {
        return Err(GitError::SyncFailed("nothing to commit".into()));
    }
    let mut end = text.len().min(MAX_CHANGES_BYTES);
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    text.truncate(end);
    Ok(text)
}

const MAX_CHANGES_BYTES: usize = 30_000;

fn capture(folder: &Path, arguments: &[&str]) -> Result<String, GitError> {
    let output = windowless("git")
        .arg("-C")
        .arg(folder)
        .args(arguments)
        .output()
        .map_err(GitError::Unavailable)?;
    if !output.status.success() {
        return Err(GitError::SyncFailed(
            String::from_utf8_lossy(&output.stderr).trim().to_owned(),
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

fn run(folder: &Path, arguments: &[&str]) -> Result<(), GitError> {
    let output = windowless("git")
        .arg("-C")
        .arg(folder)
        .args(arguments)
        // Without a terminal, a password prompt would hang the call forever.
        .env("GIT_TERMINAL_PROMPT", "0")
        .output()
        .map_err(GitError::Unavailable)?;
    if output.status.success() {
        return Ok(());
    }
    // `git commit` explains "nothing to commit" on stdout.
    let stderr = String::from_utf8_lossy(&output.stderr);
    let text = match stderr.trim() {
        "" => String::from_utf8_lossy(&output.stdout).trim().to_owned(),
        text => text.to_owned(),
    };
    Err(GitError::SyncFailed(text))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn git(folder: &Path, args: &[&str]) -> String {
        let output = windowless("git")
            .arg("-C")
            .arg(folder)
            .args(["-c", "user.name=t", "-c", "user.email=t@t"])
            .args(args)
            .output()
            .unwrap();
        assert!(output.status.success(), "{args:?}");
        String::from_utf8_lossy(&output.stdout).trim().to_owned()
    }

    fn repository_with_remote() -> (tempfile::TempDir, tempfile::TempDir) {
        let remote = tempfile::tempdir().unwrap();
        git(remote.path(), &["init", "--quiet", "--bare"]);
        let local = tempfile::tempdir().unwrap();
        git(local.path(), &["init", "--quiet"]);
        git(local.path(), &["config", "user.name", "t"]);
        git(local.path(), &["config", "user.email", "t@t"]);
        git(
            local.path(),
            &["remote", "add", "origin", remote.path().to_str().unwrap()],
        );
        (remote, local)
    }

    #[test]
    fn commits_new_and_changed_files_then_pushes() {
        let (remote, local) = repository_with_remote();
        std::fs::write(local.path().join("a.txt"), "one").unwrap();
        commit_all(local.path(), "  first  ").unwrap();
        assert_eq!(git(local.path(), &["log", "-1", "--format=%s"]), "first");
        assert_eq!(git(local.path(), &["status", "--porcelain"]), "");
        push(local.path()).unwrap();
        assert!(!git(remote.path(), &["branch", "--list"]).is_empty());
    }

    #[test]
    fn commits_only_the_chosen_files() {
        let (_remote, local) = repository_with_remote();
        std::fs::write(local.path().join("a.txt"), "one").unwrap();
        std::fs::write(local.path().join("b.txt"), "one").unwrap();
        commit_all(local.path(), "first").unwrap();
        std::fs::write(local.path().join("a.txt"), "two").unwrap();
        std::fs::write(local.path().join("b.txt"), "two").unwrap();
        std::fs::write(local.path().join("c.txt"), "new").unwrap();
        git(local.path(), &["add", "b.txt"]);

        commit_files(local.path(), &["a.txt".into(), "c.txt".into()], "partial").unwrap();

        assert_eq!(
            git(local.path(), &["show", "--name-only", "--format=", "HEAD"]),
            "a.txt\nc.txt"
        );
        assert_eq!(git(local.path(), &["status", "--porcelain"]), "M  b.txt");
    }

    #[test]
    fn a_star_is_a_name_and_not_a_wildcard() {
        let (_remote, local) = repository_with_remote();
        std::fs::write(local.path().join("a.txt"), "one").unwrap();
        commit_all(local.path(), "first").unwrap();
        std::fs::write(local.path().join("a.txt"), "two").unwrap();
        assert!(commit_files(local.path(), &["*.txt".into()], "wide").is_err());
        assert_eq!(git(local.path(), &["status", "--porcelain"]), "M a.txt");
    }

    #[test]
    fn describes_edits_and_new_files() {
        let (_remote, local) = repository_with_remote();
        std::fs::write(local.path().join("a.txt"), "one").unwrap();
        commit_all(local.path(), "first").unwrap();
        std::fs::write(local.path().join("a.txt"), "two").unwrap();
        std::fs::write(local.path().join("b.txt"), "new").unwrap();
        let text = describe_changes(local.path()).unwrap();
        assert!(text.contains("+two"));
        assert!(text.contains("New files:\nb.txt"));
        commit_all(local.path(), "second").unwrap();
        assert!(describe_changes(local.path()).is_err());
    }

    #[test]
    fn refuses_a_blank_message_and_an_empty_commit() {
        let (_remote, local) = repository_with_remote();
        assert!(matches!(
            commit_all(local.path(), "  "),
            Err(GitError::BlankCommitMessage)
        ));
        assert!(matches!(
            commit_all(local.path(), "nothing"),
            Err(GitError::SyncFailed(_))
        ));
    }

    #[test]
    fn pulls_what_another_clone_pushed() {
        let (remote, local) = repository_with_remote();
        std::fs::write(local.path().join("a.txt"), "one").unwrap();
        commit_all(local.path(), "first").unwrap();
        push(local.path()).unwrap();

        let other = tempfile::tempdir().unwrap();
        git(
            other.path(),
            &["clone", "--quiet", remote.path().to_str().unwrap(), "."],
        );
        std::fs::write(other.path().join("b.txt"), "two").unwrap();
        commit_all(other.path(), "second").unwrap();
        push(other.path()).unwrap();

        pull(local.path()).unwrap();
        assert!(local.path().join("b.txt").exists());
    }
}
