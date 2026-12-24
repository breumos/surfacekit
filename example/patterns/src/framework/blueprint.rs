//! Everything the declarations say, checked and frozen as plain data. The admin, the routes, the
//! types and the agent tools are all derived from this one value.

use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;
use surfacekit::{Field, Schema};

use super::discover::{self, CollectionDef, ComponentDef, PageDef, Source};
use super::plugin::{Draft, Plugin};

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum Problem {
    #[error("{what} `{name}` is declared twice: {first} and {second}")]
    Duplicate { what: &'static str, name: String, first: String, second: String },
    #[error("the plugin `{plugin}` needs `{needs}`, which isn't installed")]
    MissingPlugin { plugin: &'static str, needs: &'static str },
}

pub struct Component {
    pub schema: Schema,
    pub render: fn(&serde_json::Value, &discover::Cx) -> String,
    pub source: Source,
}

pub struct Collection {
    pub schema: Schema,
    pub source: Source,
    /// Fields that plugins added, each under the plugin's own name.
    pub extensions: BTreeMap<&'static str, Schema>,
}

pub struct Blueprint {
    pub routes: BTreeMap<String, Source>,
    pub components: BTreeMap<&'static str, Component>,
    pub collections: BTreeMap<&'static str, Collection>,
}

fn unique<K: Ord + ToString, V>(
    what: &'static str,
    items: impl IntoIterator<Item = (K, Source, V)>,
) -> Result<BTreeMap<K, V>, Problem> {
    let (mut found, mut sources) = (BTreeMap::new(), BTreeMap::<String, Source>::new());

    for (key, source, value) in items {
        let name = key.to_string();
        if let Some(first) = sources.insert(name.clone(), source) {
            let place = |source: Source| format!("{}:{}", source.file, source.line);
            let (mut first, mut second) = (place(first), place(source));
            if second < first {
                std::mem::swap(&mut first, &mut second);
            }
            return Err(Problem::Duplicate { what, name, first, second });
        }
        found.insert(key, value);
    }

    Ok(found)
}

impl Blueprint {
    /// Collect the declarations, let the plugins add theirs, then check and freeze the result.
    pub fn build(pages_root: &str, plugins: &[&dyn Plugin]) -> Result<Self, Problem> {
        let installed: BTreeSet<_> = plugins.iter().map(|plugin| plugin.id()).collect();
        for plugin in plugins {
            if let Some(needs) = plugin.requires().iter().find(|id| !installed.contains(*id)) {
                return Err(Problem::MissingPlugin { plugin: plugin.id(), needs });
            }
        }

        let mut draft = Draft {
            components: inventory::iter::<ComponentDef>.into_iter().copied().collect(),
            collections: inventory::iter::<CollectionDef>.into_iter().copied().collect(),
            extensions: Vec::new(),
        };

        // Everything is declared before anything is extended, so the order of plugins can't matter...
        for plugin in plugins {
            plugin.declare(&mut draft);
        }
        for plugin in plugins {
            plugin.extend(&mut draft);
        }

        let routes = inventory::iter::<PageDef>
            .into_iter()
            .map(|page| (discover::url(pages_root, page.module), page.source, page.source));
        let components = draft.components.iter().map(|def| {
            (def.kind, def.source, Component { schema: (def.schema)(), render: def.render, source: def.source })
        });
        let collections = draft.collections.iter().map(|def| {
            let extensions = draft.extensions.iter().filter(|extension| (extension.applies_to)(def.slug));
            let extensions = extensions.map(|extension| (extension.id, extension.schema)).collect();

            (def.slug, def.source, Collection { schema: (def.schema)(), source: def.source, extensions })
        });

        Ok(Self {
            routes: unique("the page", routes)?,
            components: unique("the component", components)?,
            collections: unique("the collection", collections)?,
        })
    }

    /// The map of the site, for people, for agents, and for generating types.
    pub fn map(&self) -> impl Serialize {
        #[derive(Serialize)]
        struct Entry {
            source: Source,
            #[serde(skip_serializing_if = "Vec::is_empty")]
            settings: Vec<Field>,
            #[serde(skip_serializing_if = "BTreeMap::is_empty")]
            extensions: BTreeMap<&'static str, Vec<Field>>,
        }

        let fields = |schema: &Schema| (schema.fields)();
        let routes = self.routes.iter().map(|(url, source)| {
            (url.as_str(), Entry { source: *source, settings: Vec::new(), extensions: BTreeMap::new() })
        });
        let components = self.components.iter().map(|(kind, component)| {
            let settings = fields(&component.schema);
            (*kind, Entry { source: component.source, settings, extensions: BTreeMap::new() })
        });
        let collections = self.collections.iter().map(|(slug, collection)| {
            let extensions = collection.extensions.iter().map(|(id, schema)| (*id, fields(schema))).collect();
            (*slug, Entry { source: collection.source, settings: fields(&collection.schema), extensions })
        });

        BTreeMap::from([
            ("routes", routes.collect::<BTreeMap<_, _>>()),
            ("components", components.collect()),
            ("collections", collections.collect()),
        ])
    }
}
