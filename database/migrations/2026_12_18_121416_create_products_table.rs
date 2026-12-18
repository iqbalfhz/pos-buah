use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("products", |table| {
            table.id();
            table.string("name").unique();
            table.string("sell_by");
            table.integer("price").unsigned();
            table.integer("wholesale_price").unsigned().nullable();
            table.integer("wholesale_min_gram").unsigned().nullable();
            table.big_integer("stock").default(0);
            table.integer("avg_cost").unsigned().default(0);
            table.boolean("is_active").default(true);
            table.timestamps();
        })
        .await
}
