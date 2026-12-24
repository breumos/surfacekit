//! Plugins add; they never rewrite. A plugin can't put a field into another crate's struct, so its
//! fields are stored beside the entry's own, under the plugin's name, with the plugin's type.

use serde::de::DeserializeOwned;
use serde_json::Value;
use surfacekit::{Schema, Settings};

use super::discover::{CollectionDef, ComponentDef};

pub trait Plugin: Sync {
    fn id(&self) -> &'static str;

    /// Plugins that must be installed too.
    fn requires(&self) -> &'static [&'static str] {
        &[]
    }

    /// First, every plugin adds its own components and collections.
    fn declare(&self, _draft: &mut Draft) {}

    /// Then every plugin sees all of them, and can add to them.
    fn extend(&self, _draft: &mut Draft) {}
}

pub struct ExtensionDef {
    pub id: &'static str,
    pub schema: Schema,
    pub applies_to: Box<dyn Fn(&str) -> bool>,
}

pub struct Draft {
    pub(super) components: Vec<ComponentDef>,
    pub(super) collections: Vec<CollectionDef>,
    pub(super) extensions: Vec<ExtensionDef>,
}

impl Draft {
    pub fn component(&mut self, component: ComponentDef) {
        self.components.push(component);
    }

    pub fn collection(&mut self, collection: CollectionDef) {
        self.collections.push(collection);
    }

    /// Give the matching collections the fields of `T`.
    pub fn extension<T: Extension>(&mut self, applies_to: impl Fn(&str) -> bool + 'static) {
        let extension = ExtensionDef { id: T::ID, schema: Schema::of::<T>(), applies_to: Box::new(applies_to) };
        self.extensions.push(extension);
    }
}

pub trait Extension: Settings + DeserializeOwned {
    const ID: &'static str;

    /// This plugin's part of an entry, or its defaults if the entry has none yet.
    fn of(entry: &Value) -> Result<Self, serde_json::Error> {
        entry["extensions"].get(Self::ID).map_or_else(|| Ok(Self::default()), |stored| Self::deserialize(stored))
    }
}
