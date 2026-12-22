use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("sales", |table| {
            table.foreign_id("customer_id").nullable().constrained();
            table.integer("customer_debt").unsigned().nullable();
        })
        .await
}
