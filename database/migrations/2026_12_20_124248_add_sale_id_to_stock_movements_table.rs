use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("stock_movements", |table| {
            table.foreign_id("sale_id").nullable().constrained();
        })
        .await
}
