use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("markdowns", |table| {
            table.id();
            table.foreign_id("product_id").constrained();
            // Per kg or paket. It runs until the store day it was set on ends.
            table.integer("price").unsigned();
            table.foreign_id("created_by").references("users");
            // Set when pemilik end it, or start another, before the day does.
            table.timestamp("ended_at").nullable();
            table.foreign_id("ended_by").nullable().references("users");
            table.timestamps();
        })
        .await
}
