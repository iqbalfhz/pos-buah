use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("payment_checks", |table| {
            table.id();
            // Exactly one of these: the QRIS or transfer sale, order deposit, or bon payment found in the account.
            table.foreign_id("sale_id").nullable().constrained();
            table.foreign_id("order_id").nullable().constrained();
            table.foreign_id("debt_payment_id").nullable().constrained();
            table.foreign_id("checked_by").references("users");
            // Set when pemilik take the tick back. Ticking again adds a row.
            table.timestamp("unchecked_at").nullable();
            table.foreign_id("unchecked_by").nullable().references("users");
            table.timestamps();
        })
        .await
}
