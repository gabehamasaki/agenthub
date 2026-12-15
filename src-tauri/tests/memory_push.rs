use agenthub_lib::{
    context::memory_hygiene::{MemoryPushRepository, ScopeChange, memory_block, save_note},
    domain::{
        memory::{Memory, MemoryPush},
        repositories::MemoryRepository,
    },
};

mod common;
use common::{Setup, git, setup};

fn note(setup: &Setup, title: &str, body: &str) -> Memory {
    Memory::new(setup.project.id(), title, body, None).unwrap()
}

fn scoped(paths: &[&str]) -> ScopeChange {
    ScopeChange {
        paths: Some(paths.iter().map(ToString::to_string).collect()),
        always_inject: None,
    }
}

fn write(setup: &Setup, title: &str, body: &str, change: ScopeChange) {
    save_note(
        &setup.db,
        setup.project.path(),
        note(setup, title, body),
        change,
    )
    .unwrap();
}

fn block(setup: &Setup, prompt: &str) -> String {
    memory_block(&setup.db, &setup.project, setup.agent.id(), prompt, &[]).unwrap()
}

fn stored(setup: &Setup, title: &str) -> Memory {
    setup
        .db
        .find_memory(setup.project.id(), None, title)
        .unwrap()
        .unwrap()
}

#[test]
fn a_note_about_a_file_is_handed_over_and_counted_without_the_agent_asking() {
    let setup = setup();
    write(
        &setup,
        "Letras",
        "a.txt guarda a letra.",
        scoped(&["a.txt"]),
    );
    write(&setup, "Outro", "Sobre b.", scoped(&["src/b/**"]));

    let text = block(&setup, "Conserte o a.txt");
    assert!(text.contains("### Letras\na.txt guarda a letra."), "{text}");
    assert!(!text.contains("Outro"));
    block(&setup, "De novo, no a.txt");

    let letras = stored(&setup, "Letras");
    // Each push counts as a recall and as an injection, so the two can be told apart.
    assert_eq!(
        (letras.usage().recall_count, letras.push().injected_count),
        (2, 2)
    );
    assert!(letras.usage().last_recalled_at.is_some());
    assert_eq!(stored(&setup, "Outro").usage().recall_count, 0);
    assert_eq!(block(&setup, "Nada a ver"), "");
}

#[test]
fn a_change_in_the_files_of_the_scope_makes_the_note_stale_until_it_is_written_again() {
    let setup = setup();
    let path = setup.project.path();
    write(&setup, "Letras", "uma letra", scoped(&["a.txt"]));
    let first_commit = stored(&setup, "Letras")
        .push()
        .source_commit_sha
        .clone()
        .unwrap();
    assert_eq!(first_commit, git(path, &["rev-parse", "HEAD"]));
    assert!(block(&setup, "veja a.txt").contains("uma letra"));

    // A file outside the scope changes: the note still holds.
    std::fs::write(path.join("other.txt"), "x").unwrap();
    git(path, &["add", "other.txt"]);
    git(path, &["commit", "--quiet", "-m", "other"]);
    assert!(block(&setup, "veja a.txt").contains("uma letra"));

    // A file of the scope changes, even without a commit.
    std::fs::write(path.join("a.txt"), "changed").unwrap();
    assert_eq!(block(&setup, "veja a.txt"), "");
    assert!(stored(&setup, "Letras").push().stale);
    // It is not handed over again, and the count did not move.
    assert_eq!(stored(&setup, "Letras").push().injected_count, 2);

    // Written again, it is fresh: tied to the new commit, and it keeps its scope.
    git(path, &["commit", "--quiet", "-am", "change a"]);
    write(&setup, "Letras", "a letra mudou", ScopeChange::default());
    let rewritten = stored(&setup, "Letras");
    assert!(!rewritten.push().stale);
    assert_eq!(rewritten.push().scope_paths, ["a.txt"]);
    assert_ne!(
        rewritten.push().source_commit_sha.as_deref(),
        Some(first_commit.as_str())
    );
    assert!(block(&setup, "veja a.txt").contains("a letra mudou"));
}

#[test]
fn a_note_that_expired_is_not_handed_over() {
    let setup = setup();
    let live = note(&setup, "Prazo", "vale até ontem").with_push(MemoryPush {
        always_inject: true,
        expires_at: Some("2000-01-01T00:00:00.000Z".into()),
        ..Default::default()
    });
    setup.db.save_memory(&live).unwrap();
    assert_eq!(block(&setup, "qualquer coisa"), "");
    assert!(stored(&setup, "Prazo").push().stale);
}

#[test]
fn the_notes_that_are_always_handed_over_respect_the_budget_of_the_project() {
    let setup = setup();
    let always = ScopeChange {
        paths: None,
        always_inject: Some(true),
    };
    write(&setup, "Regra A", &"a".repeat(500), always.clone());
    write(&setup, "Regra B", &"b".repeat(500), always);

    let default = block(&setup, "tarefa");
    assert!(default.contains("Regra A") && default.contains("Regra B"));

    setup
        .db
        .set_inject_budget(setup.project.id(), Some(700))
        .unwrap();
    let tight = block(&setup, "tarefa");
    assert!(tight.len() <= 700, "{}", tight.len());
    assert!(tight.contains("Regra A") && !tight.contains(&"b".repeat(500)));
    assert!(tight.contains("não couberam (leia com recall): Regra B."));
    assert_eq!(
        setup.db.inject_budget(setup.project.id()).unwrap(),
        Some(700)
    );
}

#[test]
fn a_personal_note_of_another_agent_stays_with_them() {
    let setup = setup();
    let other =
        Memory::personal(setup.project.id(), setup.agent.id(), "Minha", "meu jeito").unwrap();
    save_note(
        &setup.db,
        setup.project.path(),
        other,
        ScopeChange {
            paths: None,
            always_inject: Some(true),
        },
    )
    .unwrap();
    assert!(block(&setup, "tarefa").contains("meu jeito"));
    let stranger = agenthub_lib::domain::agent::AgentId(uuid::Uuid::new_v4());
    let text = memory_block(&setup.db, &setup.project, stranger, "tarefa", &[]).unwrap();
    assert_eq!(text, "");
}
