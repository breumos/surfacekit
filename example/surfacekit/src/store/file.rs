use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use async_trait::async_trait;
use laravel::ErrorContext;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::fs;
use tokio::sync::Mutex;

use super::{Conflict, Entry, Stage, Store, is_slug};

/// Content in the repository, one JSON file per entry: `content/pages/home.json`. Drafts wait in
/// `content/.drafts`, which Git ignores. Publishing moves a draft over the committed file.
#[derive(Debug)]
pub struct FileStore {
    root: PathBuf,
    writing: Mutex<()>,
}

#[derive(Serialize, Deserialize)]
struct Document {
    revision: i64,
    data: Value,
}

impl FileStore {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into(), writing: Mutex::new(()) }
    }

    fn directory(&self, collection: &str, stage: Stage) -> PathBuf {
        match stage {
            Stage::Draft => self.root.join(".drafts").join(collection),
            Stage::Published => self.root.join(collection),
        }
    }

    fn path(&self, collection: &str, slug: &str, stage: Stage) -> laravel::Result<PathBuf> {
        // Both come from the URL, and `..` must not reach the file system...
        if is_slug(collection) && is_slug(slug) {
            Ok(self.directory(collection, stage).join(format!("{slug}.json")))
        } else {
            Err(laravel::abort(404))
        }
    }

    async fn read(&self, collection: &str, slug: &str, stage: Stage) -> laravel::Result<Option<Entry>> {
        let path = self.path(collection, slug, stage)?;

        let json = match fs::read(&path).await {
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
            read => read.with_context(|| format!("can't read {}", path.display()))?,
        };
        let Document { revision, data } =
            serde_json::from_slice(&json).with_context(|| format!("{} isn't an entry", path.display()))?;

        Ok(Some(Entry { collection: collection.to_owned(), slug: slug.to_owned(), data, revision }))
    }
}

/// Replace a file in one step, so a reader never sees half of it.
async fn replace(path: &Path, contents: Vec<u8>) -> std::io::Result<()> {
    if let Some(directory) = path.parent() {
        fs::create_dir_all(directory).await?;
    }

    let temporary = path.with_extension("tmp");
    fs::write(&temporary, contents).await?;
    fs::rename(temporary, path).await
}

#[async_trait]
impl Store for FileStore {
    async fn list(&self, collection: &str, stage: Stage) -> laravel::Result<Vec<Entry>> {
        let mut slugs = Vec::new();
        // A published entry without a draft is its own draft...
        let stages: &[Stage] = if stage == Stage::Draft { &[Stage::Draft, Stage::Published] } else { &[stage] };

        for stage in stages {
            let mut files = match fs::read_dir(self.directory(collection, *stage)).await {
                Err(error) if error.kind() == ErrorKind::NotFound => continue,
                files => files?,
            };

            while let Some(file) = files.next_entry().await? {
                let name = file.file_name();
                slugs.extend(name.to_str().and_then(|name| name.strip_suffix(".json")).map(str::to_owned));
            }
        }

        slugs.sort_unstable();
        slugs.dedup();

        let mut entries = Vec::with_capacity(slugs.len());
        for slug in slugs {
            entries.extend(self.find(collection, &slug, stage).await?);
        }
        Ok(entries)
    }

    async fn find(&self, collection: &str, slug: &str, stage: Stage) -> laravel::Result<Option<Entry>> {
        if stage == Stage::Draft
            && let Some(draft) = self.read(collection, slug, Stage::Draft).await?
        {
            return Ok(Some(draft));
        }

        self.read(collection, slug, Stage::Published).await
    }

    async fn save(&self, entry: &Entry) -> laravel::Result<()> {
        // One process owns the files, so a lock is enough to compare and write...
        let _writing = self.writing.lock().await;
        let current = self.find(&entry.collection, &entry.slug, Stage::Draft).await?;

        if current.map_or(0, |current| current.revision) != entry.revision {
            return Err(Conflict.into());
        }

        let path = self.path(&entry.collection, &entry.slug, Stage::Draft)?;
        let document = Document { revision: entry.revision + 1, data: entry.data.clone() };

        Ok(replace(&path, serde_json::to_vec_pretty(&document)?).await?)
    }

    async fn publish(&self, collection: &str, slug: &str) -> laravel::Result<()> {
        let _writing = self.writing.lock().await;
        let draft = self.path(collection, slug, Stage::Draft)?;

        match fs::read(&draft).await {
            // Nothing changed since the last time...
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
            read => {
                replace(&self.path(collection, slug, Stage::Published)?, read?).await?;
                Ok(fs::remove_file(draft).await?)
            }
        }
    }
}
