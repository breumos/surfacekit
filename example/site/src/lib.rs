//! The site: its components, its collections and its layout.

use maud::{DOCTYPE, Html as Markup, html};
use surfacekit::ui::{self, Tone};
use surfacekit::{Block, Collection, Component, Cx, Document, Link, Page, Prose, Registry, settings};

pub fn registry() -> Registry {
    let home = Page {
        title: "SurfaceKit".into(),
        blocks: vec![
            Block::new(&Hero::default()),
            Block::new(&Text::default()),
            Block::new(&Snippet::default()),
            Block::new(&LatestPosts::default()),
        ],
    };

    Registry::default()
        .layout(layout)
        .component::<Hero>()
        .component::<Text>()
        .component::<Snippet>()
        .component::<LatestPosts>()
        .collection::<Post>()
        .starter("hello", &Post::default())
        .starter("home", &home)
}

// Collections...

settings! {
    pub struct Post {
        "Title" title: String = "Hello from a typed collection".into(),
        "Summary" summary: String = "This post is a Rust struct with a form.".into(),
        "Body" body: Prose = Prose("Edit this post in the admin.".into()),
    }
}

impl Collection for Post {
    const SLUG: &'static str = "posts";
    const LABEL: &'static str = "Posts";

    async fn render(&self, _cx: &Cx<'_>) -> laravel::Result<Option<Markup>> {
        let body = html! { h1 { (self.title) } @for text in self.body.paragraphs() { p { (text) } } };

        Ok(Some(ui::section(Tone::Plain, &ui::stack(&body))))
    }
}

// Components...

settings! {
    pub struct Hero {
        "Heading" heading: String = "Pages your editors can click on".into(),
        "Lead" lead: String = "Components are Rust structs. Their fields are the settings.".into(),
        "Tone" tone: Tone = Tone::Accent,
        "Show button" show_button: bool = true,
        "Button label" button_label: String = "Read the first post".into(),
        "Button link" button_link: Link = Link::parse("/posts/hello").unwrap_or_default(),
    }
}

impl Component for Hero {
    const KIND: &'static str = "hero";
    const LABEL: &'static str = "Hero";

    async fn render(&self, cx: &Cx<'_>) -> laravel::Result<Markup> {
        Ok(ui::section(
            self.tone,
            &ui::stack(&html! {
                h1 { (cx.text("heading", &self.heading)) }
                p.lead { (cx.text("lead", &self.lead)) }
                @if self.show_button { (ui::button(&self.button_link, &cx.text("button_label", &self.button_label))) }
            }),
        ))
    }
}

settings! {
    pub struct Text {
        "Body" body: Prose = Prose("Every setting has a control that follows from its Rust type.\n\nA blank line starts a new paragraph.".into()),
        "Tone" tone: Tone = Tone::Plain,
    }
}

impl Component for Text {
    const KIND: &'static str = "text";
    const LABEL: &'static str = "Text";

    async fn render(&self, _cx: &Cx<'_>) -> laravel::Result<Markup> {
        Ok(ui::section(self.tone, &ui::stack(&html! { @for text in self.body.paragraphs() { p { (text) } } })))
    }
}

settings! {
    pub struct Snippet {
        "Code" code: String = "cargo run -- surface:seed".into(),
    }
}

impl Component for Snippet {
    const KIND: &'static str = "snippet";
    const LABEL: &'static str = "Code snippet";
    // The browser upgrades custom elements by itself, even ones the editor swaps in later.
    const ISLAND: Option<&'static str> = Some(include_str!("copy-button.js"));

    async fn render(&self, _cx: &Cx<'_>) -> laravel::Result<Markup> {
        Ok(ui::section(Tone::Plain, &html! { copy-button { code { (self.code) } button type="button" { "Copy" } } }))
    }
}

settings! {
    pub struct LatestPosts {
        "Heading" heading: String = "Latest posts".into(),
        "How many" limit: u32 = 3,
    }
}

impl Component for LatestPosts {
    const KIND: &'static str = "latest_posts";
    const LABEL: &'static str = "Latest posts";

    /// Components load their own data, as Astro's do in their frontmatter.
    async fn render(&self, cx: &Cx<'_>) -> laravel::Result<Markup> {
        let posts = cx.entries::<Post>().await?;

        Ok(ui::section(
            Tone::Muted,
            &ui::stack(&html! {
                h2 { (cx.text("heading", &self.heading)) }
                @for post in posts.iter().take(self.limit as usize) {
                    (ui::card(&format!("/posts/{}", post.slug), &post.data.title, &post.data.summary))
                }
            }),
        ))
    }
}

fn layout(document: &Document) -> Markup {
    html! {
        (DOCTYPE)
        html lang="en" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                title { (document.title) }
                style { (Markup::from_already_escaped_const(include_str!("site.css"))) }
                (document.scripts())
            }
            body { main { (document.body) } }
        }
    }
}
