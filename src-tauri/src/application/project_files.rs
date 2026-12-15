use std::{
    collections::VecDeque,
    fs,
    io::{self, ErrorKind},
    path::{Component, Path, PathBuf},
};

const MAX_FILES: usize = 400;
/// Searching reads files, so it stops at these.
const MAX_SEARCHED_FILES: usize = 5_000;
const MAX_SEARCHED_BYTES: u64 = 512 * 1024;
const MAX_MATCHES: usize = 50;
const MAX_LINE_CHARS: usize = 200;
/// Dependencies and build results, which say little about the project. Hidden folders are also out.
const SKIPPED_FOLDERS: &[&str] = &[
    "__pycache__",
    "bin",
    "build",
    "coverage",
    "dist",
    "node_modules",
    "obj",
    "out",
    "target",
    "vendor",
    "venv",
];

/// Paths relative to `root`. When there are too many, the ones closest to the root are kept.
pub(super) fn list_project_files(
    root: &Path,
    accepts: impl Fn(&Path) -> bool,
) -> io::Result<Vec<String>> {
    walk(root, root, accepts, MAX_FILES).map(|walked| walked.files)
}

/// The files under `folder`, which is relative to `root`, closest to it first.
pub(super) fn list_folder(root: &Path, folder: Option<&str>) -> io::Result<Walked> {
    walk(root, &resolve_folder(root, folder)?, |_| true, MAX_FILES)
}

/// Files whose path has `name`, or whose lines have `text`, ignoring case.
pub(super) fn find_in_project(
    root: &Path,
    folder: Option<&str>,
    name: Option<&str>,
    text: Option<&str>,
) -> io::Result<Found> {
    let name = name.map(str::to_lowercase);
    let text = text.map(str::to_lowercase);
    let walked = walk(
        root,
        &resolve_folder(root, folder)?,
        |path| {
            name.as_ref()
                .is_none_or(|name| path.to_string_lossy().to_lowercase().contains(name))
        },
        MAX_SEARCHED_FILES,
    )?;
    let mut found = Found {
        matches: Vec::new(),
        truncated: walked.truncated,
    };
    let Some(text) = text else {
        found.truncated |= walked.files.len() > MAX_MATCHES;
        found.matches = walked.files.into_iter().take(MAX_MATCHES).collect();
        return Ok(found);
    };
    for file in walked.files {
        if !search_lines(root, &file, &text, &mut found) {
            found.truncated = true;
            break;
        }
    }
    Ok(found)
}

pub(super) struct Walked {
    pub files: Vec<String>,
    /// There were more files than the limit.
    pub truncated: bool,
}

pub(super) struct Found {
    /// A path, or `path:line: text` when searching inside files.
    pub matches: Vec<String>,
    pub truncated: bool,
}

/// `false` once there are enough matches.
fn search_lines(root: &Path, file: &str, text: &str, found: &mut Found) -> bool {
    let path = root.join(file);
    let is_small = fs::metadata(&path).is_ok_and(|meta| meta.len() <= MAX_SEARCHED_BYTES);
    // Binary files and unreadable ones have nothing to show.
    let Some(content) = is_small.then(|| fs::read_to_string(path).ok()).flatten() else {
        return true;
    };
    for (index, line) in content.lines().enumerate() {
        if !line.to_lowercase().contains(text) {
            continue;
        }
        if found.matches.len() == MAX_MATCHES {
            return false;
        }
        found
            .matches
            .push(format!("{file}:{}: {}", index + 1, shorten(line.trim())));
    }
    true
}

fn shorten(line: &str) -> String {
    match line.char_indices().nth(MAX_LINE_CHARS) {
        Some((end, _)) => format!("{}…", &line[..end]),
        None => line.to_owned(),
    }
}

/// Only paths inside the project: anything else is for the user to allow.
fn resolve_folder(root: &Path, folder: Option<&str>) -> io::Result<PathBuf> {
    let Some(folder) = folder.map(str::trim).filter(|folder| !folder.is_empty()) else {
        return Ok(root.to_owned());
    };
    let inside = Path::new(folder)
        .components()
        .all(|part| matches!(part, Component::Normal(_) | Component::CurDir));
    if !inside {
        return Err(io::Error::new(
            ErrorKind::InvalidInput,
            "the folder must be inside the project, written relative to its root",
        ));
    }
    let path = root.join(folder);
    if !path.is_dir() {
        return Err(io::Error::new(
            ErrorKind::NotFound,
            format!("{folder} is not a folder of the project"),
        ));
    }
    Ok(path)
}

