//! Push memory: the notes that matter to a task are put in front of the agent at its start, since
//! asking for them (`recall`) was done in 0 of 12 tasks. A note about files is tied to the commit
//! it was written at, and stops being pushed once those files change.

use std::{collections::HashMap, path::Path};

use crate::{
    domain::{
        agent::AgentId,
        memory::{Memory, MemoryPush},
        project::{Project, ProjectId},
        repositories::{MemoryRepository, RepositoryError},
    },
    infrastructure::process::windowless,
    orchestration::workspace_manager::build_globset,
};

/// About 500 tokens: what the notes may take of a task's prompt, unless the project says otherwise.
pub const DEFAULT_BUDGET_BYTES: usize = 2_000;
pub const MIN_BUDGET_BYTES: usize = 200;
pub const MAX_BUDGET_BYTES: usize = 16_000;
const MAX_PROMPT_PATHS: usize = 100;

/// Which note: the owner (`None` for the project's) and the title.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemoryKey {
    pub owner: Option<AgentId>,
    pub title: String,
}

impl MemoryKey {
    fn of(memory: &Memory) -> Self {
        Self {
            owner: memory.owner_id(),
            title: memory.title().to_owned(),
        }
    }
}

pub trait MemoryPushRepository {
    /// `None`: the project never chose, and `DEFAULT_BUDGET_BYTES` applies.
    fn inject_budget(&self, project_id: ProjectId) -> Result<Option<usize>, RepositoryError>;
    fn set_inject_budget(
        &self,
        project_id: ProjectId,
        bytes: Option<usize>,
    ) -> Result<(), RepositoryError>;
    /// Each one counts as an injection and as a recall, so the brain shows the notes' real use.
    fn record_injections(
        &self,
        project_id: ProjectId,
        notes: &[MemoryKey],
    ) -> Result<(), RepositoryError>;
    fn mark_stale(&self, project_id: ProjectId, notes: &[MemoryKey])
    -> Result<(), RepositoryError>;
    /// Marks the notes whose `expires_at` has passed.
    fn mark_expired(&self, project_id: ProjectId) -> Result<(), RepositoryError>;
}

/// The paths that a task seems to be about: the ones its text names, and the ones changed.
pub fn paths_of_interest(prompt: &str, changed: &[String]) -> Vec<String> {
    let mut paths: Vec<String> = changed.to_vec();
    for word in prompt
        .split(|character: char| character.is_whitespace() || "()[]<>`\"',;".contains(character))
    {
        let word = word.trim_end_matches(['.', ':']).replace('\\', "/");
        let word = word.strip_prefix("./").unwrap_or(&word);
        if looks_like_a_path(word) && !paths.iter().any(|known| known == word) {
            paths.push(word.to_owned());
        }
    }
    paths.truncate(MAX_PROMPT_PATHS + changed.len());
    paths
}

fn looks_like_a_path(word: &str) -> bool {
    if word.is_empty() || word.contains("://") || word.starts_with('/') {
        return false;
    }
    let name = word.rsplit('/').next().unwrap_or(word);
    let has_extension = name.rsplit_once('.').is_some_and(|(stem, extension)| {
        // "e.g" and "i.e" are not files.
        !stem.is_empty()
            && stem.len() + extension.len() > 2
            && (1..=5).contains(&extension.len())
            && extension.chars().all(|c| c.is_ascii_alphanumeric())
    });
    word.contains('/') || has_extension
}

pub struct Injection {
    pub text: String,
    /// The notes that went in whole.
    pub notes: Vec<MemoryKey>,
}

/// The notes for an agent that starts a task about `paths`: the project's and its own, the ones
/// that are always pushed first, then the ones whose scope reaches the paths, until `budget` bytes.
/// A note that does not fit is named, so that the agent can still ask for it.
pub fn select_injection(
    memories: &[Memory],
    agent: AgentId,
    paths: &[String],
    budget: usize,
) -> Injection {
    let mut candidates: Vec<&Memory> = memories
        .iter()
        .filter(|memory| memory.owner_id().is_none_or(|owner| owner == agent))
        .filter(|memory| !memory.push().stale)
        .filter(|memory| memory.push().always_inject || reaches(memory.push(), paths))
        .collect();
    candidates.sort_by_key(|memory| (!memory.push().always_inject, memory.title().to_lowercase()));

    const HEADER: &str = "Notas do projeto que valem para esta tarefa (já estão aqui, não precisa \
                          chamar recall para lê-las):\n";
    let mut text = String::new();
    let mut notes = Vec::new();
    let mut left = Vec::new();
    let mut used = HEADER.len();
    for memory in candidates {
        let block = format!("\n### {}\n{}\n", memory.title(), memory.body());
        if used + block.len() > budget {
            left.push(memory.title().to_owned());
            continue;
        }
        used += block.len();
        text.push_str(&block);
        notes.push(MemoryKey::of(memory));
    }
    if !left.is_empty() {
        let line = format!(
            "\nTambém valem, mas não couberam (leia com recall): {}.\n",
            left.join(", ")
        );
        if used + line.len() <= budget || notes.is_empty() {
            text.push_str(&line);
        }
    }
    if text.is_empty() {
        return Injection { text, notes };
    }
    Injection {
        text: format!("{HEADER}{text}"),
        notes,
    }
}

