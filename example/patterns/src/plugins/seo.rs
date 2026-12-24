//! Adds fields to every collection, including those of plugins it has never heard of.

use surfacekit::settings;

use crate::framework::plugin::{Draft, Extension, Plugin};

settings! {
    pub struct Seo {
        "Search title" title: String = String::new(),
        "Hide from search engines" hidden: bool = false,
    }
}

impl Extension for Seo {
    const ID: &'static str = "seo";
}

pub struct SeoPlugin;

impl Plugin for SeoPlugin {
    fn id(&self) -> &'static str {
        "seo"
    }

    fn extend(&self, draft: &mut Draft) {
        draft.extension::<Seo>(|_collection| true);
    }
}
