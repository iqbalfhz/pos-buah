use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("orders", |table| {
            // Brought by the store's courier instead of picked up.
            table.boolean("is_delivery").default(false);
            table.string("delivery_address").nullable();
            // Like "sekitar 10.00". Empty when any time that day will do.
            table.string("delivery_time").nullable();
            // Ongkir, part of the total but not taxed.
            table.integer("shipping_fee").unsigned().default(0);
        })
        .await
}
