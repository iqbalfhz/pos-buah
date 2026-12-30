use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("sale_items", |table| {
            // The line's share of the potongan per struk, taken off after its own `discount`.
            table.integer("cart_discount").unsigned().default(0);
        })
        .await
}
