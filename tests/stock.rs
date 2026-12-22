use app::actions;
use app::models::{MovementKind, Product, StockMovement, User};
use laravel::model::create;
use laravel::testing::prelude::*;

const MAX_PACKED_FRUITS: usize = 20;

#[laravel::test]
async fn karyawan_see_active_products_without_their_cost(app: Application) -> laravel::Result<()> {
    let karyawan = User::factory().on_shift().create().await?;
    create!(Product::factory() { avg_cost: 20_000 }).await?;
    Product::factory().inactive().create().await?;

    for (url, component) in [
        ("/stock-entries/create", "StockEntries/Create"),
        ("/stock-losses/create", "StockLosses/Create"),
    ] {
        app.get(url)
            .acting_as(&karyawan)
            .await
            .assert_inertia()
            .component(component)
            .has_count("products", 1)
            .missing("products.0.avg_cost")
            .missing("products.0.price");
    }

    Ok(())
}

#[laravel::test]
async fn pemilik_sees_the_packing_page(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;

    app.get("/packings/create")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .component("Packings/Create");

    Ok(())
}

#[laravel::test]
async fn stock_entries_update_stock_and_average_cost(app: Application) -> laravel::Result<()> {
    let karyawan = User::factory().on_shift().create().await?;
    let jeruk = Product::factory().create().await?;

    for (grams, cost) in [(10_000, 200_000), (5_000, 125_000)] {
        app.post("/stock-entries")
            .acting_as(&karyawan)
            .json(json!({
                "product_id": jeruk.id,
                "quantity": grams,
                "cost": cost,
                "supplier_name": "Pak Budi",
            }))
            .await
            .assert_redirect_to("/stock-entries/create");
    }

    let jeruk = Product::find_or_fail(jeruk.id).await?;
    assert_eq!(jeruk.stock, 15_000);
    // (Rp20.000 x 10 kg + Rp125.000) / 15 kg = Rp21.666,67, rounded to the nearest rupiah...
    assert_eq!(jeruk.avg_cost, 21_667);

    let entries = movements_of(&jeruk).await?;
    assert_eq!(entries.len(), 2);
    assert!(entries.iter().all(|entry| entry.kind == MovementKind::Masuk));
    assert!(entries.iter().all(|entry| entry.user_id == karyawan.id));
    assert_eq!(entries[1].cost, 125_000);
    assert_eq!(entries[1].supplier_name.as_deref(), Some("Pak Budi"));
    assert_stock_matches_records(&jeruk).await
}

#[laravel::test]
async fn a_stock_entry_after_negative_stock_takes_the_new_price(_app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let jeruk = create!(Product::factory() {
        stock: -2_000,
        avg_cost: 20_000,
    })
    .await?;

    actions::stock::receive(&pemilik, jeruk.id, 5_000, 150_000, "Pak Budi").await?;

    let jeruk = Product::find_or_fail(jeruk.id).await?;
    assert_eq!((jeruk.stock, jeruk.avg_cost), (3_000, 30_000));

    Ok(())
}

#[laravel::test]
async fn stock_entries_count_pakets_by_the_piece(_app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let parsel = Product::factory().paket().create().await?;

    actions::stock::receive(&pemilik, parsel.id, 10, 400_000, "Toko Parsel").await?;

    let parsel = Product::find_or_fail(parsel.id).await?;
    assert_eq!((parsel.stock, parsel.avg_cost), (10, 40_000));

    Ok(())
}

#[laravel::test]
async fn a_typo_that_breaks_the_average_cost_is_rejected(app: Application) -> laravel::Result<()> {
    let karyawan = User::factory().on_shift().create().await?;
    let jeruk = Product::factory().create().await?;

    app.post("/stock-entries")
        .acting_as(&karyawan)
        .json(json!({
            "product_id": jeruk.id,
            "quantity": 1,
            "cost": 4_000_000_000_u32,
            "supplier_name": "Pak Budi",
        }))
        .await
        .assert_invalid(&["cost"]);

    assert_eq!(Product::find_or_fail(jeruk.id).await?.stock, 0);

    Ok(())
}

#[laravel::test]
async fn discarded_fruit_lowers_stock_but_keeps_the_average_cost(app: Application) -> laravel::Result<()> {
    let karyawan = User::factory().on_shift().create().await?;
    let jeruk = Product::factory().create().await?;
    actions::stock::receive(&karyawan, jeruk.id, 10_000, 200_000, "Pak Budi").await?;

    app.post("/stock-losses")
        .acting_as(&karyawan)
        .json(json!({ "product_id": jeruk.id, "quantity": 1_500, "reason": "busuk" }))
        .await
        .assert_redirect_to("/stock-losses/create");

    let jeruk = Product::find_or_fail(jeruk.id).await?;
    assert_eq!((jeruk.stock, jeruk.avg_cost), (8_500, 20_000));

    let loss = movements_of(&jeruk).await?.pop().expect("the loss should be recorded");
    assert_eq!(loss.kind, MovementKind::Terbuang);
    assert_eq!((loss.quantity, loss.cost), (-1_500, -30_000));
    assert_eq!(loss.note.as_deref(), Some("busuk"));
    assert_stock_matches_records(&jeruk).await
}

