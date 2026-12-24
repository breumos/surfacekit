use patterns::framework::blueprint::{Blueprint, Problem};
use patterns::framework::discover::Cx;
use patterns::framework::operation::{Actor, Operation, Page};
use patterns::framework::plugin::{Extension, Plugin};
use patterns::plugins::seo::{Seo, SeoPlugin};
use patterns::plugins::shop::ShopPlugin;
use serde_json::{Value, json};

const PAGES: &str = "patterns::site::pages";

fn blueprint(plugins: &[&dyn Plugin]) -> Blueprint {
    Blueprint::build(PAGES, plugins).unwrap()
}

fn map(plugins: &[&dyn Plugin]) -> Value {
    serde_json::to_value(blueprint(plugins).map()).unwrap()
}

fn operation(json: Value) -> Operation {
    serde_json::from_value(json).unwrap()
}

#[test]
fn the_file_tree_is_the_site() {
    let map = map(&[]);

    let urls: Vec<_> = map["routes"].as_object().unwrap().keys().collect();
    assert_eq!(urls, ["/", "/about-us", "/blog", "/blog/{slug}"]);
    assert!(map["routes"]["/blog/{slug}"]["source"]["file"].as_str().unwrap().ends_with("site/pages/blog/slug.rs"));
    assert_eq!(map["components"]["hero"]["settings"][1]["options"], json!(["plain", "muted", "accent"]));
}

#[test]
fn the_order_of_plugins_does_not_matter() {
    let seo_first = map(&[&SeoPlugin, &ShopPlugin]);
    let shop_first = map(&[&ShopPlugin, &SeoPlugin]);

    assert_eq!(seo_first, shop_first);
    assert_eq!(seo_first["collections"]["products"]["extensions"]["seo"][0]["name"], "title");
}

#[test]
fn a_plugin_reads_its_own_fields_with_their_type() {
    let entry = json!({ "title": "The post's title", "extensions": { "seo": { "title": "For search" } } });

    let seo = Seo::of(&entry).unwrap();
    assert_eq!((seo.title.as_str(), seo.hidden), ("For search", false));
    assert_eq!(Seo::of(&json!({ "title": "Older than the plugin" })).unwrap().title, "");
}

#[test]
fn plugins_that_cannot_work_stop_the_boot_with_a_reason() {
    struct Reviews;
    impl Plugin for Reviews {
        fn id(&self) -> &'static str {
            "reviews"
        }
        fn requires(&self) -> &'static [&'static str] {
            &["shop"]
        }
    }

    let missing = Blueprint::build(PAGES, &[&Reviews]).err().unwrap();
    assert_eq!(missing, Problem::MissingPlugin { plugin: "reviews", needs: "shop" });

    let twice = Blueprint::build(PAGES, &[&ShopPlugin, &ShopPlugin]).err().unwrap().to_string();
    assert!(twice.starts_with("the collection `products` is declared twice: "), "{twice}");
    assert!(twice.contains("plugins/shop.rs:"), "{twice}");
}

#[test]
fn people_and_agents_follow_the_same_rules() {
    let blueprint = blueprint(&[]);
    let person = Actor { name: "Sam".into(), may_publish: true };
    let agent = Actor { name: "Writer agent".into(), may_publish: false };
    let mut page = Page::default();

    let insert =
        json!({ "op": "insert", "at": 0, "block": { "id": "a", "kind": "hero", "settings": { "tone": "muted" } } });
    page.apply(&blueprint, &agent, operation(insert)).unwrap();
    assert_eq!(page.draft[0].settings, json!({ "heading": "Hello", "tone": "muted" }));

    for (request, reason) in [
        (json!({ "op": "set", "block": "a", "settings": { "tone": "neon" } }), "unknown variant `neon`"),
        (json!({ "op": "set", "block": "a", "settings": { "css": "x" } }), "no setting named `css`"),
        (
            json!({ "op": "insert", "at": 0, "block": { "id": "b", "kind": "herro", "settings": {} } }),
            "use one of: hero",
        ),
        (json!({ "op": "publish" }), "may not publish"),
    ] {
        let refusal = page.apply(&blueprint, &agent, operation(request)).unwrap_err().to_string();
        assert!(refusal.contains(reason), "{refusal}");
    }

    assert!(page.published.is_empty());
    page.apply(&blueprint, &person, Operation::Publish).unwrap();
    assert_eq!(page.published.len(), 1);
    assert_eq!(page.history.iter().map(|change| change.by.name.as_str()).collect::<Vec<_>>(), ["Writer agent", "Sam"]);
}

#[test]
fn every_edit_can_be_taken_back() {
    let blueprint = blueprint(&[]);
    let person = Actor { name: "Sam".into(), may_publish: true };
    let mut page = Page::default();
    let mut states = vec![json!(page.draft)];

    for request in [
        json!({ "op": "insert", "at": 0, "block": { "id": "a", "kind": "hero", "settings": {} } }),
        json!({ "op": "insert", "at": 1, "block": { "id": "b", "kind": "latest_posts", "settings": {} } }),
        json!({ "op": "set", "block": "a", "settings": { "heading": "Changed" } }),
        json!({ "op": "remove", "block": "a" }),
    ] {
        page.apply(&blueprint, &person, operation(request)).unwrap();
        states.push(json!(page.draft));
    }

    let undo: Vec<_> = page.history.iter().filter_map(|change| change.undo.clone()).collect();
    for operation in undo.into_iter().rev() {
        assert_eq!(json!(page.draft), states.pop().unwrap());
        page.apply(&blueprint, &person, operation).unwrap();
    }
    assert_eq!(json!(page.draft), states[0]);
}

#[test]
fn a_render_knows_what_it_read() {
    let blueprint = blueprint(&[]);
    let reads = |kind: &str| {
        let (component, cx) = (&blueprint.components[kind], Cx::default());
        (component.render)(&(component.schema.default)(), &cx);
        cx.into_reads().into_iter().collect::<Vec<_>>()
    };

    assert_eq!(reads("latest_posts"), ["posts"]);
    assert!(reads("hero").is_empty());
}
