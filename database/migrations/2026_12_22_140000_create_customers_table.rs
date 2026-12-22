use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("customers", |table| {
            table.id();
            table.string("name").unique();
            table.string("phone").nullable();
            table.string("note").nullable();
            // Empty means no limit.
            table.integer("debt_limit").unsigned().nullable();
            table.boolean("is_active").default(true);
            table.timestamps();
        })
        .await
}
