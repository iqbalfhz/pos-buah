use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("payrolls", |table| {
            // Who paid. Empty for wages paid before it was noted.
            table.foreign_id("paid_by").nullable().references("users");
        })
        .await
}
