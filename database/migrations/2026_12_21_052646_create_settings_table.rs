use laravel::db::{self, Transaction, values};

const DEFAULT_PAPER_WIDTH: &str = "58";

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("settings", |table| {
            table.id();
            table.string("business_name");
            table.string("receipt_paper_width");
            table.timestamp("updated_at");
        })
        .await?;

    // The app reads this one row everywhere, so it exists from the start.
    db::table("settings")
        .insert(values! {
            business_name: laravel::config().app.name.clone(),
            receipt_paper_width: DEFAULT_PAPER_WIDTH,
            updated_at: laravel::now(),
        })
        .await?;

    Ok(())
}
