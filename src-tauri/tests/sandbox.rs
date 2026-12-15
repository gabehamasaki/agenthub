use agenthub_lib::orchestration::sandbox::{SandboxPolicy, SandboxRepository};

mod common;
use common::setup;

#[test]
fn a_project_starts_with_the_default_rules_and_keeps_the_ones_it_saves() {
    let setup = setup();
    let id = setup.project.id();
    assert_eq!(
        setup.db.denied_commands(id).unwrap(),
        SandboxPolicy::default()
    );

    setup
        .db
        .set_denied_commands(id, &["terraform apply".into()])
        .unwrap();
    let policy = setup.db.denied_commands(id).unwrap();
    assert_eq!(policy.rules(), ["terraform apply"]);
    assert!(policy.denied_by("git push --force").is_none());

    // An empty list is a choice too: nothing is denied.
    setup.db.set_denied_commands(id, &[]).unwrap();
    assert!(setup.db.denied_commands(id).unwrap().rules().is_empty());
}

#[test]
fn a_card_keeps_its_effort_cap() {
    let setup = setup();
    let card = setup.item.id();
    assert_eq!(setup.db.max_effort(card).unwrap(), None);
    setup.db.set_max_effort(card, Some("medium")).unwrap();
    assert_eq!(
        setup.db.max_effort(card).unwrap().as_deref(),
        Some("medium")
    );
    setup.db.set_max_effort(card, None).unwrap();
    assert_eq!(setup.db.max_effort(card).unwrap(), None);
}
