use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("advances", |table| {
            table.id();
            // The karyawan who borrowed it.
            table.foreign_id("user_id").constrained();
            table.foreign_id("recorded_by").references("users");
            // The drawer it left. Empty when it was paid from outside the drawer.
            table.foreign_id("shift_id").nullable().constrained();
            table.integer("amount").unsigned();
            table.string("note").nullable();
            table.timestamp("cancelled_at").nullable();
            table.foreign_id("cancelled_by").nullable().references("users");
            table.string("cancel_reason").nullable();
            table.timestamps();
        })
        .await
}
