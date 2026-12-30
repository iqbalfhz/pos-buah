use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("shifts", |table| {
            // How many of each note and coin the counted drawer held. Empty for shifts counted as one sum.
            table.json("cash_count").nullable();
        })
        .await
}
