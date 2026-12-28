use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("products", |table| {
            // Days the fruit stays fresh in the store. Empty means no reminder.
            table.integer("shelf_life_days").unsigned().nullable();
        })
        .await
}
