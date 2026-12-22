use laravel::db::Transaction;

/// Two weeks, so customers who settle up every week or two aren't flagged.
const DEFAULT_REMINDER_DAYS: u32 = 14;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("settings", |table| {
            table
                .integer("debt_reminder_days")
                .unsigned()
                .nullable()
                .default(DEFAULT_REMINDER_DAYS);
        })
        .await
}
