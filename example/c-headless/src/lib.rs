use laravel::Application;
use laravel::foundation::ApplicationBuilder;
use laravel::prelude::*;
use surfacekit::store::DbStore;
use surfacekit::{SurfaceProvider, headless};

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_providers(|providers| {
            providers.add(SurfaceProvider::new(site::registry, || DbStore));
        })
        .with_routing(|routing, _| {
            routing.api(api);
        })
}

fn api(route: &mut Router) {
    route.get("/content/{collection}", headless::index);
    route.get("/content/{collection}/{slug}", headless::show);
}
