use async_trait::async_trait;
use laravel::db;
use serde_json::Value;

use super::{Conflict, Entry, Stage, Store};

/// Content in the application's own database, one row per entry.
#[derive(Debug, Default)]
pub struct DbStore;

fn entry(row: &db::Row) -> laravel::Result<Entry> {
    Ok(Entry {
        collection: row.try_get("collection")?,
        slug: row.try_get("slug")?,
        data: row.try_get::<Value>("data")?,
        revision: row.try_get("revision")?,
    })
}

#[async_trait]
impl Store for DbStore {
    async fn list(&self, collection: &str, stage: Stage) -> laravel::Result<Vec<Entry>> {
        let rows = match stage {
            Stage::Draft => {
                db::query!("SELECT collection, slug, draft AS data, revision FROM surface_entries WHERE collection = {collection} ORDER BY slug")
            }
            Stage::Published => {
                db::query!("SELECT collection, slug, published AS data, revision FROM surface_entries WHERE collection = {collection} AND published IS NOT NULL ORDER BY slug")
            }
        }
        .select()
        .await?;

        rows.iter().map(entry).collect()
    }

    async fn find(&self, collection: &str, slug: &str, stage: Stage) -> laravel::Result<Option<Entry>> {
        let row = match stage {
            Stage::Draft => {
                db::query!("SELECT collection, slug, draft AS data, revision FROM surface_entries WHERE collection = {collection} AND slug = {slug}")
            }
            Stage::Published => {
                db::query!("SELECT collection, slug, published AS data, revision FROM surface_entries WHERE collection = {collection} AND slug = {slug} AND published IS NOT NULL")
            }
        }
        .select_one()
        .await?;

        row.as_ref().map(entry).transpose()
    }

    async fn save(&self, entry: &Entry) -> laravel::Result<()> {
        let Entry { collection, slug, data, revision } = entry;

        if *revision == 0 {
            let created = db::query!(
                "INSERT INTO surface_entries (collection, slug, draft, revision) VALUES ({collection}, {slug}, {data}, 1)"
            )
            .insert()
            .await;

            return match created {
                Err(error) if db::is_unique_violation(&error) => Err(Conflict.into()),
                other => other.map(drop),
            };
        }

        let updated = db::query!(
            "UPDATE surface_entries SET draft = {data}, revision = revision + 1 WHERE collection = {collection} AND slug = {slug} AND revision = {revision}"
        )
        .update()
        .await?;

        if updated == 0 { Err(Conflict.into()) } else { Ok(()) }
    }

    async fn publish(&self, collection: &str, slug: &str) -> laravel::Result<()> {
        db::query!("UPDATE surface_entries SET published = draft WHERE collection = {collection} AND slug = {slug}")
            .update()
            .await?;

        Ok(())
    }
}
