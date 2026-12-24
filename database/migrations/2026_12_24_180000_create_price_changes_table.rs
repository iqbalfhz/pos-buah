use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("price_changes", |table| {
            table.id();
            table.foreign_id("product_id").constrained();
            table.foreign_id("user_id").constrained();
            // Empty on the price a product was added with.
            table.integer("previous_price").unsigned().nullable();
            table.integer("previous_wholesale_price").unsigned().nullable();
            table.integer("previous_wholesale_min_gram").unsigned().nullable();
            table.integer("price").unsigned();
            table.integer("wholesale_price").unsigned().nullable();
            table.integer("wholesale_min_gram").unsigned().nullable();
            table.integer("avg_cost").unsigned();
            table.timestamp("created_at");
        })
        .await
}
