use laravel::db::{self, Transaction, values};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("shifts", |table| {
            table.uuid("uuid").nullable().unique();
            table.boolean("is_offline").default(false);
        })
        .await?;

    db::table("shifts")
        .update(values! { uuid: db::raw!("uuid()") })
        .await?;

    tx.schema()
        .alter("shifts", |table| {
            table.uuid("uuid").change();
        })
        .await
}
