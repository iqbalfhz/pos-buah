use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("cash_outs", |table| {
            table.id();
            table.foreign_id("user_id").constrained();
            table.foreign_id("shift_id").constrained();
            table.string("type");
            table.integer("amount").unsigned();
            table.string("note");
            table.timestamp("cancelled_at").nullable();
            table.foreign_id("cancelled_by").nullable().references("users");
            table.string("cancel_reason").nullable();
            table.timestamps();
        })
        .await
}
