use laravel::db::{self, Transaction, values};

const DEFAULT_FOOTER: &str = "Terima kasih";

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("settings", |table| {
            table.string("address").nullable();
            table.string("phone").nullable();
            table.string("social_media").nullable();
            table.string("receipt_footer").nullable();
            table.integer("tax_percent").unsigned().default(0);
            table.integer("max_discount_percent").unsigned().default(0);
        })
        .await?;
    db::table("settings")
        .update(values! { receipt_footer: DEFAULT_FOOTER })
        .await?;

    tx.schema()
        .alter("sales", |table| {
            table.integer("tax_percent").unsigned().default(0);
            table.integer("tax").unsigned().default(0);
        })
        .await?;

    tx.schema()
        .alter("sale_items", |table| {
            table.integer("discount").unsigned().default(0);
        })
        .await
}
