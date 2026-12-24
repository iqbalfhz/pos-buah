use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("payrolls", |table| {
            table.timestamp("cancelled_at").nullable();
            table.foreign_id("cancelled_by").nullable().references("users");
            table.string("cancel_reason").nullable();
        })
        .await
}
