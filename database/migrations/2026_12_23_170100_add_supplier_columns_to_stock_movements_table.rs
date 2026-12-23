use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("stock_movements", |table| {
            table.foreign_id("supplier_id").nullable().constrained();
            // Bought on credit (tempo): the store owes the supplier its cost.
            table.boolean("on_credit").default(false);
        })
        .await
}
