use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("users", |table| {
            table.id();
            table.string("name");
            table.string("username").unique();
            table.string("role");
            table.string("password");
            table.string("pin_hash").nullable();
            table.remember_token();
            table.timestamps();
        })
        .await
}
