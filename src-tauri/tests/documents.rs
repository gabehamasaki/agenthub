use std::{fs, path::Path};

use agenthub_lib::{
    application::{
        create_project::create_project,
        documents::{DocumentError, find_files, list_documents, read_document},
        team_choice::TeamChoice,
    },
    domain::project::ProjectId,
    infrastructure::sqlite::SqliteDatabase,
};
use tempfile::TempDir;

struct Setup {
    directory: TempDir,
    database: SqliteDatabase,
    project_id: ProjectId,
}

impl Setup {
    fn new() -> Self {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path().join("shop");
        fs::create_dir_all(root.join("docs")).unwrap();
        let database = SqliteDatabase::open(&directory.path().join("test.db")).unwrap();
        let team = TeamChoice::New {
            name: "Shop".into(),
        };
        let project = create_project(&database, &database, "Shop", root, team).unwrap();
        Self {
            project_id: project.id(),
            directory,
            database,
        }
    }

    fn write(&self, path: &str, content: &str) {
        fs::write(self.directory.path().join(path), content).unwrap();
    }

    fn read(&self, path: &str) -> Result<String, DocumentError> {
        read_document(&self.database, self.project_id, Path::new(path))
    }
}

#[test]
fn lists_and_reads_the_markdown_of_the_project() {
    let setup = Setup::new();
    setup.write("shop/docs/coupons.MD", "# Cupons");
    setup.write("shop/README.md", "# Loja");
    setup.write("shop/main.rs", "fn main() {}");

    let documents = list_documents(&setup.database, setup.project_id).unwrap();
    assert_eq!(documents, ["README.md", "docs/coupons.MD"]);
    assert_eq!(setup.read("docs/../README.md").unwrap(), "# Loja");
    assert!(matches!(
        setup.read("gone.md"),
        Err(DocumentError::NotFound)
    ));
}

/// Windows needs special rights to create links.
#[cfg(unix)]
#[test]
fn reads_nothing_else() {
    use std::os::unix::fs::symlink;

    let setup = Setup::new();
    setup.write("secret.md", "secret");
    setup.write("shop/.env", "secret");
    setup.write("shop/huge.md", &"a".repeat(1024 * 1024 + 1));
    let root = setup.directory.path().join("shop");
    symlink("../secret.md", root.join("link.md")).unwrap();
    symlink(".env", root.join("env.md")).unwrap();
    fs::create_dir(root.join("folder.md")).unwrap();

    let absolute = setup.directory.path().join("secret.md");
    for path in [
        "../secret.md",
        absolute.to_str().unwrap(),
        "link.md",
        "env.md",
        ".env",
        "folder.md",
    ] {
        assert!(
            matches!(setup.read(path), Err(DocumentError::NotAllowed)),
            "{path} was read"
        );
    }
    assert!(matches!(
        setup.read("huge.md"),
        Err(DocumentError::TooLarge)
    ));
}

#[test]
fn finds_any_file_by_part_of_its_path() {
    let setup = Setup::new();
    fs::create_dir_all(setup.directory.path().join("shop/src/cart")).unwrap();
    for path in [
        "shop/src/cart/total.ts",
        "shop/src/Cart.tsx",
        "shop/package.json",
        "shop/docs/cart.md",
    ] {
        setup.write(path, "");
    }
    let found = find_files(&setup.database, setup.project_id, "CART").unwrap();
    assert_eq!(found, ["docs/cart.md", "src/Cart.tsx", "src/cart/total.ts"]);
    let all = find_files(&setup.database, setup.project_id, "").unwrap();
    assert_eq!(all.len(), 4);
}
