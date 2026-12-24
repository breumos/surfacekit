//! The admin as an Inertia application inside the package. It has its own root view and its own
//! built assets, so an application needs neither Node nor React, and can still use Inertia itself.

use laravel::container::{Inject, Registrar};
use laravel::inertia::{self, Page, Props, RootPage, props};
use laravel::prelude::*;
use laravel::view::Html;

use super::provider::{PagesRoot, Surface};

struct AdminInertia;

impl inertia::Middleware for AdminInertia {
    fn root_view(&self, page: &RootPage<'_>) -> laravel::Result<Html> {
        page.view("surface::admin").render()
    }

    async fn share(&self, _request: &Request) -> laravel::Result<Props> {
        Ok(props! { surface => env!("CARGO_PKG_VERSION") })
    }
}

/// Every screen gets its fields from the blueprint, so a new collection needs no new screen.
async fn collection(
    surface: Inject<Surface>,
    root: Inject<PagesRoot>,
    Params(slug): Params<String>,
) -> laravel::Result<Page> {
    let blueprint = surface.blueprint(root.0)?;
    let collection = blueprint.collections.get(slug.as_str()).or_abort(404)?;
    let fields = (collection.schema.fields)();

    Ok(inertia::render("surface/Collection", props! { slug, fields }))
}

pub fn register(app: &mut Registrar) {
    app.views().namespace("surface", laravel::embed!("resources/views"));
    app.routing().assets("surface", laravel::embed!("resources/admin"));
    app.routing().web(|route: &mut Router| {
        route.prefix("/admin").middleware(inertia::middleware(AdminInertia)).group(|route| {
            route.get("/collections/{slug}", collection);
        });
    });
}
