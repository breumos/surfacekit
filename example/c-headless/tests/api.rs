use laravel::testing::prelude::*;

const FRONTEND: &str = "http://localhost:4321";

fn create() -> Application {
    c_headless::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([("DATABASE_URL", "sqlite::memory:"), ("SURFACE_FRONTEND_URL", FRONTEND)])
        .refresh_database()
        .create()
}

#[laravel::test(app = create)]
async fn drafts_need_a_preview_token_from_the_admin(app: Application) {
    let editor = json!({ "surface": { "editor": true } });
    app.command("surface:seed").await.assert_successful();
    app.patch("/admin/entries/posts/hello")
        .with_session(editor.clone())
        .json(json!({ "title": "Draft title" }))
        .await
        .assert_ok();

    let post = "/api/content/posts/hello";
    app.get(post).await.assert_ok().assert_json_path("data.title", "Hello from a typed collection");
    app.get(post).header("x-surface-preview", "made-up").await.assert_forbidden();

    let html = app.get("/admin/entries/pages/home").with_session(editor).await.text();
    let (_, rest) = html.split_once(&format!("src=\"{FRONTEND}/?preview=")).expect("the frame shows the frontend");
    let token = rest.split('"').next().unwrap().replace("%2B", "+");

    app.get(post).header("x-surface-preview", &token).await.assert_json_path("data.title", "Draft title");

    app.travel(2.hours());
    app.get(post).header("x-surface-preview", &token).await.assert_forbidden();
}

/// The frontend is checked against this file, so it must match the components.
#[laravel::test(app = create)]
async fn the_committed_types_match_the_components(app: Application) -> laravel::Result<()> {
    let path = std::env::temp_dir().join(format!("surface-{}.ts", std::process::id()));
    app.command(&format!("surface:types {}", path.display())).await.assert_successful();
    let types = std::fs::read_to_string(&path)?;
    std::fs::remove_file(path)?;

    let committed = concat!(env!("CARGO_MANIFEST_DIR"), "/web/src/surface.d.ts");
    assert_eq!(std::fs::read_to_string(committed)?, types, "run `surface:types web/src/surface.d.ts`");
    Ok(())
}
