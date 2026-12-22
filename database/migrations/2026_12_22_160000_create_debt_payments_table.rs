use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("debt_payments", |table| {
            table.id();
            table.foreign_id("customer_id").constrained();
            table.foreign_id("user_id").constrained();
            table.foreign_id("shift_id").nullable().constrained();
            table.integer("amount").unsigned();
            table.string("payment_method");
            table.integer("customer_debt").unsigned();
            table.timestamp("cancelled_at").nullable();
            table.foreign_id("cancelled_by").nullable().references("users");
            table.string("cancel_reason").nullable();
            table.timestamps();
        })
        .await
}
