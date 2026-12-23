//! The admin and the endpoints that the on-page editor calls.

use laravel::http::middleware::Throttle;
use laravel::http::{Next, Response, middleware};
use laravel::prelude::*;
use laravel::view::Html;
use maud::{DOCTYPE, Html as Markup, html};
use serde_json::{Map, Value, json};
use subtle::ConstantTimeEq;

use crate::headless::preview_token;
use crate::registry::{Block, Collection, Page};
use crate::schema::{Control, Field};
use crate::store::{Entry, Stage, is_slug};
use crate::{Mode, Surface};

const EDITOR: &str = "surface.editor";

pub(crate) fn is_editor(session: &Session) -> bool {
    session.get(EDITOR).unwrap_or(false)
}

#[middleware]
async fn editors_only(session: Session, request: Request, next: Next) -> laravel::Result<Response> {
    if is_editor(&session) {
        return Ok(next.run(request).await);
    }

    if request.wants_json() { Err(laravel::abort(401)) } else { Ok(Redirect::to("/admin/login").into_response()) }
}

pub(crate) fn routes(route: &mut Router) {
    route.get("/admin/login", login_form);
    route.post("/admin/login", login).middleware(Throttle::per_minute(5).bucket("surface-login"));

    route.middleware(editors_only).group(|route| {
        route.post("/admin/logout", logout);
        route.get("/admin", index);
        route.post("/admin/entries/{collection}", create);
        route.get("/admin/entries/{collection}/{slug}", edit);
        route.patch("/admin/entries/{collection}/{slug}", update);
        route.post("/admin/entries/{collection}/{slug}/publish", publish);

        route.post("/admin/blocks/{page}", add_block);
        route.get("/admin/blocks/{page}/{id}", block_settings);
        route.patch("/admin/blocks/{page}/{id}", update_block);
        route.post("/admin/blocks/{page}/{id}/move", move_block);
        route.delete("/admin/blocks/{page}/{id}", remove_block);
    });
}

// Logging in...

async fn login_form(session: Session) -> Html {
    layout(
        "Log in",
        &session,
        &html! {
            form.panel.narrow method="post" action="/admin/login" {
                (csrf(&session))
                h1 { "Log in" }
                @if let Some(error) = session.get::<String>("error") { p.error role="alert" { (error) } }
                label { "Password" input type="password" name="password" required autocomplete="current-password"; }
                button { "Log in" }
            }
        },
    )
}

#[laravel::input]
struct Credentials {
    password: String,
}

/// A prototype's login: one shared password. A real package would use the application's users.
async fn login(surface: Inject<Surface>, session: Session, request: Request) -> laravel::Result<Redirect> {
    let Credentials { password } = request.parse()?;
    let expected = surface.config.password.as_deref().unwrap_or_default();

    if expected.is_empty() || !bool::from(expected.as_bytes().ct_eq(password.as_bytes())) {
        return Ok(Redirect::to("/admin/login").with("error", "That password is wrong."));
    }

    session.regenerate()?;
    session.put(EDITOR, true);
    Ok(Redirect::to("/admin"))
}

async fn logout(session: Session) -> laravel::Result<Redirect> {
    session.invalidate()?;
    Ok(Redirect::to("/admin/login"))
}

// Entries...

async fn index(surface: Inject<Surface>, session: Session) -> laravel::Result<Html> {
    let mut collections = Vec::new();
    for collection in &surface.registry.collections {
        collections.push((collection, surface.store.list(collection.slug, Stage::Draft).await?));
    }

    Ok(layout(
        "Content",
        &session,
        &html! {
            @for (collection, entries) in collections {
                section.panel {
                    h2 { (collection.label) }
                    ul.entries {
                        @for entry in entries {
                            li { a href=(format!("/admin/entries/{}/{}", collection.slug, entry.slug)) {
                                (entry.data["title"].as_str().filter(|title| !title.is_empty()).unwrap_or(&entry.slug))
                                small { (entry.slug) }
                            } }
                        }
                    }
                    form.inline method="post" action=(format!("/admin/entries/{}", collection.slug)) {
                        (csrf(&session))
                        input name="slug" required pattern="[a-z0-9\\-]+" placeholder="new-slug" aria-label=(format!("Slug of the new entry in {}", collection.label));
                        button { "Create" }
                    }
                }
            }
        },
    ))
}

#[laravel::input]
struct NewEntry {
    slug: String,
}

