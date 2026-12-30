use laravel::db::{self, Transaction, values};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("settings", |table| {
            // QRIS and transfers taken earlier were never ticked off, so nobody is asked about them.
            table.timestamp("payment_checks_from").nullable();
        })
        .await?;

    let has_payments = db::table("sales").exists().await?
        || db::table("orders").exists().await?
        || db::table("debt_payments").exists().await?;
    if has_payments {
        db::table("settings")
            .update(values! { payment_checks_from: laravel::now() })
            .await?;
    }

    Ok(())
}
