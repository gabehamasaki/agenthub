use std::{
    fs,
    path::{Component, Path, PathBuf},
};

use super::ports::PermissionQuestion;
use crate::{
    domain::{conversation::ToolKind, project::Permissions},
    orchestration::sandbox::SandboxPolicy,
};

/// The rule of the project's sandbox that this command breaks. It comes before the project's
/// permissions: even a project that trusts everything does not run a force push by mistake.
/// A best-effort guardrail, see `orchestration::sandbox`.
pub fn denied_command<'a>(
    policy: &'a SandboxPolicy,
    question: &PermissionQuestion,
) -> Option<&'a str> {
    if question.tool_kind != ToolKind::Execute {
        return None;
    }
    // The CLIs put the command in the detail, or only in the title.
    [question.detail.as_deref(), Some(question.title.as_str())]
        .into_iter()
        .flatten()
        .find_map(|text| policy.denied_by(text))
}

/// Whether the project's permissions let this question go ahead without asking the user.
pub fn goes_ahead(permissions: Permissions, project: &Path, question: &PermissionQuestion) -> bool {
    // A choice between several ways to allow is for the user.
    if question.allow_option().is_none() {
        return false;
    }
    match permissions {
        Permissions::Ask => false,
        Permissions::Everything => true,
        Permissions::InsideProject => stays_inside(project, question),
    }
}

fn stays_inside(project: &Path, question: &PermissionQuestion) -> bool {
    match question.tool_kind {
        // The owner trusts commands, which start in the project folder. The app cannot tell what
        // a command touches, so only a sandbox of the CLI could confine them.
        ToolKind::Execute => true,
        ToolKind::Fetch | ToolKind::Other => false,
        ToolKind::Search | ToolKind::Read | ToolKind::Edit | ToolKind::Delete | ToolKind::Move => {
            let changed = question.changes.iter().map(|change| change.path.as_str());
            let paths: Vec<_> = question
                .paths
                .iter()
                .map(String::as_str)
                .chain(changed)
                .collect();
            // Without a path, a search looks in the project folder; the rest cannot be checked.
            let unchecked = paths.is_empty() && question.tool_kind == ToolKind::Search;
            unchecked || (!paths.is_empty() && paths.iter().all(|path| is_inside(project, path)))
        }
    }
}

/// Relative paths are read from the project folder. Links that lead out of it do not count.
fn is_inside(project: &Path, path: &str) -> bool {
    let (Some(root), Some(clean)) = (clean(project), clean(&project.join(path))) else {
        return false;
    };
    if !clean.starts_with(&root) {
        return false;
    }
    let real_root = fs::canonicalize(project).unwrap_or(root);
    // The file may not exist yet: its closest folder that does must be inside.
    clean
        .ancestors()
        .find_map(|ancestor| fs::canonicalize(ancestor).ok())
        .is_some_and(|real| real.starts_with(real_root))
}

/// Resolves `.` and `..` without touching the disk. `None` when it climbs above the root.
fn clean(path: &Path) -> Option<PathBuf> {
    let mut clean = PathBuf::new();
    for part in path.components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir => {
                if !clean.pop() {
                    return None;
                }
            }
            part => clean.push(part),
        }
    }
    Some(clean)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        application::ports::{PermissionKind, PermissionOption},
        domain::conversation::FileChange,
    };

    fn question(tool_kind: ToolKind, paths: &[&str]) -> PermissionQuestion {
        PermissionQuestion {
            tool_kind,
            title: String::new(),
            detail: None,
            changes: Vec::new(),
            paths: paths.iter().map(|path| (*path).to_owned()).collect(),
            options: vec![PermissionOption {
                id: "yes".into(),
                label: "yes".into(),
                kind: PermissionKind::AllowOnce,
            }],
        }
    }

    fn inside(kind: ToolKind, paths: &[&str]) -> bool {
        let project = tempfile::tempdir().unwrap();
        let paths: Vec<String> = paths
            .iter()
            .map(|path| path.replace("{project}", &project.path().display().to_string()))
            .collect();
        let paths: Vec<&str> = paths.iter().map(String::as_str).collect();
        goes_ahead(
            Permissions::InsideProject,
            project.path(),
            &question(kind, &paths),
        )
    }

    #[test]
    fn files_of_the_project_go_ahead_and_the_rest_asks() {
        assert!(inside(ToolKind::Edit, &["{project}/src/new/file.rs"]));
        assert!(inside(ToolKind::Delete, &["src/main.rs"]));
        assert!(!inside(ToolKind::Edit, &["{project}/../other/file.rs"]));
        assert!(!inside(ToolKind::Read, &["../secrets.txt"]));
        assert!(!inside(ToolKind::Edit, &["/etc/hosts"]));
        assert!(!inside(ToolKind::Edit, &["{project}/a.rs", "/tmp/b.rs"]));
    }

    #[test]
    fn what_cannot_be_checked_asks() {
        assert!(!inside(ToolKind::Edit, &[]));
        assert!(!inside(ToolKind::Fetch, &[]));
        assert!(inside(ToolKind::Search, &[]));
        assert!(inside(ToolKind::Execute, &[]));
    }

    #[test]
    fn changes_count_as_paths_and_choices_are_the_users() {
        let project = tempfile::tempdir().unwrap();
        let mut edit = question(ToolKind::Edit, &[]);
        edit.changes = vec![FileChange {
            path: "/etc/hosts".into(),
            old_text: None,
            new_text: String::new(),
        }];
        assert!(!goes_ahead(
            Permissions::InsideProject,
            project.path(),
            &edit
        ));

        let mut choice = question(ToolKind::Execute, &[]);
        choice.options.push(PermissionOption {
            id: "always".into(),
            label: "always".into(),
            kind: PermissionKind::AllowOnce,
        });
        assert!(!goes_ahead(
            Permissions::Everything,
            project.path(),
            &choice
        ));
    }

    #[cfg(unix)]
    #[test]
    fn a_link_that_leads_out_of_the_project_does_not_count() {
        let project = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        std::os::unix::fs::symlink(outside.path(), project.path().join("link")).unwrap();
        let edit = question(ToolKind::Edit, &["link/file.txt"]);
        assert!(!goes_ahead(
            Permissions::InsideProject,
            project.path(),
            &edit
        ));
    }

    #[test]
    fn a_denied_command_is_found_in_the_detail_or_the_title() {
        let policy = SandboxPolicy::default();
        let mut command = question(ToolKind::Execute, &[]);
        assert_eq!(denied_command(&policy, &command), None);
        command.detail = Some("git push --force origin main".into());
        assert!(denied_command(&policy, &command).is_some());
        command.detail = None;
        command.title = "gh release create v1".into();
        assert!(denied_command(&policy, &command).is_some());
        // Only commands are read: a file called like a command is not one.
        let mut edit = question(ToolKind::Edit, &[]);
        edit.title = "git push --force".into();
        assert_eq!(denied_command(&policy, &edit), None);
    }

    #[test]
    fn ask_never_goes_ahead() {
        let project = tempfile::tempdir().unwrap();
        let read = question(ToolKind::Read, &["a.txt"]);
        assert!(!goes_ahead(Permissions::Ask, project.path(), &read));
    }
}
