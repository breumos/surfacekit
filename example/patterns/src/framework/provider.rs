//! How it joins a Laravel for Rust application. A plugin is an ordinary Laravel package: its own
//! service provider calls `app.surface().plugin(..)`.

use laravel::container::{Container, Registrar};
use laravel::foundation::ServiceProvider;
use laravel::inertia;
use laravel::prelude::*;

use super::admin;
use super::blueprint::Blueprint;
use super::discover::{self, PageDef, inventory};
use super::plugin::Plugin;

#[derive(Default)]
pub struct Surface {
    plugins: Vec<&'static dyn Plugin>,
}

impl Surface {
    pub fn plugin(&mut self, plugin: &'static dyn Plugin) -> &mut Self {
        self.plugins.push(plugin);
        self
    }

    pub fn blueprint(&self, pages_root: &str) -> laravel::Result<Blueprint> {
        Ok(Blueprint::build(pages_root, &self.plugins)?)
    }
}

pub trait RegistersSurface {
    fn surface(&mut self) -> &mut Surface;
}

impl RegistersSurface for Registrar {
    fn surface(&mut self) -> &mut Surface {
        self.builder()
    }
}

pub(super) struct PagesRoot(pub &'static str);

pub struct SurfaceProvider {
    pub pages_root: &'static str,
}

impl ServiceProvider for SurfaceProvider {
    fn register(&self, app: &mut Registrar) {
        app.surface();
        app.instance(PagesRoot(self.pages_root));
        admin::register(app);

        let root = self.pages_root;
        app.routing().web(move |route: &mut Router| {
            for page in inventory::iter::<PageDef> {
                let file = page.source.file;
                route.get(&discover::url(root, page.module), async move || format!("page file {file}"));
            }
        });
    }

    /// Every provider and the application have registered by now, so a mistake stops the boot.
    async fn boot(&self, app: &Container) -> laravel::Result<()> {
        app.resolve::<Surface>().await?.blueprint(self.pages_root)?;
        Ok(())
    }
}

/// The application's fallback: a page that editors made, for any URL that nothing in code answers.
///
/// An Inertia `<Link>` expects an Inertia response and shows anything else in an error dialog, so
/// a visit from one of the application's Inertia pages is told to load the page in full.
pub async fn content(request: Request) -> laravel::Result<Response> {
    let path = request.path();
    if !["/campaign/summer", "/about-us", "/robots.txt", "/dashboard"].contains(&path) {
        return Err(laravel::abort(404));
    }
    if request.headers().contains_key("x-inertia") {
        return Ok(inertia::location(path).into_response());
    }

    Ok(format!("content page {path}").into_response())
}
