use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("stock_movements", |table| {
            // Only for `masuk`: what bringing the fruit in cost (ongkos angkut), on top of `cost`.
            table.integer("transport_cost").unsigned().default(0);
        })
        .await
}
