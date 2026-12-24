use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;
use laravel::testing::prelude::*;
use patterns::framework::provider::{RegistersSurface, Surface, SurfaceProvider, content};
use patterns::plugins::seo::SeoPlugin;
use patterns::plugins::shop::ShopPlugin;

const PAGES: &str = "patterns::site::pages";

struct SeoProvider;

impl ServiceProvider for SeoProvider {
    fn register(&self, app: &mut Registrar) {
        app.surface().plugin(&SeoPlugin);
    }
}

struct ShopProvider;

impl ServiceProvider for ShopProvider {
    fn register(&self, app: &mut Registrar) {
        app.surface().plugin(&ShopPlugin);
    }
}

fn create() -> Application {
    Application::configure()
        .with_providers(|providers| {
            providers.add(SeoProvider);
            providers.add(SurfaceProvider { pages_root: PAGES });
            providers.add(ShopProvider);
        })
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/dashboard", async || "the application");
                route.fallback(content);
            });
        })
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .create()
}

#[laravel::test(app = create)]
async fn plugins_join_through_their_own_service_provider(_app: Application) {
    let surface = laravel::resolve::<Surface>().await.unwrap();
    let blueprint = surface.blueprint(PAGES).unwrap();

    assert!(blueprint.collections["products"].extensions.contains_key("seo"));
}

/// The content has a page at each of these URLs, but it only gets the ones that nothing else has.
#[laravel::test(app = create)]
async fn code_wins_over_content(app: Application) {
    for (url, answer) in [
        ("/dashboard", "the application"),
        ("/about-us", "page file patterns/src/site/pages/about_us.rs"),
        ("/blog/hello", "page file patterns/src/site/pages/blog/slug.rs"),
        ("/robots.txt", "User-agent: *"),
        ("/campaign/summer", "content page /campaign/summer"),
    ] {
        app.get(url).await.assert_ok().assert_see(answer);
    }

    app.get("/nothing").await.assert_not_found();
}
