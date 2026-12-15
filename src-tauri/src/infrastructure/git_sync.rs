use std::path::Path;

use super::{git::GitError, process::windowless};

/// Every function here works on any folder of a repository, so a worktree is as good as the main one.

/// Commits everything that changed, new files included.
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
