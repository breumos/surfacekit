//! Both stores make the same promises, so the same test runs against each.

use laravel::testing::prelude::*;
use surfacekit::store::{Conflict, DbStore, Entry, FileStore, Stage, Store};
use surfacekit::{Registry, SurfaceProvider};

fn create() -> Application {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_env("DATABASE_URL", "sqlite::memory:")
        .with_providers(|providers| {
            providers.add(SurfaceProvider::new(Registry::default, || DbStore));
        })
        .refresh_database()
        .create()
}

fn entry(title: &str, revision: i64) -> Entry {
    Entry { collection: "posts".into(), slug: "one".into(), data: json!({ "title": title }), revision }
}

async fn keeps_its_promises(store: &dyn Store) -> laravel::Result<()> {
    store.save(&entry("first", 0)).await?;
    assert!(store.find("posts", "one", Stage::Published).await?.is_none());
    assert!(store.list("posts", Stage::Published).await?.is_empty());

    store.publish("posts", "one").await?;
    let first = store.find("posts", "one", Stage::Draft).await?.expect("the entry exists");
    store.save(&entry("second", first.revision)).await?;

    // A second editor who started from the same revision, or from none, doesn't overwrite it...
    for stale in [first.revision, 0] {
        let error = store.save(&entry("third", stale)).await.expect_err("the save is stale");
        assert!(error.downcast_ref::<Conflict>().is_some());
    }

    let title = async |stage| store.find("posts", "one", stage).await.map(|entry| entry.unwrap().data["title"].clone());
    assert_eq!(title(Stage::Published).await?, "first");
    assert_eq!(title(Stage::Draft).await?, "second");

    store.publish("posts", "one").await?;
    assert_eq!(title(Stage::Published).await?, "second");
    assert_eq!(store.list("posts", Stage::Draft).await?.len(), 1);

    Ok(())
}

#[laravel::test(app = create)]
async fn the_database_store_keeps_its_promises(_app: Application) -> laravel::Result<()> {
    keeps_its_promises(&DbStore).await
}

#[laravel::test]
async fn the_file_store_keeps_its_promises() -> laravel::Result<()> {
    let directory = tempfile::tempdir()?;

    keeps_its_promises(&FileStore::new(directory.path())).await
}

#[laravel::test]
async fn the_file_store_never_leaves_its_directory() -> laravel::Result<()> {
    let directory = tempfile::tempdir()?;
    std::fs::write(directory.path().join("secret.json"), r#"{ "revision": 1, "data": {} }"#)?;
    let store = FileStore::new(directory.path().join("content"));

    for (collection, slug) in [("..", "secret"), ("posts", "../../secret"), ("posts", "/etc/passwd")] {
        assert!(store.find(collection, slug, Stage::Published).await.is_err());
    }

    Ok(())
}