async fn create(
    surface: Inject<Surface>,
    Params(collection): Params<String>,
    request: Request,
) -> laravel::Result<Redirect> {
    let NewEntry { slug } = request.parse()?;
    let definition = surface.registry.find_collection(&collection).or_abort(404)?;

    if !is_slug(&slug) {
        return Err(laravel::abort_with(422, "a slug has lowercase letters, digits and dashes"));
    }

    let data = (definition.schema.default)();
    let entry = Entry { collection, slug, data, revision: 0 };
    surface.store.save(&entry).await?;

    Ok(Redirect::to(format!("/admin/entries/{}/{}", entry.collection, entry.slug)))
}

async fn edit(
    surface: Inject<Surface>,
    session: Session,
    Params((collection, slug)): Params<(String, String)>,
) -> laravel::Result<Html> {
    let definition = surface.registry.find_collection(&collection).or_abort(404)?;
    let entry = surface.store.find(&collection, &slug, Stage::Draft).await?.or_abort(404)?;
    let url = format!("/admin/entries/{collection}/{slug}");
    let form = settings_form(&url, &(definition.schema.fields)(), &entry.data);
    let publish = html! {
        div.bar { button type="button" data-publish=(format!("{url}/publish")) { "Publish" } output #status {} }
    };

    if collection != Page::SLUG {
        return Ok(layout(
            &slug,
            &session,
            &html! {
                div.panel { h1 { (slug) } (publish) (form) }
                script src="/vendor/surface/editor.js" defer {}
            },
        ));
    }

    let page: Page = serde_json::from_value(entry.data)?;
    let path = if slug == "home" { "/".to_owned() } else { format!("/{slug}") };
    // A frontend of its own renders the page, so the frame shows that instead...
    let frame = match &surface.config.frontend_url {
        Some(origin) => format!("{}{path}?preview={}", origin.trim_end_matches('/'), preview_token()?),
        None => format!("{path}?edit=true"),
    };

    Ok(layout(
        &slug,
        &session,
        &html! {
            div.editor {
                aside {
                    (publish)
                    details { summary { "Page settings" } (form) }
                    h2 { "Blocks" }
                    ol #blocks {
                        @for block in &page.blocks {
                            li { button type="button" data-select=(block.id) {
                                (surface.registry.find_component(&block.kind).map_or(block.kind.as_str(), |component| component.label))
                            } }
                        }
                    }
                    div.add {
                        @for component in &surface.registry.components {
                            button type="button" data-add=(component.kind) { "+ " (component.label) }
                        }
                    }
                    div #settings aria-live="polite" {}
                }
                iframe #page title="The page you're editing" src=(frame) data-blocks=(format!("/admin/blocks/{slug}")) {}
            }
            script src="/vendor/surface/editor.js" defer {}
        },
    ))
}

async fn update(
    surface: Inject<Surface>,
    Params((collection, slug)): Params<(String, String)>,
    Json(changes): Json<Map<String, Value>>,
) -> laravel::Result<Json<Value>> {
    let definition = surface.registry.find_collection(&collection).or_abort(404)?;
    let mut entry = surface.store.find(&collection, &slug, Stage::Draft).await?.or_abort(404)?;

    entry.data = definition.schema.patch(&entry.data, changes)?;
    surface.store.save(&entry).await?;
    Ok(Json(json!({})))
}

async fn publish(
    surface: Inject<Surface>,
    Params((collection, slug)): Params<(String, String)>,
) -> laravel::Result<Json<Value>> {
    surface.store.find(&collection, &slug, Stage::Draft).await?.or_abort(404)?;
    surface.store.publish(&collection, &slug).await?;
    Ok(Json(json!({})))
}

// Blocks...

/// Load a page's draft, change its blocks, and save it.
async fn change<T>(
    surface: &Surface,
    slug: &str,
    change: impl FnOnce(&mut Vec<Block>) -> laravel::Result<T>,
) -> laravel::Result<T> {
    let mut entry = surface.store.find(Page::SLUG, slug, Stage::Draft).await?.or_abort(404)?;
    let mut page: Page = serde_json::from_value(entry.data)?;
    let result = change(&mut page.blocks)?;

    entry.data = serde_json::to_value(page)?;
    surface.store.save(&entry).await?;
    Ok(result)
}

fn position(blocks: &[Block], id: &str) -> laravel::Result<usize> {
    blocks.iter().position(|block| block.id == id).or_abort(404)
}

