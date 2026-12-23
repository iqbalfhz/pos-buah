use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("stock_movements", |table| {
            // Only for stock in: the product's average cost just before, which cancelling it puts back.
            table.integer("previous_avg_cost").unsigned().nullable();
            table.timestamp("cancelled_at").nullable();
            table.foreign_id("cancelled_by").nullable().references("users");
            table.string("cancel_reason").nullable();
        })
        .await
}
