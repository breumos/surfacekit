use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::Value;

fn create() -> Application {
    a_native::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([("DATABASE_URL", "sqlite::memory:"), ("SURFACE_PASSWORD", "secret")])
        .refresh_database()
        .create()
}

fn editor() -> Value {
    json!({ "surface": { "editor": true } })
}

/// The ID of the first block on the page, as the editor sees it.
async fn first_block(app: &Application) -> String {
    let html = app.get("/?edit=true").with_session(editor()).await.text();
    let (_, rest) = html.split_once("data-sk-block=\"").expect("the page has a block");

    rest.split('"').next().unwrap().to_owned()
}

async fn patch_first_block(app: &Application, changes: Value) -> TestResponse {
    let id = first_block(app).await;

    app.patch(format!("/admin/blocks/home/{id}")).with_session(editor()).json(changes).await
}

#[laravel::test(app = create)]
async fn visitors_get_published_html_without_editor_markup(app: Application) {
    app.command("surface:seed").await.assert_successful();

    // Asking for the editor's view isn't enough to get it...
    for url in ["/", "/?edit=true"] {
        app.get(url)
            .await
            .assert_ok()
            .assert_see("Pages your editors can click on")
            .assert_see("Hello from a typed collection")
            .assert_dont_see_html("data-sk-")
            .assert_dont_see_html("bridge.js");
    }
}

#[laravel::test(app = create)]
async fn a_page_loads_only_the_islands_it_uses(app: Application) {
    app.command("surface:seed").await.assert_successful();

    app.get("/").await.assert_see_html("customElements.define(\"copy-button\"");
    app.get("/posts/hello").await.assert_ok().assert_dont_see_html("<script");
}

#[laravel::test(app = create)]
async fn an_edit_stays_a_draft_until_it_is_published(app: Application) {
    app.command("surface:seed").await.assert_successful();

    let response = patch_first_block(&app, json!({ "heading": "Changed <b>on</b> the page" })).await;
    response.assert_ok();
    assert!(response.json()["html"].as_str().unwrap().contains("Changed &lt;b&gt;on&lt;/b&gt; the page"));

    app.get("/?edit=true").with_session(editor()).await.assert_see_html("Changed &lt;b&gt;");
    app.get("/").await.assert_dont_see_html("Changed");

    app.post("/admin/entries/pages/home/publish").with_session(editor()).json(json!({})).await.assert_ok();
    app.get("/").await.assert_see_html("Changed &lt;b&gt;");
}

#[laravel::test(app = create)]
async fn settings_must_fit_their_rust_type(app: Application) {
    app.command("surface:seed").await.assert_successful();

    for (setting, value) in [
        ("tone", json!("neon")),
        ("show_button", json!("yes")),
        ("button_link", json!("javascript:alert(1)")),
        ("missing", json!("value")),
    ] {
        patch_first_block(&app, json!({ setting: value })).await.assert_status(422);
    }
}

#[laravel::test(app = create)]
async fn blocks_can_be_added_moved_and_removed(app: Application) {
    app.command("surface:seed").await.assert_successful();

    let added = app.post("/admin/blocks/home").with_session(editor()).json(json!({ "kind": "text" })).await;
    let id = added.json()["id"].as_str().unwrap().to_owned();
    assert_ne!(first_block(&app).await, id);

    let url = format!("/admin/blocks/home/{id}");
    app.post(format!("{url}/move")).with_session(editor()).json(json!({ "by": -10 })).await.assert_ok();
    assert_eq!(first_block(&app).await, id);

    app.delete(&url).with_session(editor()).json(json!({})).await.assert_ok();
    assert_ne!(first_block(&app).await, id);
}

#[laravel::test(app = create)]
async fn the_admin_is_closed_to_visitors(app: Application) {
    app.command("surface:seed").await.assert_successful();

    app.get("/admin").await.assert_redirect_to("/admin/login");
    app.get("/admin/entries/pages/home").await.assert_redirect_to("/admin/login");
    app.patch("/admin/entries/posts/hello").json(json!({ "title": "Mine" })).await.assert_status(401);

    let wrong = app.post("/admin/login").form([("password", "guess")]).await;
    app.get("/admin").with_cookies_from(&wrong).await.assert_redirect_to("/admin/login");

    let right = app.post("/admin/login").form([("password", "secret")]).await;
    app.get("/admin").with_cookies_from(&right).await.assert_ok().assert_see("Hello from a typed collection");
}

#[laravel::test(app = create)]
async fn nobody_can_log_in_when_no_password_is_set(_app: Application) {
    let app = a_native::configure().for_testing(env!("CARGO_MANIFEST_DIR")).with_env("SURFACE_PASSWORD", "").create();

    let response = app.post("/admin/login").form([("password", "")]).await;
    app.get("/admin").with_cookies_from(&response).await.assert_redirect_to("/admin/login");
}

#[laravel::test(app = create)]
async fn entries_are_created_in_the_admin(app: Application) {
    app.post("/admin/entries/posts")
        .with_session(editor())
        .form([("slug", "second")])
        .await
        .assert_redirect_to("/admin/entries/posts/second");
    app.patch("/admin/entries/posts/second")
        .with_session(editor())
        .json(json!({ "title": "Second post" }))
        .await
        .assert_ok();

    app.get("/admin/entries/posts/second").with_session(editor()).await.assert_see_html("value=\"Second post\"");
    app.get("/posts/second").await.assert_not_found();
}
