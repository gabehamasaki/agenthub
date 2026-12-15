use agenthub_lib::{
    application::{
        create_project::create_project,
        review_comments::{
            CommentDraft, ReviewError, add_review_comment, delete_review_comment,
            resolve_review_comment, reword_review_comment,
        },
        team_choice::TeamChoice,
    },
    domain::{
        project::{Project, ProjectId},
        repositories::ReviewRepository,
        review_comment::{DiffSide, ReviewCommentError},
    },
    infrastructure::sqlite::SqliteDatabase,
};
use tempfile::TempDir;
use uuid::Uuid;

fn setup() -> (TempDir, SqliteDatabase, Project) {
    let directory = tempfile::tempdir().unwrap();
    let db = SqliteDatabase::open(&directory.path().join("agenthub.db")).unwrap();
    let path = directory.path().join("app");
    std::fs::create_dir(&path).unwrap();
    let team = TeamChoice::New { name: "App".into() };
    let project = create_project(&db, &db, "App", path, team).unwrap();
    (directory, db, project)
}

fn draft(path: &str, line: u32, body: &str) -> CommentDraft {
    CommentDraft {
        path: path.into(),
        side: DiffSide::New,
        first_line: line,
        last_line: line,
        quoted: "let x = 1;".into(),
        body: body.into(),
    }
}

#[test]
fn lists_the_comments_of_a_project_by_file_and_line() {
    let (_directory, db, project) = setup();
    add_review_comment(&db, project.id(), draft("b.rs", 1, "third")).unwrap();
    add_review_comment(&db, project.id(), draft("a.rs", 9, "second")).unwrap();
    add_review_comment(&db, project.id(), draft("a.rs", 2, "first")).unwrap();

    let bodies: Vec<_> = db
        .review_comments_of(project.id())
        .unwrap()
        .iter()
        .map(|comment| comment.body().to_owned())
        .collect();

    assert_eq!(bodies, ["first", "second", "third"]);
}

#[test]
fn rewords_resolves_and_deletes_a_comment() {
    let (_directory, db, project) = setup();
    let comment = add_review_comment(&db, project.id(), draft("a.rs", 1, "why?")).unwrap();

    let reworded = reword_review_comment(&db, comment.id(), "why this?").unwrap();
    let resolved = resolve_review_comment(&db, comment.id(), true).unwrap();
    assert_eq!(reworded.body(), "why this?");
    assert!(resolved.is_resolved());
    assert!(db.review_comments_of(project.id()).unwrap()[0].is_resolved());

    delete_review_comment(&db, comment.id()).unwrap();
    assert!(db.review_comments_of(project.id()).unwrap().is_empty());
    assert!(matches!(
        delete_review_comment(&db, comment.id()),
        Err(ReviewError::NotFound)
    ));
}

#[test]
fn refuses_a_blank_comment_and_an_unknown_project() {
    let (_directory, db, project) = setup();

    let blank = add_review_comment(&db, project.id(), draft("a.rs", 1, "  "));
    let unknown = add_review_comment(&db, ProjectId(Uuid::new_v4()), draft("a.rs", 1, "hi"));

    assert!(matches!(
        blank,
        Err(ReviewError::Invalid(ReviewCommentError::BlankBody))
    ));
    assert!(matches!(unknown, Err(ReviewError::ProjectNotFound)));
}
