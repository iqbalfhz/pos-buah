use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("sales", |table| {
            table.uuid("uuid").nullable().unique();
            table.integer("recalculated_total").unsigned().nullable();
        })
        .await
}
