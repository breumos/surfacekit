use serde_json::{Value, json};
use surfacekit::{Link, Schema, settings};

settings! {
    pub struct Banner {
        "Text" text: String = "Hi".into(),
        "Times" times: u32 = 2,
    }
}

fn patch(stored: &Value, changes: Value) -> Result<Value, String> {
    let Value::Object(changes) = changes else { panic!("changes are an object") };

    Schema::of::<Banner>().patch(stored, changes).map_err(|error| error.to_string())
}

#[test]
fn content_from_before_a_setting_existed_takes_its_default() {
    assert_eq!(patch(&json!({ "text": "Old" }), json!({})), Ok(json!({ "text": "Old", "times": 2 })));
}

#[test]
fn a_change_keeps_the_other_settings() {
    let stored = json!({ "text": "Old", "times": 5 });

    assert_eq!(patch(&stored, json!({ "text": "New" })), Ok(json!({ "text": "New", "times": 5 })));
    assert!(patch(&stored, json!({ "times": "many" })).is_err());
    assert!(patch(&stored, json!({ "nope": 1 })).unwrap_err().contains("nope"));
}

#[test]
fn links_cannot_run_scripts_or_hide_a_host() {
    for target in ["/about", "#top", "https://example.com", "mailto:a@example.com"] {
        assert!(Link::parse(target).is_ok(), "{target}");
    }
    for target in [
        "javascript:alert(1)",
        " javascript:alert(1)",
        "//evil.example",
        "/\\evil.example",
        "/\t/evil.example",
        "data:text/html,x",
        "",
    ] {
        assert!(Link::parse(target).is_err(), "{target:?}");
    }
}
