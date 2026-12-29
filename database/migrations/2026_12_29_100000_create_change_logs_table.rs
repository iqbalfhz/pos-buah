use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("change_logs", |table| {
            table.id();
            // Who made the change.
            table.foreign_id("user_id").constrained();
            table.string("subject");
            // The settings, account, or product changed, and its name right after.
            table.foreign_id("subject_id");
            table.string("subject_name");
            table.boolean("is_new");
            // What changed, written out the way the page shows it. Never a password or PIN.
            table.json("changes");
            table.timestamp("created_at");
        })
        .await
}
