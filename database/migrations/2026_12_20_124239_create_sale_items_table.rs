use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("sale_items", |table| {
            table.id();
            table.foreign_id("sale_id").constrained();
            table.foreign_id("product_id").constrained();
            table.string("product_name");
            table.string("sell_by");
            table.integer("price").unsigned();
            table.integer("cost").unsigned();
            table.integer("quantity").unsigned();
            table.integer("subtotal").unsigned();
        })
        .await
}
