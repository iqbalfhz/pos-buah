use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("sale_items", |table| {
            // Sold at an obral price rather than the usual one.
            table.boolean("is_markdown").default(false);
        })
        .await
}
