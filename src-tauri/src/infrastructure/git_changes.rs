use std::{
    collections::HashMap,
    fs,
    io::ErrorKind,
    path::{Component, Path},
    process::Output,
};

use super::{git::GitError, process::windowless};

/// A diff past this is cut: a lockfile or a build file would freeze the window.
const MAX_DIFF_BYTES: usize = 1 << 20;
/// Untracked files are counted by reading them, so a huge one is not worth it.
const MAX_COUNTED_BYTES: u64 = 1 << 20;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChangeKind {
    Added,
    Modified,
    Deleted,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangedFile {
    /// Relative to the repository, with `/` on every system.
    pub path: String,
    pub kind: ChangeKind,
    /// `None` for a binary file.
    pub lines: Option<LineCount>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LineCount {
    pub added: usize,
    pub removed: usize,
}

#[derive(Debug, PartialEq, Eq)]
pub struct FileDiff {
    /// The unified diff, as `git diff` prints it.
    pub text: String,
    pub truncated: bool,
}

/// The files changed since the last commit, untracked ones included. `None` when the folder is not
/// in a repository or git is not installed: both are plain folders.
pub fn read_changed_files(folder: &Path) -> Result<Option<Vec<ChangedFile>>, GitError> {
    let Some(status) = git(
        folder,
        &[
            "status",
            "--porcelain=v1",
            "-z",
            "--untracked-files=all",
            "--no-renames",
        ],
    )?
    else {
        return Ok(None);
    };
    let base = base_of(folder)?;
    let numstat = git(folder, &["diff", base, "--numstat", "-z", "--no-renames"])?
        .ok_or_else(|| GitError::Failed("git went away".into()))?;
    let counts = parse_numstat(&String::from_utf8_lossy(&numstat.stdout));

    let mut files = parse_status(&String::from_utf8_lossy(&status.stdout));
    for file in &mut files {
        file.lines = counts
            .get(&file.path)
            .copied()
            .or_else(|| count_untracked(folder, file));
    }
    files.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(Some(files))
}

/// The diff of one file against the last commit. An untracked file is all additions.
pub fn read_file_diff(folder: &Path, path: &str) -> Result<FileDiff, GitError> {
    // The path comes from the screen, and `--no-index` would read any file that it names.
    let is_inside = Path::new(path)
        .components()
        .all(|part| matches!(part, Component::Normal(_)));
    if path.is_empty() || !is_inside {
        return Err(GitError::Failed(format!(
            "not a file of the project: {path}"
        )));
    }
    let base = base_of(folder)?;
    let tracked = git(
        folder,
        &[
            "--literal-pathspecs",
            "diff",
            base,
            "--no-renames",
            "--",
            path,
        ],
    )?
    .ok_or_else(|| GitError::Failed("git went away".into()))?;
    let output = if tracked.stdout.is_empty() {
        // `--no-index` exits with 1 when the files differ.
        git_allowing(folder, &["diff", "--no-index", "--", "/dev/null", path], 1)?
    } else {
        tracked
    };
    let text = String::from_utf8_lossy(&output.stdout);
    Ok(cut(&text))
}

fn cut(text: &str) -> FileDiff {
    if text.len() <= MAX_DIFF_BYTES {
        return FileDiff {
            text: text.to_owned(),
            truncated: false,
        };
    }
    let mut end = MAX_DIFF_BYTES;
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    // Ends on a whole line, so that the last one is not shown half.
    let end = text[..end].rfind('\n').map_or(end, |newline| newline + 1);
    FileDiff {
        text: text[..end].to_owned(),
        truncated: true,
    }
}

/// What to compare with: the last commit or, before the first one, what was staged.
fn base_of(folder: &Path) -> Result<&'static str, GitError> {
    let head = git_allowing(folder, &["rev-parse", "--verify", "--quiet", "HEAD"], 1)?;
    Ok(match head.status.success() {
        true => "HEAD",
        false => "--cached",
    })
}

fn git(folder: &Path, arguments: &[&str]) -> Result<Option<Output>, GitError> {
    let output = windowless("git")
        .arg("-C")
        .arg(folder)
        .args(arguments)
        .output();
    let output = match output {
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        output => output.map_err(GitError::Unavailable)?,
    };
    if output.status.success() {
        return Ok(Some(output));
    }
    let message = String::from_utf8_lossy(&output.stderr);
    if message.contains("not a git repository") {
        return Ok(None);
    }
    Err(GitError::Failed(message.trim().to_owned()))
}

/// For commands where `exit_code` means "found something" and not a failure.
fn git_allowing(folder: &Path, arguments: &[&str], exit_code: i32) -> Result<Output, GitError> {
    let output = windowless("git")
        .arg("-C")
        .arg(folder)
        .args(arguments)
        .output()
        .map_err(GitError::Unavailable)?;
    if output.status.success() || output.status.code() == Some(exit_code) {
        return Ok(output);
    }
    Err(GitError::Failed(
        String::from_utf8_lossy(&output.stderr).trim().to_owned(),
    ))
}

/// Entries look like `XY path`, ended by NUL.
fn parse_status(porcelain: &str) -> Vec<ChangedFile> {
    porcelain
        .split('\0')
        .filter_map(|entry| {
            let (code, path) = (entry.get(..2)?, entry.get(3..)?);
            let kind = match code {
                "??" => ChangeKind::Added,
                _ if code.contains('D') => ChangeKind::Deleted,
                _ if code.contains('A') => ChangeKind::Added,
                _ => ChangeKind::Modified,
            };
            Some(ChangedFile {
                path: path.to_owned(),
                kind,
                lines: None,
            })
        })
        .collect()
}

/// Entries look like `added<TAB>removed<TAB>path`, ended by NUL. A binary file has `-` for both.
fn parse_numstat(numstat: &str) -> HashMap<String, LineCount> {
    numstat
        .split('\0')
        .filter_map(|entry| {
            let mut parts = entry.splitn(3, '\t');
            let added = parts.next()?.parse().ok()?;
            let removed = parts.next()?.parse().ok()?;
            Some((parts.next()?.to_owned(), LineCount { added, removed }))
        })
        .collect()
}

/// Git has no counts for a file that it does not track, so it is read.
fn count_untracked(folder: &Path, file: &ChangedFile) -> Option<LineCount> {
    if file.kind != ChangeKind::Added {
        return None;
    }
    let path = folder.join(&file.path);
    if fs::metadata(&path).ok()?.len() > MAX_COUNTED_BYTES {
        return None;
    }
    let bytes = fs::read(path).ok()?;
    if bytes.contains(&0) {
        return None;
    }
    let text = String::from_utf8_lossy(&bytes);
    Some(LineCount {
        added: text.lines().count(),
        removed: 0,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(folder: &Path, arguments: &[&str]) {
        let status = windowless("git")
            .arg("-C")
            .arg(folder)
            .args([
                "-c",
                "user.name=Teste",
                "-c",
                "user.email=teste@example.com",
            ])
            .args(arguments)
            .status()
            .unwrap();
        assert!(status.success(), "git {arguments:?}");
    }

    fn repository() -> tempfile::TempDir {
        let folder = tempfile::tempdir().unwrap();
        run(folder.path(), &["init", "--quiet"]);
        fs::write(folder.path().join("a.txt"), "um\ndois\ntres\n").unwrap();
        fs::write(folder.path().join("gone.txt"), "x\n").unwrap();
        run(folder.path(), &["add", "."]);
        run(folder.path(), &["commit", "--quiet", "-m", "first"]);
        folder
    }

    fn file(path: &str, kind: ChangeKind, added: usize, removed: usize) -> ChangedFile {
        ChangedFile {
            path: path.into(),
            kind,
            lines: Some(LineCount { added, removed }),
        }
    }

    #[test]
    fn lists_changed_added_and_deleted_files_with_their_lines() {
        let folder = repository();
        fs::write(folder.path().join("a.txt"), "um\nDOIS\ntres\nquatro\n").unwrap();
        fs::remove_file(folder.path().join("gone.txt")).unwrap();
        fs::create_dir(folder.path().join("src")).unwrap();
        fs::write(folder.path().join("src/new.rs"), "fn main() {}\n").unwrap();
        fs::write(folder.path().join("logo.png"), [0, 1, 2]).unwrap();

        let files = read_changed_files(folder.path()).unwrap().unwrap();

        assert_eq!(
            files,
            [
                file("a.txt", ChangeKind::Modified, 2, 1),
                file("gone.txt", ChangeKind::Deleted, 0, 1),
                ChangedFile {
                    path: "logo.png".into(),
                    kind: ChangeKind::Added,
                    lines: None
                },
                file("src/new.rs", ChangeKind::Added, 1, 0),
            ]
        );
    }

    #[test]
    fn a_repository_without_commits_shows_everything_as_new() {
        let folder = tempfile::tempdir().unwrap();
        run(folder.path(), &["init", "--quiet"]);
        fs::write(folder.path().join("a.txt"), "um\n").unwrap();
        run(folder.path(), &["add", "a.txt"]);

        let files = read_changed_files(folder.path()).unwrap().unwrap();
        assert_eq!(files, [file("a.txt", ChangeKind::Added, 1, 0)]);
        assert!(
            read_file_diff(folder.path(), "a.txt")
                .unwrap()
                .text
                .contains("+um")
        );
    }

    #[test]
    fn reads_the_diff_of_a_tracked_and_of_an_untracked_file() {
        let folder = repository();
        fs::write(folder.path().join("a.txt"), "um\nDOIS\ntres\n").unwrap();
        fs::write(folder.path().join("new.txt"), "novo\n").unwrap();

        let tracked = read_file_diff(folder.path(), "a.txt").unwrap();
        assert!(tracked.text.contains("-dois\n+DOIS"), "{}", tracked.text);
        let untracked = read_file_diff(folder.path(), "new.txt").unwrap();
        assert!(untracked.text.contains("+novo"), "{}", untracked.text);
        assert!(!tracked.truncated && !untracked.truncated);
    }

    #[test]
    fn a_plain_folder_has_no_changes() {
        let folder = tempfile::tempdir().unwrap();
        assert_eq!(read_changed_files(folder.path()).unwrap(), None);
    }

    #[test]
    fn refuses_paths_that_leave_the_project() {
        let folder = repository();
        for path in ["", "../secret", "/etc/passwd", "a/../../b"] {
            assert!(read_file_diff(folder.path(), path).is_err(), "{path}");
        }
    }

    #[test]
    fn cuts_a_huge_diff_at_the_end_of_a_line() {
        let line = "+linha com texto\n";
        let text = line.repeat(MAX_DIFF_BYTES / line.len() + 10);
        let diff = cut(&text);
        assert!(diff.truncated);
        assert!(diff.text.len() <= MAX_DIFF_BYTES);
        assert!(diff.text.ends_with('\n'));
    }
}
