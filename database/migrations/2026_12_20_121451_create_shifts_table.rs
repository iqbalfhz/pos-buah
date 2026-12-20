use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("shifts", |table| {
            table.id();
            table.foreign_id("user_id").constrained();
            table.string("type");
            table.integer("opening_cash").unsigned();
            table.timestamp("opened_at");
            table.timestamp("closed_at").nullable();
            table.integer("counted_cash").unsigned().nullable();
        })
        .await
}
