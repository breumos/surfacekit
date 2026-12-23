//! Prototype core of SurfaceKit, for Laravel for Rust. See `docs/` for the architectures it
//! compares and for what it leaves out.

extern crate self as surfacekit;

use laravel::config::{Config, Env, Section};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

mod admin;
mod export;
pub mod headless;
pub mod public;
mod registry;
mod render;
mod schema;
pub mod store;
pub mod ui;

pub use registry::{Block, Collection, CollectionDef, Component, ComponentDef, Page, Registry};
pub use render::{Cx, Document, Mode, Typed};
pub use schema::{Control, Field, Link, PatchError, Prose, Schema, Setting, Settings};
#[doc(hidden)]
pub use serde;

use store::Store;

#[cfg(feature = "database")]
laravel::db::migrations!(fn migrations = "database/migrations");

#[derive(Clone, Section)]
pub struct SurfaceConfig {
    /// Opens the admin. Without one, nobody can log in.
    #[env("SURFACE_PASSWORD")]
    pub password: Option<String>,
    /// The origin of a separate frontend, such as `http://localhost:4321`.
    #[env("SURFACE_FRONTEND_URL")]
    pub frontend_url: Option<String>,
}

/// The site's declarations and its content.
pub struct Surface {
    pub(crate) registry: Registry,
    pub(crate) store: Box<dyn Store>,
    pub(crate) config: SurfaceConfig,
}

/// Adds the admin, the editor and the `surface:*` commands to an application.
pub struct SurfaceProvider {
    registry: fn() -> Registry,
    store: Box<dyn Fn() -> Box<dyn Store> + Send + Sync>,
}

impl SurfaceProvider {
    pub fn new<S: Store>(registry: fn() -> Registry, store: impl Fn() -> S + Send + Sync + 'static) -> Self {
        Self { registry, store: Box::new(move || Box::new(store())) }
    }
}

impl ServiceProvider for SurfaceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    fn register(&self, app: &mut Registrar) {
        let config = app.config().section::<SurfaceConfig>().clone();
        app.instance(Surface { registry: (self.registry)(), store: (self.store)(), config });

        app.discover(env!("CARGO_CRATE_NAME"));
        app.routing().assets("surface", laravel::embed!("assets")).web(admin::routes);

        #[cfg(feature = "database")]
        app.migrations().add(migrations());
    }
}
