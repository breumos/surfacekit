//! Adds a collection of its own.

use surfacekit::{Schema, settings};

use crate::framework::discover::CollectionDef;
use crate::framework::plugin::{Draft, Plugin};

settings! {
    pub struct Product {
        "Name" name: String = String::new(),
        "Price in cents" price: u32 = 0,
    }
}

pub struct ShopPlugin;

impl Plugin for ShopPlugin {
    fn id(&self) -> &'static str {
        "shop"
    }

    fn declare(&self, draft: &mut Draft) {
        draft.collection(CollectionDef { slug: "products", schema: Schema::of::<Product>, source: crate::source!() });
    }
}
