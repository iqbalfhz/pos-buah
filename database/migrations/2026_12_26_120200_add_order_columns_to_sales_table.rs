use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("sales", |table| {
            table.foreign_id("order_id").nullable().constrained();
            // Part of the total paid earlier, as the order's deposit.
            table.integer("deposit").unsigned().default(0);
        })
        .await
}
