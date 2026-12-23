use laravel::Application;
use laravel::foundation::ApplicationBuilder;
use laravel::prelude::*;
use surfacekit::store::DbStore;
use surfacekit::{SurfaceProvider, public};

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_providers(|providers| {
            providers.add(SurfaceProvider::new(site::registry, || DbStore));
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
