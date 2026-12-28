use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("order_items", |table| {
            table.id();
            table.foreign_id("order_id").constrained();
            table.foreign_id("product_id").constrained();
            table.string("product_name");
            table.string("sell_by");
            table.integer("price").unsigned();
            table.integer("quantity").unsigned();
            table.integer("discount").unsigned();
            table.integer("subtotal").unsigned();
        })
        .await
}
