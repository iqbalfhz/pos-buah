use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("suppliers", |table| {
            table.id();
            table.string("name").unique();
            table.string("phone").nullable();
            table.string("note").nullable();
            table.boolean("is_active").default(true);
            table.timestamps();
        })
        .await
}
