use laravel::db::Transaction;

/// Stock entries used to take a typed supplier name. Each name becomes a supplier, matched the way
/// MySQL compares names (ignoring case), and every entry points at its supplier. Old entries stay
/// paid, since nothing recorded a debt before.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        "INSERT INTO suppliers (name, is_active, created_at, updated_at)
         SELECT MIN(TRIM(supplier_name)), TRUE, UTC_TIMESTAMP(6), UTC_TIMESTAMP(6)
         FROM stock_movements
         WHERE TRIM(supplier_name) <> ''
         GROUP BY TRIM(supplier_name)",
    )
    .statement()
    .await?;

    tx.query(
        "UPDATE stock_movements
         JOIN suppliers ON suppliers.name = TRIM(stock_movements.supplier_name)
         SET stock_movements.supplier_id = suppliers.id",
    )
    .statement()
    .await?;

    Ok(())
}
