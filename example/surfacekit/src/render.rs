//! Turns content into HTML. The same code serves the public site, the editor and the static build.

use laravel::view::Html;
use maud::{Html as Markup, html};
use serde::de::DeserializeOwned;

use crate::Surface;
use crate::registry::{Block, Collection, Page};
use crate::store::Stage;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// Published content, with nothing added.
    Public,
    /// Draft content, with the markers and the script that the editor needs.
    Edit,
}

impl Mode {
    pub const fn stage(self) -> Stage {
        match self {
            Self::Public => Stage::Published,
            Self::Edit => Stage::Draft,
        }
    }
}

/// What a component may use while it renders.
pub struct Cx<'a> {
    surface: &'a Surface,
    mode: Mode,
}

/// An entry of a collection, as its Rust type.
#[derive(Clone, Debug)]
pub struct Typed<T> {
    pub slug: String,
    pub data: T,
}

impl<'a> Cx<'a> {
    pub(crate) const fn new(surface: &'a Surface, mode: Mode) -> Self {
        Self { surface, mode }
    }

    /// A collection's entries: published ones on the site, and drafts in the editor.
    pub async fn entries<T: Collection + DeserializeOwned>(&self) -> laravel::Result<Vec<Typed<T>>> {
        let entries = self.surface.store.list(T::SLUG, self.mode.stage()).await?;

        entries
            .into_iter()
            .map(|entry| Ok(Typed { slug: entry.slug, data: serde_json::from_value(entry.data)? }))
            .collect()
    }

    /// Show a text setting that editors may type into directly on the page.
    pub fn text(&self, setting: &'static str, value: &str) -> Markup {
        match self.mode {
            Mode::Public => html! { (value) },
            Mode::Edit => html! { span data-sk-field=(setting) { (value) } },
        }
    }
}

/// A rendered page, for the site's layout to wrap.
pub struct Document {
    pub title: String,
    pub body: Markup,
    islands: Vec<&'static str>,
    mode: Mode,
}

impl Document {
    /// The scripts this page needs. A page without islands gets none.
    pub fn scripts(&self) -> Markup {
        html! {
            @for island in &self.islands { script type="module" { (Markup::from_already_escaped_const(island)) } }
            @if self.mode == Mode::Edit { script src="/vendor/surface/bridge.js" defer {} }
        }
    }
}

impl Surface {
    /// The page or entry page at a path, or `None` if there is nothing to show.
    pub async fn document(&self, collection: &str, slug: &str, mode: Mode) -> laravel::Result<Option<Html>> {
        let Some(definition) = self.registry.find_collection(collection) else { return Ok(None) };
        let Some(entry) = self.store.find(collection, slug, mode.stage()).await? else { return Ok(None) };
        let cx = Cx::new(self, mode);

        let document = if collection == Page::SLUG {
            let page: Page = serde_json::from_value(entry.data)?;
            let mut body = Vec::with_capacity(page.blocks.len());
            let mut islands = Vec::new();

            for block in &page.blocks {
                body.push(self.block(block, mode).await?);

                if let Some(island) = self.registry.find_component(&block.kind).and_then(|component| component.island)
                    && !islands.contains(&island)
                {
                    islands.push(island);
                }
            }

            Document { title: page.title, body: html! { @for block in body { (block) } }, islands, mode }
        } else {
            let Some(body) = (definition.render)(&entry.data, &cx).await? else { return Ok(None) };
            let title = entry.data["title"].as_str().unwrap_or(slug).to_owned();

            // Entries are edited in the admin's form, so their pages never carry the bridge...
            Document { title, body, islands: Vec::new(), mode: Mode::Public }
        };

        Ok(Some(Html::raw((self.registry.layout)(&document).into_string())))
    }

    /// One block. Visitors never see a block that can't be shown, and editors see why.
    pub(crate) async fn block(&self, block: &Block, mode: Mode) -> laravel::Result<Markup> {
        let cx = Cx::new(self, mode);
        let rendered = match self.registry.find_component(&block.kind) {
            Some(component) => (component.render)(&block.settings, &cx).await,
            None if mode == Mode::Public => return Ok(html! {}),
            None => Err(laravel::abort_with(500, format!("no component is named `{}`", block.kind))),
        };

        if mode == Mode::Public {
            return rendered;
        }

        Ok(html! {
            // `display: contents` keeps the wrapper out of the site's layout...
            div data-sk-block=(block.id) style="display:contents" {
                @match rendered {
                    Ok(markup) => (markup),
                    Err(error) => p { "This block can't be shown: " (error) },
                }
            }
        })
    }
}
