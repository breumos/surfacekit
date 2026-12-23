//! The static build: every published page as a file.

use std::path::{Path, PathBuf};

use laravel::ErrorContext;
use laravel::console::{Console, command};
use laravel::prelude::*;
use tokio::fs;

use crate::registry::{Collection, Page};
use crate::store::{Entry, Stage};
use crate::{Mode, Surface};

/// Write the published site as static files.
#[command("surface:build")]
pub async fn build(
    /// The directory to write. Its contents are replaced.
    #[arg(long, default_value = "dist")]
    out: PathBuf,
    console: &mut Console,
    surface: Inject<Surface>,
) -> laravel::Result<()> {
    let written = surface.export(&out).await?;

    console.success(format!("Wrote {written} pages to {}.", out.display()));
    Ok(())
}

/// Create the site's starter entries, and publish them. Existing entries stay as they are.
#[command("surface:seed")]
pub async fn seed(console: &mut Console, surface: Inject<Surface>) -> laravel::Result<()> {
    for starter in &surface.registry.starters {
        let (collection, slug) = (starter.collection, starter.slug);

        if surface.store.find(collection, slug, Stage::Draft).await?.is_some() {
            continue;
        }

        let entry = Entry { collection: collection.into(), slug: slug.into(), data: starter.data.clone(), revision: 0 };
        surface.store.save(&entry).await?;
        surface.store.publish(collection, slug).await?;
        console.info(format!("Created {collection}/{slug}."));
    }

    Ok(())
}

impl Surface {
    /// Render every published page before touching `out`, so a page that fails keeps the last
    /// good build.
    pub async fn export(&self, out: &Path) -> laravel::Result<usize> {
        let mut files = Vec::new();

        for collection in &self.registry.collections {
            for entry in self.store.list(collection.slug, Stage::Published).await? {
                let page = self
                    .document(collection.slug, &entry.slug, Mode::Public)
                    .await
                    .with_context(|| format!("can't render {}/{}", collection.slug, entry.slug))?;

                let directory = match (collection.slug, entry.slug.as_str()) {
                    (Page::SLUG, "home") => out.to_owned(),
                    (Page::SLUG, slug) => out.join(slug),
                    (collection, slug) => out.join(collection).join(slug),
                };

                files.extend(page.map(|html| (directory.join("index.html"), html.into_string())));
            }
        }

        let marker = out.join(".surface-build");
        if fs::try_exists(out).await? {
            // `--out ~` must not empty a home directory...
            if !fs::try_exists(&marker).await? {
                return Err(laravel::abort_with(500, format!("{} wasn't made by surface:build", out.display())));
            }
            fs::remove_dir_all(out).await?;
        }

        fs::create_dir_all(out).await?;
        fs::write(marker, "").await?;

        for (path, html) in &files {
            if let Some(directory) = path.parent() {
                fs::create_dir_all(directory).await?;
            }
            fs::write(path, html).await?;
        }

        Ok(files.len())
    }
}
