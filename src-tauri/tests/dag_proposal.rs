use agenthub_lib::{
    application::{
        dag_proposal::{
            DagError, DagNode, DagProposal, DagProposalRepository, approve_dag, materialize_dag,
        },
        playbooks,
    },
    domain::repositories::WorkItemRepository,
    orchestration::{
        dependency_graph::{DependencyGraph, DependencyRepository},
        workflow_engine::{AutonomyMode, WorkflowSettings},
    },
};

mod common;
use common::setup;

fn node(key: &str, depends_on: &[&str]) -> DagNode {
    DagNode {
        key: key.into(),
        kind: "task".into(),
        title: format!("Card {key}"),
        description: String::new(),
        assignee_id: None,
        depends_on: depends_on.iter().map(|key| (*key).to_owned()).collect(),
        autonomy: None,
    }
}

#[test]
fn approving_creates_the_cards_the_waits_and_the_autonomy_and_closes_the_proposal() {
    let setup = setup();
    let project = setup.project.id();
    let mut second = node("b", &["a"]);
    second.autonomy = Some("autonomous".into());
    let proposal = DagProposal {
        nodes: vec![node("a", &[]), second],
    };
    setup
        .db
        .save_dag_proposal(project, Some(&proposal))
        .unwrap();

    let items = approve_dag(&setup.db, project, None, &proposal).unwrap();

    assert_eq!(items.len(), 2);
    assert_eq!(setup.db.dag_proposal_of(project).unwrap(), None);
    let edges = setup.db.dependencies_of_project(project).unwrap();
    assert_eq!(edges.len(), 1);
    assert_eq!(edges[0].item, items[1].id());
    assert_eq!(edges[0].depends_on, items[0].id());
    assert!(
        DependencyGraph::new(&edges)
            .check_new(agenthub_lib::orchestration::dependency_graph::Dependency {
                item: items[0].id(),
                depends_on: items[1].id(),
            })
            .is_err()
    );
    assert_eq!(
        setup.db.autonomy_of(items[1].id()).unwrap(),
        AutonomyMode::Autonomous
    );
    assert_eq!(
        setup.db.autonomy_of(items[0].id()).unwrap(),
        AutonomyMode::Supervised
    );
}

#[test]
fn an_invalid_graph_creates_no_card() {
    let setup = setup();
    let project = setup.project.id();
    let before = setup.db.work_items_of(project).unwrap().len();
    let cyclic = DagProposal {
        nodes: vec![node("a", &["b"]), node("b", &["a"])],
    };
    let error = approve_dag(&setup.db, project, None, &cyclic).unwrap_err();
    assert!(matches!(error, DagError::Cycle(_)));
    assert_eq!(setup.db.work_items_of(project).unwrap().len(), before);
}

#[test]
fn a_playbook_creates_its_chain_of_cards_marked_with_its_name() {
    let setup = setup();
    let project = setup.project.id();
    let playbook = playbooks::find("bugfix").unwrap();
    let proposal = playbook.instantiate("login quebra");

    let items = materialize_dag(&setup.db, project, None, &proposal, Some(playbook.id)).unwrap();

    assert_eq!(items.len(), 3);
    assert_eq!(
        setup.db.playbook_of(items[0].id()).unwrap().as_deref(),
        Some("bugfix")
    );
    assert!(items[0].title().contains("login quebra"));
    assert_eq!(setup.db.dependencies_of_project(project).unwrap().len(), 2);
}

#[test]
fn running_a_playbook_keeps_the_open_proposal_of_the_ceo() {
    let setup = setup();
    let project = setup.project.id();
    let open = DagProposal {
        nodes: vec![node("a", &[])],
    };
    setup.db.save_dag_proposal(project, Some(&open)).unwrap();
    let playbook = playbooks::find("bugfix").unwrap();

    materialize_dag(
        &setup.db,
        project,
        None,
        &playbook.instantiate("x"),
        Some(playbook.id),
    )
    .unwrap();

    assert_eq!(setup.db.dag_proposal_of(project).unwrap(), Some(open));
}

#[test]
fn a_repeated_dependency_is_rejected_and_creates_no_card() {
    let setup = setup();
    let project = setup.project.id();
    let before = setup.db.work_items_of(project).unwrap().len();
    let repeated = DagProposal {
        nodes: vec![node("a", &[]), node("b", &["a", "a"])],
    };

    let error = approve_dag(&setup.db, project, None, &repeated).unwrap_err();

    assert!(matches!(error, DagError::DuplicateDependency { .. }));
    assert_eq!(setup.db.work_items_of(project).unwrap().len(), before);
}

#[test]
fn an_unknown_assignee_creates_no_card() {
    let setup = setup();
    let project = setup.project.id();
    let before = setup.db.work_items_of(project).unwrap().len();
    let mut second = node("b", &[]);
    second.assignee_id = Some(uuid::Uuid::new_v4());
    let proposal = DagProposal {
        nodes: vec![node("a", &[]), second],
    };

    assert!(approve_dag(&setup.db, project, None, &proposal).is_err());
    assert_eq!(setup.db.work_items_of(project).unwrap().len(), before);
}
