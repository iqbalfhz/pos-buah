use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("sales", |table| {
            // Paid in cash when the rest went by QRIS or transfer (bayar campuran).
            table.integer("cash_part").unsigned().default(0);
        })
        .await
}
