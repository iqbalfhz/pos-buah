use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("orders", |table| {
            table.id();
            table.string("customer_name");
            table.string("phone").nullable();
            table.date("pickup_on");
            table.string("note").nullable();
            table.integer("tax_percent").unsigned();
            table.integer("tax").unsigned();
            table.integer("total").unsigned();
            table.integer("deposit").unsigned();
            // Empty without a deposit.
            table.string("deposit_method").nullable();
            // The shift whose drawer took a cash deposit.
            table.foreign_id("shift_id").nullable().constrained();
            table.foreign_id("user_id").constrained();
            table.timestamp("cancelled_at").nullable();
            table.foreign_id("cancelled_by").nullable().references("users");
            table.string("cancel_reason").nullable();
            table.string("deposit_outcome").nullable();
            // The shift whose drawer paid a refunded deposit back.
            table.foreign_id("refund_shift_id").nullable().references("shifts");
            table.timestamps();
        })
        .await
}