fn reaches(push: &MemoryPush, paths: &[String]) -> bool {
    if push.scope_paths.is_empty() || paths.is_empty() {
        return false;
    }
    let Ok(scope) = build_globset(&push.scope_paths) else {
        return false;
    };
    paths.iter().any(|path| scope.is_match(path.as_str()))
}

/// The notes whose files changed since the commit they were written at.
pub fn stale_notes(project_path: &Path, memories: &[Memory]) -> Vec<MemoryKey> {
    let mut by_commit: HashMap<&str, Vec<&Memory>> = HashMap::new();
    for memory in memories.iter().filter(|memory| !memory.push().stale) {
        let push = memory.push();
        if let (Some(sha), false) = (
            push.source_commit_sha.as_deref(),
            push.scope_paths.is_empty(),
        ) {
            by_commit.entry(sha).or_default().push(memory);
        }
    }
    let mut stale = Vec::new();
    for (sha, notes) in by_commit {
        // A commit that is gone (a rewritten history) says nothing: the note is left alone.
        let Some(changed) = changed_since(project_path, sha) else {
            continue;
        };
        stale.extend(
            notes
                .into_iter()
                .filter(|memory| reaches(memory.push(), &changed))
                .map(MemoryKey::of),
        );
    }
    stale
}

/// Files that differ from `sha`, committed or not.
fn changed_since(project_path: &Path, sha: &str) -> Option<Vec<String>> {
    let output = windowless("git")
        .arg("-C")
        .arg(project_path)
        .args(["diff", "--name-only", sha, "--"])
        .output()
        .ok()?;
    output.status.success().then(|| {
        String::from_utf8_lossy(&output.stdout)
            .lines()
            .map(str::to_owned)
            .collect()
    })
}

