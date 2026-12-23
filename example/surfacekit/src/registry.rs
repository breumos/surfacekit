//! What a developer declares in code: components, collections, and the page layout.

use futures_util::FutureExt;
use futures_util::future::BoxFuture;
use maud::{Html as Markup, html};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::render::{Cx, Document};
use crate::schema::{Control, Field, Schema, Setting, Settings};

/// A piece of a page that editors can place and configure.
pub trait Component: Settings {
    /// The name stored in content. Renaming it orphans the blocks that use it.
    const KIND: &'static str;
    const LABEL: &'static str;
    /// Browser code, sent only with pages that use the component. Define a custom element here.
    const ISLAND: Option<&'static str> = None;

    fn render(&self, cx: &Cx<'_>) -> impl Future<Output = laravel::Result<Markup>> + Send;
}

/// A type of content that editors create entries of.
pub trait Collection: Settings {
    const SLUG: &'static str;
    const LABEL: &'static str;

    /// The entry's own page, at `/{collection}/{slug}`. By default, entries have no page.
    fn render(&self, _cx: &Cx<'_>) -> impl Future<Output = laravel::Result<Option<Markup>>> + Send {
        async { Ok(None) }
    }
}

type Render<T> = for<'a> fn(&'a Value, &'a Cx<'a>) -> BoxFuture<'a, laravel::Result<T>>;

pub struct ComponentDef {
    pub kind: &'static str,
    pub label: &'static str,
    pub island: Option<&'static str>,
    pub schema: Schema,
    pub(crate) render: Render<Markup>,
}

pub struct CollectionDef {
    pub slug: &'static str,
    pub label: &'static str,
    pub schema: Schema,
    pub(crate) render: Render<Option<Markup>>,
}

pub(crate) struct Starter {
    pub collection: &'static str,
    pub slug: &'static str,
    pub data: Value,
}

/// Components are looked up by name rather than listed in an enum, so another crate can add its
/// own to the same site.
pub struct Registry {
    pub(crate) components: Vec<ComponentDef>,
    pub(crate) collections: Vec<CollectionDef>,
    pub(crate) starters: Vec<Starter>,
    pub(crate) layout: fn(&Document) -> Markup,
}

impl Default for Registry {
    fn default() -> Self {
        let registry = Self {
            components: Vec::new(),
            collections: Vec::new(),
            starters: Vec::new(),
            layout: |document| html! { (maud::DOCTYPE) html { head { title { (document.title) } } body { (document.body) } } },
        };

        registry.collection::<Page>()
    }
}

impl Registry {
    #[must_use]
    pub fn component<T: Component>(mut self) -> Self {
        assert!(self.find_component(T::KIND).is_none(), "two components are named `{}`", T::KIND);

        self.components.push(ComponentDef {
            kind: T::KIND,
            label: T::LABEL,
            island: T::ISLAND,
            schema: Schema::of::<T>(),
            render: |settings, cx| async move { T::deserialize(settings)?.render(cx).await }.boxed(),
        });
        self
    }

    #[must_use]
    pub fn collection<T: Collection>(mut self) -> Self {
        assert!(self.find_collection(T::SLUG).is_none(), "two collections are named `{}`", T::SLUG);

        self.collections.push(CollectionDef {
            slug: T::SLUG,
            label: T::LABEL,
            schema: Schema::of::<T>(),
            render: |data, cx| async move { T::deserialize(data)?.render(cx).await }.boxed(),
        });
        self
    }

    /// The document around every page.
    #[must_use]
    pub fn layout(mut self, layout: fn(&Document) -> Markup) -> Self {
        self.layout = layout;
        self
    }

    /// An entry that `surface:seed` creates if it doesn't exist yet.
    #[must_use]
    pub fn starter<T: Collection>(mut self, slug: &'static str, entry: &T) -> Self {
        self.starters.push(Starter {
            collection: T::SLUG,
            slug,
            data: serde_json::to_value(entry).unwrap_or_default(),
        });
        self
    }

    pub fn find_component(&self, kind: &str) -> Option<&ComponentDef> {
        self.components.iter().find(|component| component.kind == kind)
    }

    pub fn find_collection(&self, slug: &str) -> Option<&CollectionDef> {
        self.collections.iter().find(|collection| collection.slug == slug)
    }
}

/// A component placed on a page. Its settings stay untyped here, so a page keeps the blocks whose
/// component was removed from the code.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Block {
    pub id: String,
    pub kind: String,
    pub settings: Value,
}

impl Block {
    pub fn new<T: Component>(settings: &T) -> Self {
        Self::from_parts(T::KIND, serde_json::to_value(settings).unwrap_or_default())
    }

    pub(crate) fn from_parts(kind: &str, settings: Value) -> Self {
        Self { id: laravel::str::uuid().to_string(), kind: kind.to_owned(), settings }
    }
}

/// The built-in collection whose entries are made of blocks. The page `home` is served at `/`.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Page {
    pub title: String,
    pub blocks: Vec<Block>,
}

impl Settings for Page {
    fn fields() -> Vec<Field> {
        vec![
            Field { name: "title", label: "Title", control: String::CONTROL },
            Field { name: "blocks", label: "Blocks", control: Control::Blocks },
        ]
    }
}

impl Collection for Page {
    const SLUG: &'static str = "pages";
    const LABEL: &'static str = "Pages";
}
