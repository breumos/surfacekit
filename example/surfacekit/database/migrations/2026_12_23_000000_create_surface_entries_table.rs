use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("surface_entries", |table| {
            table.id();
            table.string("collection");
            table.string("slug");
            table.json("draft");
            table.json("published").nullable();
            table.big_integer("revision");
            table.unique(["collection", "slug"]);
        })
        .await
}
