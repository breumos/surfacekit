//! Where content lives. This trait is the seam between the architectures in `docs/`.

use async_trait::async_trait;
use laravel::errors::Status;
use serde_json::Value;

#[cfg(feature = "database")]
mod db;
mod file;

#[cfg(feature = "database")]
pub use db::DbStore;
pub use file::FileStore;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Draft,
    Published,
}

#[derive(Clone, Debug)]
pub struct Entry {
    pub collection: String,
    pub slug: String,
    pub data: Value,
    /// Counts saves. A save must carry the revision it started from, or it's a conflict.
    pub revision: i64,
}

/// The entry was saved since this change was started.
#[derive(Debug, thiserror::Error, Status)]
#[status(409)]
#[error("someone else changed this entry; reload and try again")]
pub struct Conflict;

#[async_trait]
pub trait Store: Send + Sync + 'static {
    /// The entries of a collection, by slug.
    async fn list(&self, collection: &str, stage: Stage) -> laravel::Result<Vec<Entry>>;

    async fn find(&self, collection: &str, slug: &str, stage: Stage) -> laravel::Result<Option<Entry>>;

    /// Save a draft, or fail with [`Conflict`]. Revision 0 creates the entry.
    async fn save(&self, entry: &Entry) -> laravel::Result<()>;

    /// Make the current draft public.
    async fn publish(&self, collection: &str, slug: &str) -> laravel::Result<()>;
}

/// Slugs become URLs and file names, so they hold only lowercase letters, digits and dashes.
pub fn is_slug(slug: &str) -> bool {
    !slug.is_empty()
        && slug.len() <= 100
        && slug.bytes().all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}