fn walk(
    root: &Path,
    start: &Path,
    accepts: impl Fn(&Path) -> bool,
    limit: usize,
) -> io::Result<Walked> {
    let mut files = Vec::new();
    let mut folders = VecDeque::from([start.to_owned()]);
    while let Some(folder) = folders.pop_front() {
        let entries = match fs::read_dir(&folder) {
            // Containers leave folders of other users behind, and they must not hide the rest.
            Err(error) if error.kind() == ErrorKind::PermissionDenied && folder != start => {
                continue;
            }
            entries => entries?,
        };
        let mut entries = entries.collect::<io::Result<Vec<_>>>()?;
        entries.sort_by_key(fs::DirEntry::file_name);
        for entry in entries {
            let name = entry.file_name();
            let name = name.to_string_lossy();
            // Links are listed but not followed, since they may lead out of the project.
            if !entry.file_type()?.is_dir() {
                let path = entry.path();
                let relative = path.strip_prefix(root).unwrap_or(&path);
                if accepts(relative) {
                    // Windows separates with `\`, and the user and the agents see one form only.
                    let parts = relative
                        .components()
                        .map(|part| part.as_os_str().to_string_lossy());
                    files.push(parts.collect::<Vec<_>>().join("/"));
                }
            } else if !name.starts_with('.') && !SKIPPED_FOLDERS.contains(&&*name) {
                folders.push_back(entry.path());
            }
        }
        if files.len() >= limit {
            let truncated = files.len() > limit || !folders.is_empty();
            files.truncate(limit);
            return Ok(Walked { files, truncated });
        }
    }
    Ok(Walked {
        files,
        truncated: false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_what_belongs_to_the_project_from_the_root_down() {
        let root = tempfile::tempdir().unwrap();
        for file in [
            "src/app/main.ts",
            "src/index.ts",
            "README.md",
            ".env.example",
            ".git/config",
            "node_modules/react/index.js",
        ] {
            let path = root.path().join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, "").unwrap();
        }
        assert_eq!(
            list_project_files(root.path(), |_| true).unwrap(),
            [
                ".env.example",
                "README.md",
                "src/index.ts",
                "src/app/main.ts"
            ]
        );
    }

    #[test]
    fn keeps_the_list_short() {
        let root = tempfile::tempdir().unwrap();
        for index in 0..MAX_FILES + 5 {
            fs::write(root.path().join(format!("{index}.txt")), "").unwrap();
        }
        let files = list_project_files(root.path(), |_| true).unwrap();
        assert_eq!(files.len(), MAX_FILES);
    }

    #[test]
    fn says_when_the_list_was_cut() {
        let root = tempfile::tempdir().unwrap();
        for index in 0..MAX_FILES + 5 {
            fs::write(root.path().join(format!("{index}.txt")), "").unwrap();
        }
        assert!(list_folder(root.path(), None).unwrap().truncated);
        fs::create_dir(root.path().join("empty")).unwrap();
        assert!(!list_folder(root.path(), Some("empty")).unwrap().truncated);
    }

    #[test]
    fn long_matches_are_shortened_and_binary_files_skipped() {
        let root = tempfile::tempdir().unwrap();
        fs::write(
            root.path().join("long.txt"),
            format!("needle {}", "x".repeat(500)),
        )
        .unwrap();
        fs::write(
            root.path().join("image.bin"),
            [0xff, 0xfe, b'n', b'e', b'e', b'd', b'l', b'e'],
        )
        .unwrap();
        let found = find_in_project(root.path(), None, None, Some("NEEDLE")).unwrap();
        assert_eq!(found.matches.len(), 1);
        assert!(found.matches[0].starts_with("long.txt:1: needle xxx"));
        assert!(found.matches[0].ends_with('…'));
    }
}
