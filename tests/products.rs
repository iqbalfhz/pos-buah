use app::models::{Product, SellBy, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn karyawan_cannot_manage_products(app: Application) -> laravel::Result<()> {
    let karyawan = User::factory().on_shift().create().await?;
    let product = Product::factory().create().await?;

    app.get("/products").acting_as(&karyawan).await.assert_forbidden();
    app.get("/products/create")
        .acting_as(&karyawan)
        .await
        .assert_forbidden();
    app.post("/products")
        .acting_as(&karyawan)
        .form([("name", "Jeruk"), ("sell_by", "berat"), ("price", "30000")])
        .await
        .assert_forbidden();
    app.get(format!("/products/{}/edit", product.id))
        .acting_as(&karyawan)
        .await
        .assert_forbidden();
    app.put(format!("/products/{}", product.id))
        .acting_as(&karyawan)
        .form([("name", "Ganti"), ("is_active", "1")])
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn pemilik_searches_products_by_name(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    create!(Product::factory() { name: "Jeruk Medan" }).await?;
    create!(Product::factory() { name: "Apel Malang" }).await?;

    app.get("/products?search=jeruk")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .component("Products/Index")
        .has_count("products", 1)
        .equals("products.0.name", "Jeruk Medan");

    Ok(())
}

#[laravel::test]
async fn pemilik_adds_a_product(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;

    app.post("/products")
        .acting_as(&pemilik)
        .form([("name", "Jeruk Medan"), ("sell_by", "berat"), ("price", "32000")])
        .await
        .assert_redirect_to("/products");

    let product = Product::first_where(Product::name.eq("Jeruk Medan"))
        .await?
        .expect("the product should be created");

    assert_eq!(product.sell_by, SellBy::Berat);
    assert_eq!(product.price, 32_000);
    assert_eq!(product.stock, 0);
    assert!(product.is_active);

    Ok(())
}

#[laravel::test]
async fn product_names_are_unique(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    create!(Product::factory() { name: "Jeruk Medan" }).await?;

    app.post("/products")
        .acting_as(&pemilik)
        .form([("name", "jeruk medan"), ("sell_by", "paket"), ("price", "45000")])
        .await
        .assert_invalid(&["name"]);

    Ok(())
}

#[laravel::test]
async fn pemilik_renames_deactivates_and_reactivates_a_product(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let product = create!(Product::factory() { name: "Jeruk" }).await?;
    let url = format!("/products/{}", product.id);

    app.put(&url)
        .acting_as(&pemilik)
        .form([("name", "Jeruk Pontianak")])
        .await
        .assert_redirect_to("/products");

    let product = Product::find_or_fail(product.id).await?;
    assert_eq!(product.name, "Jeruk Pontianak");
    assert!(!product.is_active);

    app.put(&url)
        .acting_as(&pemilik)
        .form([("name", "Jeruk Pontianak"), ("is_active", "1")])
        .await
        .assert_redirect_to("/products");

    assert!(Product::find_or_fail(product.id).await?.is_active);

    Ok(())
}

#[laravel::test]
async fn products_keep_one_to_ninety_days_their_fruit_stays_fresh_or_none(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let add = |shelf_life_days: &'static str| {
        app.post("/products").acting_as(&pemilik).form([
            ("name", "Pisang"),
            ("sell_by", "berat"),
            ("price", "24000"),
            ("shelf_life_days", shelf_life_days),
        ])
    };

    add("0").await.assert_invalid(&["shelf_life_days"]);
    add("91").await.assert_invalid(&["shelf_life_days"]);
    add("4").await.assert_redirect_to("/products");
    let pisang = Product::first_where(Product::name.eq("Pisang"))
        .await?
        .expect("the product should be created");
    assert_eq!(pisang.shelf_life_days, Some(4));

    let url = format!("/products/{}", pisang.id);
    let save = |shelf_life_days: &'static str| {
        app.put(&url).acting_as(&pemilik).json(json!({
            "name": "Pisang",
            "is_active": true,
            "shelf_life_days": shelf_life_days,
        }))
    };
    save("0").await.assert_invalid(&["shelf_life_days"]);
    save("91").await.assert_invalid(&["shelf_life_days"]);
    save("90").await.assert_redirect_to("/products");
    assert_eq!(Product::find_or_fail(pisang.id).await?.shelf_life_days, Some(90));
    save("").await.assert_redirect_to("/products");
    assert_eq!(Product::find_or_fail(pisang.id).await?.shelf_life_days, None);

    Ok(())
}

#[laravel::test]
async fn products_take_a_quick_code_of_up_to_four_digits_no_other_product_has(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    create!(Product::factory() { name: "Jeruk", code: 12_u16 }).await?;
    // A product taken off sale keeps its code, so its labels never point at another fruit.
    create!(Product::factory().inactive() { name: "Salak", code: 30_u16 }).await?;
    let add = |code: &'static str| {
        app.post("/products").acting_as(&pemilik).form([
            ("name", "Pisang"),
            ("sell_by", "berat"),
            ("price", "24000"),
            ("code", code),
        ])
    };

    for taken_or_wrong in ["0", "10000", "12", "30"] {
        add(taken_or_wrong).await.assert_invalid(&["code"]);
    }
    add("7").await.assert_redirect_to("/products");
    let pisang = Product::first_where(Product::name.eq("Pisang"))
        .await?
        .expect("the product should be created");
    assert_eq!(pisang.code, Some(7));
    app.get("/products?search=pisang")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("products.0.code", 7);

    let url = format!("/products/{}", pisang.id);
    let save = |code: &'static str| {
        app.put(&url)
            .acting_as(&pemilik)
            .json(json!({ "name": "Pisang", "is_active": true, "code": code }))
    };
    save("0").await.assert_invalid(&["code"]);
    save("12").await.assert_invalid(&["code"]);
    save("7").await.assert_redirect_to("/products");
    save("9999").await.assert_redirect_to("/products");
    assert_eq!(Product::find_or_fail(pisang.id).await?.code, Some(9999));
    save("").await.assert_redirect_to("/products");
    assert_eq!(Product::find_or_fail(pisang.id).await?.code, None);

    Ok(())
}