pub fn current_commit(project_path: &Path) -> Option<String> {
    let output = windowless("git")
        .arg("-C")
        .arg(project_path)
        .args(["rev-parse", "--verify", "HEAD"])
        .output()
        .ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

/// What a new version of a note says about its scope. `None` keeps what the note had.
#[derive(Debug, Default, Clone)]
pub struct ScopeChange {
    pub paths: Option<Vec<String>>,
    pub always_inject: Option<bool>,
}

/// Saves the note. A rewrite is a fresh version, so it is no longer stale and is tied to the commit
/// of now; but it keeps the scope it had unless `change` says another one.
pub fn save_note(
    store: &impl MemoryRepository,
    project_path: &Path,
    memory: Memory,
    change: ScopeChange,
) -> Result<(), RepositoryError> {
    let before = store.find_memory(memory.project_id(), memory.owner_id(), memory.title())?;
    let before = before.as_ref().map(Memory::push);
    let scope_paths = change
        .paths
        .or_else(|| before.map(|push| push.scope_paths.clone()))
        .unwrap_or_default();
    let source_commit_sha = if scope_paths.is_empty() {
        None
    } else {
        current_commit(project_path)
    };
    let push = MemoryPush {
        scope_paths,
        always_inject: change
            .always_inject
            .or_else(|| before.map(|push| push.always_inject))
            .unwrap_or(false),
        source_commit_sha,
        stale: false,
        expires_at: before.and_then(|push| push.expires_at.clone()),
        injected_count: 0,
    };
    store.save_memory(&memory.with_push(push))
}

/// What goes in front of the agent at the start of a task, or nothing. Counts each note it pushes.
pub fn memory_block<S: MemoryRepository + MemoryPushRepository>(
    store: &S,
    project: &Project,
    agent: AgentId,
    prompt: &str,
    changed: &[String],
) -> Result<String, RepositoryError> {
    store.mark_expired(project.id())?;
    let memories = store.memories_of(project.id())?;
    let stale = stale_notes(project.path(), &memories);
    if !stale.is_empty() {
        store.mark_stale(project.id(), &stale)?;
    }
    let memories: Vec<Memory> = memories
        .into_iter()
        .filter(|memory| !stale.contains(&MemoryKey::of(memory)))
        .collect();
    let budget = store
        .inject_budget(project.id())?
        .unwrap_or(DEFAULT_BUDGET_BYTES);
    let paths = paths_of_interest(prompt, changed);
    let injection = select_injection(&memories, agent, &paths, budget);
    if !injection.notes.is_empty() {
        store.record_injections(project.id(), &injection.notes)?;
    }
    Ok(injection.text)
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use super::*;

    fn note(title: &str, body: &str, paths: &[&str], always: bool) -> Memory {
        Memory::new(ProjectId(Uuid::nil()), title, body, None)
            .unwrap()
            .with_push(MemoryPush {
                scope_paths: paths.iter().map(ToString::to_string).collect(),
                always_inject: always,
                ..Default::default()
            })
    }

    fn agent() -> AgentId {
        AgentId(Uuid::from_u128(1))
    }

    fn titles(injection: &Injection) -> Vec<&str> {
        injection
            .notes
            .iter()
            .map(|key| key.title.as_str())
            .collect()
    }

    #[test]
    fn finds_the_paths_a_task_names() {
        let paths = paths_of_interest(
            "Corrija o bug em `src/auth/login.rs`, veja também (./docs/api.md). Veja https://x.dev/a.html e README.md.",
            &["src/main.rs".into()],
        );
        assert_eq!(
            paths,
            [
                "src/main.rs",
                "src/auth/login.rs",
                "docs/api.md",
                "README.md"
            ]
        );
        assert!(paths_of_interest("Faça isso. Obrigado, e.g. agora", &[]).is_empty());
    }

    #[test]
    fn a_note_is_pushed_when_its_scope_reaches_the_files_of_the_task() {
        let memories = [
            note("Auth", "Tokens expiram em 1h.", &["src/auth/**"], false),
            note("Billing", "Valores em centavos.", &["src/billing/"], false),
            note("Sem escopo", "Ninguém empurra.", &[], false),
        ];
        let paths = vec!["src/auth/login.rs".to_owned()];
        let injection = select_injection(&memories, agent(), &paths, 2_000);
        assert_eq!(titles(&injection), ["Auth"]);
        assert!(injection.text.contains("### Auth\nTokens expiram em 1h."));
        assert!(!injection.text.contains("Billing"));

        let folder = vec!["src/billing/invoice.rs".to_owned()];
        assert_eq!(
            titles(&select_injection(&memories, agent(), &folder, 2_000)),
            ["Billing"]
        );
        assert!(
            select_injection(&memories, agent(), &[], 2_000)
                .text
                .is_empty()
        );
    }

    #[test]
    fn the_notes_that_are_always_pushed_come_first_and_the_stale_ones_never() {
        let old = note("Velha", "Não vale mais.", &["src/**"], true);
        let stale_push = MemoryPush {
            stale: true,
            ..old.push().clone()
        };
        let stale = old.with_push(stale_push);
        let memories = [
            note("B escopo", "b", &["src/**"], false),
            note("Regra", "Sempre em português.", &[], true),
            stale,
        ];
        let paths = vec!["src/a.rs".to_owned()];
        let injection = select_injection(&memories, agent(), &paths, 2_000);
        assert_eq!(titles(&injection), ["Regra", "B escopo"]);
    }

    #[test]
    fn the_budget_is_kept_and_what_did_not_fit_is_named() {
        let long = "x".repeat(600);
        let memories = [
            note("A", &long, &["**"], false),
            note("B", &long, &["**"], false),
            note("C", "curta", &["**"], false),
        ];
        let paths = vec!["a.rs".to_owned()];
        let injection = select_injection(&memories, agent(), &paths, 800);
        assert!(injection.text.len() <= 800, "{}", injection.text.len());
        assert_eq!(titles(&injection), ["A", "C"]);
        assert!(
            injection
                .text
                .contains("não couberam (leia com recall): B.")
        );
    }

    #[test]
    fn a_note_of_another_agent_is_not_pushed() {
        let other = AgentId(Uuid::from_u128(2));
        let personal = Memory::personal(ProjectId(Uuid::nil()), other, "Dele", "x").unwrap();
        let personal = personal.with_push(MemoryPush {
            always_inject: true,
            ..Default::default()
        });
        assert!(
            select_injection(&[personal], agent(), &[], 2_000)
                .text
                .is_empty()
        );
    }
}
