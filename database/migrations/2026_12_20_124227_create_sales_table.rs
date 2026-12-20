use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("sales", |table| {
            table.id();
            table.string("number").unique();
            table.foreign_id("shift_id").constrained();
            table.foreign_id("user_id").constrained();
            table.integer("total").unsigned();
            table.string("payment_method");
            table.integer("paid_amount").unsigned();
            table.integer("change_amount").unsigned();
            table.boolean("is_offline").default(false);
            table.boolean("needs_review").default(false);
            table.timestamp("voided_at").nullable();
            table.timestamps();
        })
        .await
}
