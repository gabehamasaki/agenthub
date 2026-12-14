use std::{
    collections::VecDeque,
    fs,
    io::{self, ErrorKind},
    path::Path,
};

const MAX_FILES: usize = 400;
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
    let mut files = Vec::new();
    let mut folders = VecDeque::from([root.to_owned()]);
    while let Some(folder) = folders.pop_front() {
        let entries = match fs::read_dir(&folder) {
            // Containers leave folders of other users behind, and they must not hide the rest.
            Err(error) if error.kind() == ErrorKind::PermissionDenied && folder != root => continue,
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
        if files.len() >= MAX_FILES {
            files.truncate(MAX_FILES);
            break;
        }
    }
    Ok(files)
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
}
