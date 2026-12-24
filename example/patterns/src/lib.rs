//! Small proofs of the patterns that `docs/patterns.md` recommends:
//!
//! - `framework::discover`: the file tree is the site, found by attribute, checked at build time
//! - `framework::plugin`: plugins in phases, and typed fields added to somebody else's collection
//! - `framework::operation`: one way to change a page, for people and for agents

pub mod framework;
pub mod plugins;
pub mod site;
