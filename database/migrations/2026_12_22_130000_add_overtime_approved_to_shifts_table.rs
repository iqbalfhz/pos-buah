use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    // Empty until pemilik decide, so overtime from shifts already here also waits for them.
    tx.schema()
        .alter("shifts", |table| {
            table.boolean("overtime_approved").nullable();
        })
        .await?;

    Ok(())
}
