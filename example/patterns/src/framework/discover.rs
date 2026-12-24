//! Declarations register themselves, the way Laravel for Rust finds commands and listeners. A
//! page's URL follows from its module, and so from its file.

use std::cell::RefCell;
use std::collections::BTreeSet;

use serde_json::Value;
use surfacekit::Schema;

pub use inventory;

/// Where a declaration is written, so that people and agents can go straight to it.
#[derive(Clone, Copy, Debug, serde::Serialize)]
pub struct Source {
    pub file: &'static str,
    pub line: u32,
}

pub struct PageDef {
    pub module: &'static str,
    pub source: Source,
}

/// Marks a module as a parameter: `blog/slug.rs` with `param!(slug)` serves `/blog/{slug}`.
pub struct ParamDef {
    pub module: &'static str,
    pub name: &'static str,
}

#[derive(Clone, Copy)]
pub struct ComponentDef {
    pub kind: &'static str,
    pub schema: fn() -> Schema,
    pub render: fn(&Value, &Cx) -> String,
    pub source: Source,
}

#[derive(Clone, Copy)]
pub struct CollectionDef {
    pub slug: &'static str,
    pub schema: fn() -> Schema,
    pub source: Source,
}

inventory::collect!(PageDef);
inventory::collect!(ParamDef);
inventory::collect!(ComponentDef);
inventory::collect!(CollectionDef);

/// What a component can reach while it renders. All content is read through it, so it knows which
/// collections a page depends on without being told.
#[derive(Default)]
pub struct Cx {
    reads: RefCell<BTreeSet<&'static str>>,
}

impl Cx {
    pub fn entries(&self, collection: &'static str) -> Vec<Value> {
        self.reads.borrow_mut().insert(collection);
        Vec::new()
    }

    pub fn into_reads(self) -> BTreeSet<&'static str> {
        self.reads.into_inner()
    }
}

#[macro_export]
macro_rules! source {
    () => {
        $crate::framework::discover::Source { file: file!(), line: line!() }
    };
}

#[macro_export]
macro_rules! page {
    () => {
        $crate::framework::discover::inventory::submit! {
            $crate::framework::discover::PageDef { module: module_path!(), source: $crate::source!() }
        }
    };
}

#[macro_export]
macro_rules! param {
    ($name:ident) => {
        $crate::framework::discover::inventory::submit! {
            $crate::framework::discover::ParamDef { module: module_path!(), name: stringify!($name) }
        }
    };
}

#[macro_export]
macro_rules! component {
    ($kind:literal, $type:ty, $render:expr) => {
        $crate::framework::discover::inventory::submit! {
            $crate::framework::discover::ComponentDef {
                kind: $kind,
                schema: surfacekit::Schema::of::<$type>,
                render: |settings, cx| match <$type as serde::Deserialize>::deserialize(settings) {
                    Ok(settings) => ($render)(settings, cx),
                    Err(error) => error.to_string(),
                },
                source: $crate::source!(),
            }
        }
    };
}

#[macro_export]
macro_rules! collection {
    ($slug:literal, $type:ty) => {
        $crate::framework::discover::inventory::submit! {
            $crate::framework::discover::CollectionDef {
                slug: $slug,
                schema: surfacekit::Schema::of::<$type>,
                source: $crate::source!(),
            }
        }
    };
}

/// The URL of the module, below the module that holds the pages.
pub fn url(root: &str, module: &str) -> String {
    let mut url = String::new();
    let mut current = root.to_owned();

    for segment in module.strip_prefix(root).unwrap_or(module).split("::").filter(|segment| !segment.is_empty()) {
        current = format!("{current}::{segment}");
        url += "/";
        match inventory::iter::<ParamDef>.into_iter().find(|param| param.module == current) {
            Some(param) => url += &format!("{{{}}}", param.name),
            None => url += &segment.replace('_', "-"),
        }
    }

    if url.is_empty() { "/".into() } else { url }
}
