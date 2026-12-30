use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("sales", |table| {
            // The delivered order's ongkir, part of the total but no fruit sold.
            table.integer("shipping_fee").unsigned().default(0);
        })
        .await
}
