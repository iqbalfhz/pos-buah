use laravel::db::Transaction;

/// Enough warning to buy more fruit before it runs out.
const DEFAULT_REMINDER_DAYS: u32 = 2;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("settings", |table| {
            table
                .integer("stock_reminder_days")
                .unsigned()
                .nullable()
                .default(DEFAULT_REMINDER_DAYS);
        })
        .await
}
