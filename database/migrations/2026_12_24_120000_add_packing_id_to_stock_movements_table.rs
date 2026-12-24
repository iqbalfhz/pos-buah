use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("stock_movements", |table| {
            // Only for the fruit a packing took: the paket's row of that packing, which cancelling it finds.
            table.foreign_id("packing_id").nullable().references("stock_movements");
        })
        .await
}
