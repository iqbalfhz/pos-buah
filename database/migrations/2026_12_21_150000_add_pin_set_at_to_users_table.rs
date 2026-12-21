use laravel::db::{self, Transaction, col, values};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.timestamp("pin_set_at").nullable();
        })
        .await?;

    db::table("users")
        .filter(col("pin_hash").is_not_null())
        .update(values! { pin_set_at: laravel::now() })
        .await?;

    Ok(())
}
