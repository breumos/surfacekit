use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;
use laravel::inertia::{self, Props, RootPage, props};
use laravel::testing::prelude::*;
use laravel::view::Html;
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

/// The application's own Inertia setup, as new Laravel applications have it.
struct AppInertia;

impl inertia::Middleware for AppInertia {
    fn root_view(&self, _page: &RootPage<'_>) -> laravel::Result<Html> {
        Ok(Html::raw("the application's root view"))
    }

    async fn share(&self, _request: &laravel::http::Request) -> laravel::Result<Props> {
        Ok(props! { cart => 3 })
    }
}

fn create() -> Application {
    Application::configure()
        .with_providers(|providers| {
            providers.add(SeoProvider);
            providers.add(SurfaceProvider { pages_root: PAGES });
            providers.add(ShopProvider);
        })
        .with_middleware(|middleware, _| {
            middleware.web(|web| {
                web.append(inertia::middleware(AppInertia));
            });
        })
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/dashboard", async || "the application");
                route.get("/account", async || inertia::render("Account", ()));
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

#[laravel::test(app = create)]
async fn the_admin_and_the_application_each_have_their_own_inertia(app: Application) {
    app.get("/admin/collections/products")
        .await
        .assert_ok()
        .assert_see_html("/vendor/surface/admin.js")
        .assert_see_html(r"surface\/Collection")
        .assert_see("Price in cents")
        .assert_dont_see("cart");

    app.get("/account").await.assert_ok().assert_see_html("the application's root view");
    app.get("/vendor/surface/admin.js").await.assert_ok();
}

#[laravel::test(app = create)]
async fn a_visitor_page_is_plain_html(app: Application) {
    app.get("/about-us").await.assert_ok().assert_header_missing("x-inertia").assert_dont_see("data-page");
}

#[laravel::test(app = create)]
async fn a_link_from_an_inertia_page_loads_a_content_page_in_full(app: Application) {
    app.get("/campaign/summer")
        .header("x-inertia", "true")
        .await
        .assert_status(409)
        .assert_header("x-inertia-location", "/campaign/summer");
}
