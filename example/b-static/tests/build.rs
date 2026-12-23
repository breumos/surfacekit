use std::fs;
use std::path::Path;

use laravel::testing::prelude::*;
use serde_json::Value;

fn app(content: &Path) -> Application {
    b_static::configure(content).for_testing(env!("CARGO_MANIFEST_DIR")).create()
}

#[laravel::test]
async fn the_build_writes_published_pages_and_no_drafts() -> laravel::Result<()> {
    let directory = tempfile::tempdir()?;
    let (content, out) = (directory.path().join("content"), directory.path().join("dist"));
    let build = format!("surface:build --out {}", out.display());
    let app = app(&content);

    app.command("surface:seed").await.assert_successful();
    app.patch("/admin/entries/posts/hello")
        .with_session(json!({ "surface": { "editor": true } }))
        .json(json!({ "title": "Not yet" }))
        .await
        .assert_ok();
    app.command(&build).await.assert_successful();

    let home = fs::read_to_string(out.join("index.html"))?;
    assert!(home.contains("Pages your editors can click on"));
    assert!(!home.contains("data-sk-") && !home.contains("bridge.js"));
    assert!(!home.contains("Not yet"));

    // The visitor's page is the same bytes whether it's served or built...
    assert_eq!(home, app.get("/").await.text());

    app.post("/admin/entries/posts/hello/publish")
        .with_session(json!({ "surface": { "editor": true } }))
        .json(json!({}))
        .await
        .assert_ok();
    app.command(&build).await.assert_successful();
    assert!(fs::read_to_string(out.join("posts/hello/index.html"))?.contains("Not yet"));

    Ok(())
}

#[laravel::test]
async fn content_that_does_not_fit_the_code_fails_the_build() -> laravel::Result<()> {
    let directory = tempfile::tempdir()?;
    let (content, out) = (directory.path().join("content"), directory.path().join("dist"));
    let build = format!("surface:build --out {}", out.display());
    let app = app(&content);

    app.command("surface:seed").await.assert_successful();
    app.command(&build).await.assert_successful();

    let path = content.join("pages/home.json");
    let mut home: Value = serde_json::from_slice(&fs::read(&path)?)?;
    home["data"]["blocks"][0]["settings"]["tone"] = json!("neon");
    fs::write(&path, home.to_string())?;

    app.command(&build).await.assert_failed();
    assert!(out.join("index.html").exists(), "the last good build stays");

    Ok(())
}

#[laravel::test]
async fn the_build_never_empties_a_directory_it_did_not_make() -> laravel::Result<()> {
    let directory = tempfile::tempdir()?;
    let precious = directory.path().join("precious.txt");
    fs::write(&precious, "keep me")?;

    app(&directory.path().join("content"))
        .command(&format!("surface:build --out {}", directory.path().display()))
        .await
        .assert_failed();
    assert!(precious.exists());

    Ok(())
}
