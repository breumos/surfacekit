//! Handlers for the public site. An application adds the routes it wants.

use laravel::prelude::*;
use laravel::view::Html;

use crate::admin::is_editor;
use crate::registry::{Collection, Page};
use crate::{Mode, Surface};

#[laravel::query]
pub struct View {
    /// `?edit=true` shows the draft, with markers for the editor.
    #[default]
    edit: bool,
}

fn mode(view: &View, session: &Session) -> Mode {
    if view.edit && is_editor(session) { Mode::Edit } else { Mode::Public }
}

/// `GET /`
pub async fn home(surface: Inject<Surface>, session: Session, Query(view): Query<View>) -> laravel::Result<Html> {
    surface.document(Page::SLUG, "home", mode(&view, &session)).await?.or_abort(404)
}

/// `GET /{slug}`
pub async fn page(
    surface: Inject<Surface>,
    session: Session,
    Params(slug): Params<String>,
    Query(view): Query<View>,
) -> laravel::Result<Html> {
    surface.document(Page::SLUG, &slug, mode(&view, &session)).await?.or_abort(404)
}

/// `GET /{collection}/{slug}`
pub async fn entry(
    surface: Inject<Surface>,
    session: Session,
    Params((collection, slug)): Params<(String, String)>,
    Query(view): Query<View>,
) -> laravel::Result<Html> {
    // A page has one URL, `/{slug}`...
    if collection == Page::SLUG {
        return Err(laravel::abort(404));
    }

    surface.document(&collection, &slug, mode(&view, &session)).await?.or_abort(404)
}
