use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("expenses", |table| {
            table.id();
            table.foreign_id("user_id").constrained();
            table.date("paid_on");
            table.integer("amount").unsigned();
            table.string("note");
            table.timestamp("cancelled_at").nullable();
            table.foreign_id("cancelled_by").nullable().references("users");
            table.string("cancel_reason").nullable();
            table.timestamps();
        })
        .await
}
