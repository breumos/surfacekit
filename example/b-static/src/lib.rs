use std::path::PathBuf;

use laravel::Application;
use laravel::foundation::ApplicationBuilder;
use laravel::prelude::*;
use surfacekit::store::FileStore;
use surfacekit::{SurfaceProvider, public};

/// The build step runs `surface:build`. The server only runs where someone is editing.
pub fn configure(content: impl Into<PathBuf>) -> ApplicationBuilder {
    let content = content.into();

    Application::configure()
        .with_providers(|providers| {
            providers.add(SurfaceProvider::new(site::registry, move || FileStore::new(&content)));
        })
        .with_routing(|routing, _| {
            routing.web(web);
        })
}

fn web(route: &mut Router) {
    route.get("/", public::home);
    route.get("/{slug}", public::page);
    route.get("/{collection}/{slug}", public::entry);
}
