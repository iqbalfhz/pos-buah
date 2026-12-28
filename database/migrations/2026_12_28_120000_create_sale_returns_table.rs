use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("sale_returns", |table| {
            table.id();
            table.foreign_id("sale_id").constrained();
            table.foreign_id("user_id").constrained();
            // The shift whose drawer paid cash back.
            table.foreign_id("shift_id").nullable().constrained();
            table.integer("refund").unsigned();
            table.integer("tax").unsigned();
            table.string("reason");
            table.timestamps();
        })
        .await
}
