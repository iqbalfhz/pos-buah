use app::models::{Product, User};
use laravel::str;
use laravel::testing::prelude::*;
use serde_json::Value;

#[laravel::test]
async fn pemilik_change_what_receipts_say(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().on_shift().create().await?;
    let parsel = Product::factory().paket().create().await?;

    app.put("/settings")
        .acting_as(&pemilik)
        .json(json!({
            "business_name": "Buah Segar Iqbal",
            "address": "Jl. Pasar Minggu No. 8",
            "phone": "0812-0000-0000",
            "social_media": "",
            "receipt_footer": "Terima kasih\nBuah yang sudah dibeli tidak bisa ditukar",
            "receipt_paper_width": "80",
            "tax_percent": 0,
            "max_discount_percent": 10,
        }))
        .await
        .assert_redirect_to("/settings/edit");
    app.get("/settings/edit")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .component("Settings/Edit")
        .equals("name", "Buah Segar Iqbal")
        .equals("settings.receipt_paper_width", "80");

    let sale = app
        .post("/sales")
        .acting_as(&pemilik)
        .json(json!({
            "uuid": str::uuid(),
            "payment_method": "qris",
            "items": [{ "product_id": parsel.id, "quantity": 1 }],
        }))
        .await;
    let receipt = sale
        .header("location")
        .expect("a sale should lead to its receipt")
        .to_owned();
    app.get(receipt)
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("settings.business_name", "Buah Segar Iqbal")
        .equals("settings.address", "Jl. Pasar Minggu No. 8")
        .equals("settings.phone", "0812-0000-0000")
        .equals("settings.social_media", Value::Null)
        .equals(
            "settings.receipt_footer",
            "Terima kasih\nBuah yang sudah dibeli tidak bisa ditukar",
        )
        .equals("settings.receipt_paper_width", "80");

    Ok(())
}

#[laravel::test]
async fn settings_start_without_tax_or_karyawan_discounts(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;

    app.get("/settings/edit")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("settings.business_name", laravel::config().app.name.as_str())
        .equals("settings.receipt_footer", "Terima kasih")
        .equals("settings.receipt_paper_width", "58")
        .equals("settings.tax_percent", 0)
        .equals("settings.max_discount_percent", 0);

    Ok(())
}

#[laravel::test]
async fn impossible_settings_are_rejected(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;

    app.put("/settings")
        .acting_as(&pemilik)
        .json(json!({
            "business_name": " ",
            "receipt_paper_width": "70",
            "tax_percent": 101,
            "max_discount_percent": 101,
        }))
        .await
        .assert_invalid(&[
            "business_name",
            "receipt_paper_width",
            "tax_percent",
            "max_discount_percent",
        ]);

    Ok(())
}

#[laravel::test]
async fn karyawan_cannot_change_settings(app: Application) -> laravel::Result<()> {
    let karyawan = User::factory().on_shift().create().await?;

    app.get("/settings/edit").acting_as(&karyawan).await.assert_forbidden();
    app.put("/settings")
        .acting_as(&karyawan)
        .json(json!({ "business_name": "Toko Saya", "receipt_paper_width": "80" }))
        .await
        .assert_forbidden();

    Ok(())
}
