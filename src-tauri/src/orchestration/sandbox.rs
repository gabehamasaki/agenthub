//! Guardrails against the agent's slips, such as a force push or a release nobody asked for.
//!
//! This is **not a security boundary**. It reads the text of a command, and a script, an alias,
//! a variable or a subshell gets around it. Only an operating system sandbox (AppContainer on
//! Windows, Seatbelt on macOS, bubblewrap on Linux) can confine a program, and that is not part
//! of v2. What it does is stop the honest mistake before the CLI runs it.

use crate::domain::project::ProjectId;
use crate::{domain::repositories::RepositoryError, domain::work_item::WorkItemId};

/// Commands that the agents of a project may not run until the project says otherwise.
pub const DEFAULT_DENIED_COMMANDS: [&str; 3] = [
    "git push --force|-f|--force-with-lease|--force-if-includes",
    "git push +*",
    "gh release create",
];

/// The levels of effort, from the least to the most. A CLI may offer only some of them.
const EFFORT_LEVELS: [&str; 6] = ["minimal", "low", "medium", "high", "xhigh", "max"];

/// A rule is words that must show up in a command, in that order: the first is the program, and
/// `a|b` accepts either one. A word ending in `*` matches any word that starts like it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SandboxPolicy {
    rules: Vec<String>,
}

impl Default for SandboxPolicy {
    fn default() -> Self {
        Self::new(
            DEFAULT_DENIED_COMMANDS
                .iter()
                .map(ToString::to_string)
                .collect(),
        )
    }
}

impl SandboxPolicy {
    pub fn new(rules: Vec<String>) -> Self {
        let rules = rules
            .into_iter()
            .map(|rule| rule.trim().to_owned())
            .filter(|rule| !rule.is_empty())
            .collect();
        Self { rules }
    }

    pub fn rules(&self) -> &[String] {
        &self.rules
    }

    /// The first rule that `command` breaks, if any. A line of a script and the pieces of
    /// `a && b | c` are each looked at on their own, and so is what a `bash -c "..."` carries.
    pub fn denied_by(&self, command: &str) -> Option<&str> {
        let segments = split_segments(command);
        self.rules
            .iter()
            .find(|rule| segments.iter().any(|words| matches_rule(rule, words)))
            .map(String::as_str)
    }
}

fn split_segments(command: &str) -> Vec<Vec<String>> {
    let separated = command
        .replace("&&", ";")
        .replace("||", ";")
        .replace(['|', '\n', '\r', '(', ')', '`', '{', '}'], ";");
    separated
        .split(';')
        .map(|segment| {
            segment
                .split_whitespace()
                .map(|word| word.trim_matches(['\'', '"']).to_owned())
                .filter(|word| !word.is_empty())
                .collect::<Vec<_>>()
        })
        .filter(|words| !words.is_empty())
        .collect()
}

fn matches_rule(rule: &str, words: &[String]) -> bool {
    let mut steps = rule.split_whitespace().map(|step| step.split('|'));
    let Some(program) = steps.next() else {
        return false;
    };
    let Some(start) = words
        .iter()
        .position(|word| program.clone().any(|name| name == program_name(word)))
    else {
        return false;
    };
    let mut rest = words[start + 1..].iter();
    steps.all(|alternatives| {
        let alternatives: Vec<&str> = alternatives.collect();
        rest.any(|word| {
            alternatives
                .iter()
                .any(|alternative| word_matches(alternative, word))
        })
    })
}

/// `C:\Program Files\Git\bin\git.exe` and `/usr/bin/git` are both `git`.
fn program_name(word: &str) -> String {
    let name = word
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or(word)
        .to_lowercase();
    name.strip_suffix(".exe")
        .map_or(name.clone(), str::to_owned)
}

fn word_matches(pattern: &str, word: &str) -> bool {
    match pattern.strip_suffix('*') {
        Some(prefix) => word.starts_with(prefix),
        None => pattern == word,
    }
}