#[laravel::test]
async fn a_loss_needs_a_known_reason(app: Application) -> laravel::Result<()> {
    let karyawan = User::factory().on_shift().create().await?;
    let jeruk = Product::factory().create().await?;

    app.post("/stock-losses")
        .acting_as(&karyawan)
        .json(json!({ "product_id": jeruk.id, "quantity": 500, "reason": "hilang" }))
        .await
        .assert_invalid(&["reason"]);

    Ok(())
}

#[laravel::test]
async fn packing_moves_the_fruits_cost_into_the_pakets(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let jeruk = Product::factory().create().await?;
    let apel = Product::factory().create().await?;
    let parsel = Product::factory().paket().create().await?;
    actions::stock::receive(&pemilik, jeruk.id, 10_000, 200_000, "Pak Budi").await?;
    actions::stock::receive(&pemilik, apel.id, 6_000, 180_000, "Bu Sari").await?;

    app.post("/packings")
        .acting_as(&pemilik)
        .json(json!({
            "product_id": parsel.id,
            "quantity": 5,
            "fruits": [
                { "product_id": jeruk.id, "grams": 3_000 },
                { "product_id": apel.id, "grams": 3_000 },
            ],
        }))
        .await
        .assert_redirect_to("/packings/create");

    let jeruk = Product::find_or_fail(jeruk.id).await?;
    let apel = Product::find_or_fail(apel.id).await?;
    let parsel = Product::find_or_fail(parsel.id).await?;
    assert_eq!((jeruk.stock, jeruk.avg_cost), (7_000, 20_000));
    assert_eq!((apel.stock, apel.avg_cost), (3_000, 30_000));
    // (3 kg x Rp20.000 + 3 kg x Rp30.000) / 5 pakets...
    assert_eq!((parsel.stock, parsel.avg_cost), (5, 30_000));

    let packed = movements_of(&parsel)
        .await?
        .pop()
        .expect("the packing should be recorded");
    assert_eq!(packed.kind, MovementKind::Packing);
    assert_eq!((packed.quantity, packed.cost), (5, 150_000));

    for product in [&jeruk, &apel, &parsel] {
        assert_stock_matches_records(product).await?;
    }

    Ok(())
}

#[laravel::test]
async fn packing_needs_a_paket_and_weighed_fruit(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let jeruk = Product::factory().create().await?;
    let parsel = Product::factory().paket().create().await?;

    app.post("/packings")
        .acting_as(&pemilik)
        .json(json!({
            "product_id": jeruk.id,
            "quantity": 5,
            "fruits": [{ "product_id": jeruk.id, "grams": 3_000 }],
        }))
        .await
        .assert_invalid(&["product_id"]);

    app.post("/packings")
        .acting_as(&pemilik)
        .json(json!({
            "product_id": parsel.id,
            "quantity": 5,
            "fruits": [
                { "product_id": jeruk.id, "grams": 3_000 },
                { "product_id": parsel.id, "grams": 1 },
            ],
        }))
        .await
        .assert_invalid(&["fruits.1.product_id"]);

    assert_eq!(Product::find_or_fail(jeruk.id).await?.stock, 0);
    assert!(movements_of(&jeruk).await?.is_empty());

    Ok(())
}

#[laravel::test]
async fn packing_takes_at_most_20_fruits(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let jeruk = Product::factory().create().await?;
    let parsel = Product::factory().paket().create().await?;
    let fruit = json!({ "product_id": jeruk.id, "grams": 100 });

    app.post("/packings")
        .acting_as(&pemilik)
        .json(json!({
            "product_id": parsel.id,
            "quantity": 1,
            "fruits": vec![fruit; MAX_PACKED_FRUITS + 1],
        }))
        .await
        .assert_invalid(&["fruits"]);

    assert!(movements_of(&jeruk).await?.is_empty());

    Ok(())
}

#[laravel::test]
async fn karyawan_cannot_pack(app: Application) -> laravel::Result<()> {
    let karyawan = User::factory().on_shift().create().await?;
    let jeruk = Product::factory().create().await?;
    let parsel = Product::factory().paket().create().await?;

    app.get("/packings/create")
        .acting_as(&karyawan)
        .await
        .assert_forbidden();
    app.post("/packings")
        .acting_as(&karyawan)
        .json(json!({
            "product_id": parsel.id,
            "quantity": 1,
            "fruits": [{ "product_id": jeruk.id, "grams": 1_000 }],
        }))
        .await
        .assert_forbidden();

    Ok(())
}

async fn movements_of(product: &Product) -> laravel::Result<Vec<StockMovement>> {
    StockMovement::query()
        .filter(StockMovement::product_id.eq(product.id))
        .order_by(StockMovement::id)
        .get()
        .await
}

async fn assert_stock_matches_records(product: &Product) -> laravel::Result<()> {
    let recorded: i64 = movements_of(product)
        .await?
        .iter()
        .map(|movement| movement.quantity)
        .sum();

    assert_eq!(
        product.stock, recorded,
        "stock of {} should match its records",
        product.name
    );

    Ok(())
}
