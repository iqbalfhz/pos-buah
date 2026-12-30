use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("payrolls", |table| {
            // What the payment took off the karyawan's kasbon, on top of `deduction`.
            table.integer("advance_deduction").unsigned().default(0);
        })
        .await
}