async fn block_settings(
    surface: Inject<Surface>,
    Params((slug, id)): Params<(String, String)>,
) -> laravel::Result<Html> {
    let entry = surface.store.find(Page::SLUG, &slug, Stage::Draft).await?.or_abort(404)?;
    let page: Page = serde_json::from_value(entry.data)?;
    let block = &page.blocks[position(&page.blocks, &id)?];
    let url = format!("/admin/blocks/{slug}/{id}");

    Ok(Html::raw(
        html! {
            @match surface.registry.find_component(&block.kind) {
                Some(component) => { h2 { (component.label) } (settings_form(&url, &(component.schema.fields)(), &block.settings)) }
                None => p { "No component is named " code { (block.kind) } ". Its settings are kept until you remove it." }
            }
            div.bar {
                button type="button" data-move="-1" { "Move up" }
                button type="button" data-move="1" { "Move down" }
                button type="button" data-remove { "Remove" }
            }
        }
        .into_string(),
    ))
}

async fn update_block(
    surface: Inject<Surface>,
    Params((slug, id)): Params<(String, String)>,
    Json(changes): Json<Map<String, Value>>,
) -> laravel::Result<Json<Value>> {
    let block = change(&surface, &slug, |blocks| {
        let index = position(blocks, &id)?;
        let block = &mut blocks[index];
        let component = surface.registry.find_component(&block.kind).or_abort(404)?;

        block.settings = component.schema.patch(&block.settings, changes)?;
        Ok(block.clone())
    })
    .await?;

    // Only this block is rendered again. A separate frontend renders its own...
    let html = match surface.config.frontend_url {
        Some(_) => None,
        None => Some(surface.block(&block, Mode::Edit).await?.into_string()),
    };
    Ok(Json(json!({ "html": html })))
}

#[laravel::input]
struct NewBlock {
    kind: String,
}

async fn add_block(
    surface: Inject<Surface>,
    Params(slug): Params<String>,
    Json(NewBlock { kind }): Json<NewBlock>,
) -> laravel::Result<Json<Value>> {
    let component = surface.registry.find_component(&kind).or_abort(422)?;
    let block = Block::from_parts(&kind, (component.schema.default)());
    let id = block.id.clone();

    change(&surface, &slug, |blocks| {
        blocks.push(block);
        Ok(())
    })
    .await?;
    Ok(Json(json!({ "id": id })))
}

#[laravel::input]
struct Move {
    by: isize,
}

async fn move_block(
    surface: Inject<Surface>,
    Params((slug, id)): Params<(String, String)>,
    Json(Move { by }): Json<Move>,
) -> laravel::Result<Json<Value>> {
    change(&surface, &slug, |blocks| {
        let from = position(blocks, &id)?;
        let to = from.saturating_add_signed(by).min(blocks.len() - 1);
        let block = blocks.remove(from);
        blocks.insert(to, block);
        Ok(())
    })
    .await?;
    Ok(Json(json!({ "id": id })))
}

async fn remove_block(
    surface: Inject<Surface>,
    Params((slug, id)): Params<(String, String)>,
) -> laravel::Result<Json<Value>> {
    change(&surface, &slug, |blocks| {
        blocks.remove(position(blocks, &id)?);
        Ok(())
    })
    .await?;
    Ok(Json(json!({})))
}

// Views...

/// The form for any schema: a component's settings and an entry's fields use the same one.
fn settings_form(url: &str, fields: &[Field], data: &Value) -> Markup {
    html! {
        form data-patch=(url) {
            @for Field { name, label, control } in fields.iter().filter(|field| field.control != Control::Blocks) {
                @let value = &data[name];
                @let text = value.as_str().unwrap_or_default();
                label {
                    (label)
                    @match control {
                        Control::Prose => textarea name=(name) rows="6" { (text) },
                        Control::Toggle => input type="checkbox" name=(name) checked[value.as_bool() == Some(true)];,
                        Control::Number => input type="number" min="0" name=(name) value=(value.as_u64().unwrap_or_default());,
                        Control::Select { options } => select name=(name) {
                            @for option in *options { option value=(option) selected[*option == text] { (option) } }
                        },
                        Control::Text | Control::Link | Control::Blocks => input name=(name) value=(text);,
                    }
                }
            }
        }
    }
}

fn csrf(session: &Session) -> Markup {
    html! { input type="hidden" name="_token" value=(session.token()); }
}

fn layout(title: &str, session: &Session, content: &Markup) -> Html {
    Html::raw(
        html! {
            (DOCTYPE)
            html lang="en" {
                head {
                    meta charset="utf-8";
                    meta name="viewport" content="width=device-width, initial-scale=1";
                    meta name="csrf-token" content=(session.token());
                    title { (title) " · SurfaceKit" }
                    link rel="stylesheet" href="/vendor/surface/admin.css";
                }
                body {
                    @if is_editor(session) {
                        header {
                            a href="/admin" { "SurfaceKit" }
                            form method="post" action="/admin/logout" { (csrf(session)) button { "Log out" } }
                        }
                    }
                    main { (content) }
                }
            }
        }
        .into_string(),
    )
}
