use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("products", |table| {
            // Typed at the cashier to add the product quickly.
            table.small_integer("code").unsigned().nullable().unique();
        })
        .await
}
