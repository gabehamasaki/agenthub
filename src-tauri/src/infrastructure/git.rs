use std::{io::ErrorKind, path::Path};

use super::process::windowless;

/// Where the project's repository stands, as `git status` reports it.
#[derive(Debug, PartialEq, Eq)]
pub struct GitStatus {
    /// `None` when no branch is checked out, such as in the middle of a rebase.
    pub branch: Option<String>,
    /// Files changed, added or untracked since the last commit.
    pub changed_files: usize,
}

#[derive(Debug, thiserror::Error)]
pub enum GitError {
    #[error("could not run git: {0}")]
    Unavailable(std::io::Error),
    #[error("git status failed: {0}")]
    Failed(String),
}

/// `None` when the folder is not in a repository or git is not installed: both are plain folders.
pub fn read_git_status(folder: &Path) -> Result<Option<GitStatus>, GitError> {
    let output = windowless("git")
        .arg("-C")
        .arg(folder)
        .args(["status", "--porcelain=v1", "--branch"])
        .output();
    let output = match output {
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        output => output.map_err(GitError::Unavailable)?,
    };
    if !output.status.success() {
        let message = String::from_utf8_lossy(&output.stderr);
        if message.contains("not a git repository") {
            return Ok(None);
        }
        return Err(GitError::Failed(message.trim().to_owned()));
    }
    Ok(Some(parse_status(&String::from_utf8_lossy(&output.stdout))))
}

fn parse_status(porcelain: &str) -> GitStatus {
    let mut lines = porcelain.lines();
    let branch = lines
        .next()
        .and_then(|header| header.strip_prefix("## "))
        .and_then(parse_branch);
    GitStatus {
        branch,
        changed_files: lines.filter(|line| !line.is_empty()).count(),
    }
}

/// Reads headers such as `main...origin/main [ahead 1]` or `No commits yet on main`.
fn parse_branch(header: &str) -> Option<String> {
    let header = header.strip_prefix("No commits yet on ").unwrap_or(header);
    if header.starts_with("HEAD (no branch)") {
        return None;
    }
    let branch = header.split("...").next()?.split(' ').next()?;
    Some(branch.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn status(branch: Option<&str>, changed_files: usize) -> GitStatus {
        GitStatus {
            branch: branch.map(str::to_owned),
            changed_files,
        }
    }

    #[test]
    fn reads_the_branch_and_counts_changed_files() {
        let porcelain = "## feat/pix...origin/feat/pix [ahead 2]\n M src/app.tsx\n?? notes.md\n";
        assert_eq!(parse_status(porcelain), status(Some("feat/pix"), 2));
    }

    #[test]
    fn reads_new_repositories_and_detached_heads() {
        assert_eq!(
            parse_status("## No commits yet on main\n"),
            status(Some("main"), 0)
        );
        assert_eq!(parse_status("## main\n"), status(Some("main"), 0));
        assert_eq!(parse_status("## HEAD (no branch)\n M a\n"), status(None, 1));
    }

    #[test]
    fn a_plain_folder_has_no_status() {
        let folder = tempfile::tempdir().unwrap();
        assert_eq!(read_git_status(folder.path()).unwrap(), None);
    }
}
