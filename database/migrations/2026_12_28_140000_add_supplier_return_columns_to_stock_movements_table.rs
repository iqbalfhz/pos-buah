use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("stock_movements", |table| {
            // Only for fruit returned to its supplier: the stock entry it came in on.
            table.foreign_id("stock_entry_id").nullable().references("stock_movements");
            // Only for fruit returned to its supplier for cash into the drawer: that drawer's shift.
            table.foreign_id("shift_id").nullable().constrained();
        })
        .await
}