/// The effort that the card lets the agent ask for: what the agent has, but not above `max`.
/// An agent with no effort of its own keeps the CLI's default, and a level that the list does
/// not know is left as it is, since the CLI is the one to know which levels exist.
pub fn cap_effort(effort: Option<String>, max: Option<&str>) -> Option<String> {
    let (Some(asked), Some(max)) = (effort.as_deref(), max) else {
        return effort;
    };
    let rank = |level: &str| EFFORT_LEVELS.iter().position(|known| *known == level);
    match (rank(asked), rank(max)) {
        (Some(asked_rank), Some(max_rank)) if asked_rank > max_rank => Some(max.to_owned()),
        _ => effort,
    }
}

pub trait SandboxRepository {
    /// What the project forbids; the defaults while it has not chosen.
    fn denied_commands(&self, project_id: ProjectId) -> Result<SandboxPolicy, RepositoryError>;
    fn set_denied_commands(
        &self,
        project_id: ProjectId,
        rules: &[String],
    ) -> Result<(), RepositoryError>;
    fn max_effort(&self, item_id: WorkItemId) -> Result<Option<String>, RepositoryError>;
    fn set_max_effort(
        &self,
        item_id: WorkItemId,
        max_effort: Option<&str>,
    ) -> Result<(), RepositoryError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn denied(command: &str) -> bool {
        SandboxPolicy::default().denied_by(command).is_some()
    }

    #[test]
    fn force_pushes_and_releases_are_denied_however_they_are_written() {
        for command in [
            "git push --force",
            "git push -f origin main",
            "git push origin main --force-with-lease",
            "git -C ../app push --force",
            "git push origin +main",
            "gh release create v1.0 --notes x",
            "cd app && git push -f",
            "make test; gh release create v2",
            "echo ok | git push --force",
            "bash -c \"git push --force\"",
            "'/usr/bin/git' push -f",
            "C:\\Program Files\\Git\\bin\\git.exe push --force",
            "GIT_SSH=x git push -f",
            "(git push -f)",
        ] {
            assert!(denied(command), "{command}");
        }
    }

    #[test]
    fn ordinary_commands_go_ahead() {
        for command in [
            "git push",
            "git push -u origin feat/x",
            "git status",
            "gh release list",
            "gh pr create --title x",
            "cargo test -f",
            "rm -f build.log",
            "echo force",
        ] {
            assert!(!denied(command), "{command}");
        }
    }

    #[test]
    fn a_project_writes_its_own_list() {
        let policy = SandboxPolicy::new(vec![
            "  rm -rf*  ".into(),
            "".into(),
            "terraform apply".into(),
        ]);
        assert_eq!(policy.rules(), ["rm -rf*", "terraform apply"]);
        assert_eq!(policy.denied_by("sudo rm -rf /"), Some("rm -rf*"));
        assert_eq!(
            policy.denied_by("terraform apply -auto-approve"),
            Some("terraform apply")
        );
        assert_eq!(policy.denied_by("git push --force"), None);
    }

    #[test]
    fn effort_is_lowered_to_the_cap_and_never_raised() {
        let cap = |effort: Option<&str>, max: Option<&str>| cap_effort(effort.map(Into::into), max);
        assert_eq!(cap(Some("max"), Some("medium")).as_deref(), Some("medium"));
        assert_eq!(cap(Some("xhigh"), Some("high")).as_deref(), Some("high"));
        assert_eq!(cap(Some("low"), Some("high")).as_deref(), Some("low"));
        assert_eq!(cap(Some("high"), Some("high")).as_deref(), Some("high"));
        assert_eq!(cap(Some("max"), None).as_deref(), Some("max"));
        assert_eq!(cap(None, Some("low")), None);
        assert_eq!(cap(Some("turbo"), Some("low")).as_deref(), Some("turbo"));
        assert_eq!(cap(Some("max"), Some("turbo")).as_deref(), Some("max"));
    }
}
