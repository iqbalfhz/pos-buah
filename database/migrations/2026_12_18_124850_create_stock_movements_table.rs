use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("stock_movements", |table| {
            table.id();
            table.foreign_id("product_id").constrained();
            table.foreign_id("user_id").constrained();
            table.string("type");
            table.big_integer("quantity");
            table.big_integer("cost");
            table.string("supplier_name").nullable();
            table.string("note").nullable();
            table.timestamps();
        })
        .await
}
