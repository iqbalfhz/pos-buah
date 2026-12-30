use app::models::{Settings, User};
use laravel::model::update;
use laravel::testing::prelude::*;
use serde_json::Value;

#[laravel::test]
async fn the_customer_screen_opens_for_everyone_with_only_what_receipts_print(app: Application) -> laravel::Result<()> {
    let mut settings = Settings::current().await?;
    update!(settings {
        business_name: "Buah Segar",
        receipt_footer: "Terima kasih, datang lagi ya",
    })
    .await?;

    // The service worker keeps a copy without cookies, so it opens without internet too.
    app.get("/customer-display")
        .await
        .assert_inertia()
        .component("CustomerDisplay/Show")
        .equals("name", "Buah Segar")
        .equals("footer", "Terima kasih, datang lagi ya")
        .equals("user", Value::Null);

    let kasir = User::factory().on_shift().create().await?;
    app.get("/customer-display")
        .acting_as(&kasir)
        .await
        .assert_inertia()
        .missing("products")
        .missing("settings");

    Ok(())
}
