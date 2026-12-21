use app::models::{Product, User};
use laravel::str;
use laravel::testing::prelude::*;

#[laravel::test]
async fn pemilik_change_the_name_and_paper_width(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().on_shift().create().await?;
    let parsel = Product::factory().paket().create().await?;

    app.put("/settings")
        .acting_as(&pemilik)
        .json(json!({ "business_name": "Buah Segar Iqbal", "receipt_paper_width": "80" }))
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
        .equals("name", "Buah Segar Iqbal")
        .equals("paper_width", "80");

    Ok(())
}

#[laravel::test]
async fn receipts_start_on_58_mm_paper(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;

    app.get("/settings/edit")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("settings.business_name", laravel::config().app.name.as_str())
        .equals("settings.receipt_paper_width", "58");

    Ok(())
}

#[laravel::test]
async fn settings_need_a_name_and_a_known_paper_width(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;

    app.put("/settings")
        .acting_as(&pemilik)
        .json(json!({ "business_name": " ", "receipt_paper_width": "70" }))
        .await
        .assert_invalid(&["business_name", "receipt_paper_width"]);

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
