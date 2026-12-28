use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("sale_return_items", |table| {
            table.id();
            table.foreign_id("sale_return_id").constrained();
            table.foreign_id("sale_item_id").constrained();
            table.integer("quantity").unsigned();
            table.integer("subtotal").unsigned();
            table.big_integer("cost");
            table.boolean("discarded");
        })
        .await
}
