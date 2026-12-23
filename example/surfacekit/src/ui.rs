//! Primitives that components are made of. They hold the markup and the class names, and the
//! site's stylesheet decides how they look.

use maud::{Html as Markup, html};

use crate::schema::Link;

crate::choice! {
    pub enum Tone { Plain = "plain", Muted = "muted", Accent = "accent" }
}

/// A full-width band of a page, with its content in a column.
pub fn section(tone: Tone, content: &Markup) -> Markup {
    html! { section.sk-section.(format!("sk-{}", tone.as_str())) { div.sk-column { (content) } } }
}

pub fn stack(content: &Markup) -> Markup {
    html! { div.sk-stack { (content) } }
}

pub fn button(link: &Link, label: &Markup) -> Markup {
    html! { a.sk-button href=(link.as_str()) { (label) } }
}

pub fn card(link: &str, title: &str, body: &str) -> Markup {
    html! { a.sk-card href=(link) { h3 { (title) } p { (body) } } }
}
