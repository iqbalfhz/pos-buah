use app::actions;
use app::models::{MovementKind, Product, StockMovement, StockPayment, Supplier, User};
use laravel::model::create;
use laravel::testing::TestRequest;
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
    let budi = create!(Supplier::factory() { name: "Pak Budi" }).await?;

    for (grams, cost) in [(10_000, 200_000), (5_000, 125_000)] {
        app.post("/stock-entries")
            .acting_as(&karyawan)
            .json(json!({
                "product_id": jeruk.id,
                "quantity": grams,
                "cost": cost,
                "supplier_id": budi.id,
                "payment": "lunas",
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
async fn the_ongkos_angkut_goes_into_the_average_cost_but_is_not_owed_to_the_supplier(
    app: Application,
) -> laravel::Result<()> {
    let karyawan = User::factory().on_shift().create().await?;
    let jeruk = Product::factory().create().await?;
    let budi = Supplier::factory().create().await?;
    let entry = |cost: u32, transport_cost: Option<u32>| {
        json!({
            "product_id": jeruk.id,
            "quantity": 10_000,
            "cost": cost,
            "transport_cost": transport_cost,
            "supplier_id": budi.id,
            "payment": "tempo",
        })
    };

    app.post("/stock-entries")
        .acting_as(&karyawan)
        .json(entry(200_000, Some(20_000)))
        .await
        .assert_redirect_to("/stock-entries/create");

    // (Rp200.000 + Rp20.000 ongkos) / 10 kg.
    assert_eq!(Product::find_or_fail(jeruk.id).await?.avg_cost, 22_000);
    let hauled = movements_of(&jeruk).await?.remove(0);
    assert_eq!((hauled.cost, hauled.transport_cost), (200_000, 20_000));
    // The ongkos went to whoever hauled the fruit, so the supplier is owed the fruit alone.
    assert_eq!(budi.debt().await?, 200_000);

    // No ongkos adds nothing: (Rp22.000 x 10 kg + Rp260.000) / 20 kg.
    app.post("/stock-entries")
        .acting_as(&karyawan)
        .json(entry(260_000, None))
        .await
        .assert_redirect_to("/stock-entries/create");
    assert_eq!(Product::find_or_fail(jeruk.id).await?.avg_cost, 24_000);
    assert_eq!(movements_of(&jeruk).await?[1].transport_cost, 0);
    assert_eq!(budi.debt().await?, 460_000);

    Ok(())
}

#[laravel::test]
async fn a_stock_entry_after_negative_stock_takes_the_new_price(_app: Application) -> laravel::Result<()> {
    let budi = create!(Supplier::factory() { name: "Pak Budi" }).await?;
    let pemilik = User::factory().pemilik().create().await?;
    let jeruk = create!(Product::factory() {
        stock: -2_000,
        avg_cost: 20_000,
    })
    .await?;

    actions::stock::receive(&pemilik, jeruk.id, 5_000, 150_000, 0, &budi, StockPayment::Lunas).await?;

    let jeruk = Product::find_or_fail(jeruk.id).await?;
    assert_eq!((jeruk.stock, jeruk.avg_cost), (3_000, 30_000));

    Ok(())
}

#[laravel::test]
async fn stock_entries_count_pakets_by_the_piece(_app: Application) -> laravel::Result<()> {
    let toko_parsel = create!(Supplier::factory() { name: "Toko Parsel" }).await?;
    let pemilik = User::factory().pemilik().create().await?;
    let parsel = Product::factory().paket().create().await?;

    actions::stock::receive(&pemilik, parsel.id, 10, 400_000, 0, &toko_parsel, StockPayment::Lunas).await?;

    let parsel = Product::find_or_fail(parsel.id).await?;
    assert_eq!((parsel.stock, parsel.avg_cost), (10, 40_000));

    Ok(())
}

#[laravel::test]
async fn a_typo_that_breaks_the_average_cost_is_rejected(app: Application) -> laravel::Result<()> {
    let karyawan = User::factory().on_shift().create().await?;
    let jeruk = Product::factory().create().await?;
    let budi = Supplier::factory().create().await?;

    app.post("/stock-entries")
        .acting_as(&karyawan)
        .json(json!({
            "product_id": jeruk.id,
            "quantity": 1,
            "cost": 4_000_000_000_u32,
            "supplier_id": budi.id,
            "payment": "lunas",
        }))
        .await
        .assert_invalid(&["cost"]);

    assert_eq!(Product::find_or_fail(jeruk.id).await?.stock, 0);

    Ok(())
}

#[laravel::test]
async fn discarded_fruit_lowers_stock_but_keeps_the_average_cost(app: Application) -> laravel::Result<()> {
    let budi = create!(Supplier::factory() { name: "Pak Budi" }).await?;
    let karyawan = User::factory().on_shift().create().await?;
    let jeruk = Product::factory().create().await?;
    actions::stock::receive(&karyawan, jeruk.id, 10_000, 200_000, 0, &budi, StockPayment::Lunas).await?;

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
    let budi = create!(Supplier::factory() { name: "Pak Budi" }).await?;
    let sari = create!(Supplier::factory() { name: "Bu Sari" }).await?;
    let pemilik = User::factory().pemilik().create().await?;
    let jeruk = Product::factory().create().await?;
    let apel = Product::factory().create().await?;
    let parsel = Product::factory().paket().create().await?;
    actions::stock::receive(&pemilik, jeruk.id, 10_000, 200_000, 0, &budi, StockPayment::Lunas).await?;
    actions::stock::receive(&pemilik, apel.id, 6_000, 180_000, 0, &sari, StockPayment::Lunas).await?;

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

#[laravel::test]
async fn pemilik_count_every_active_product_on_one_page(app: Application) -> laravel::Result<()> {
    let budi = create!(Supplier::factory() { name: "Pak Budi" }).await?;
    let pemilik = User::factory().pemilik().create().await?;
    let jeruk = Product::factory().create().await?;
    actions::stock::receive(&pemilik, jeruk.id, 10_000, 150_000, 0, &budi, StockPayment::Lunas).await?;
    Product::factory().inactive().create().await?;

    app.get("/stock-counts/create")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .component("StockCounts/Create")
        .has_count("products", 1)
        .equals("products.0.stock", 10_000)
        .equals("products.0.avg_cost", 15_000);

    Ok(())
}

#[laravel::test]
async fn a_stock_count_sets_the_stock_to_what_was_weighed(app: Application) -> laravel::Result<()> {
    let budi = create!(Supplier::factory() { name: "Pak Budi" }).await?;
    let pemilik = User::factory().pemilik().create().await?;
    let jeruk = Product::factory().create().await?;
    let apel = Product::factory().create().await?;
    let parsel = Product::factory().paket().create().await?;
    let semangka = Product::factory().create().await?;
    actions::stock::receive(&pemilik, jeruk.id, 10_000, 150_000, 0, &budi, StockPayment::Lunas).await?;
    actions::stock::receive(&pemilik, apel.id, 5_000, 150_000, 0, &budi, StockPayment::Lunas).await?;
    actions::stock::receive(&pemilik, parsel.id, 3, 300_000, 0, &budi, StockPayment::Lunas).await?;
    actions::stock::receive(&pemilik, semangka.id, 8_000, 80_000, 0, &budi, StockPayment::Lunas).await?;

    // Jeruk dried out, apel had more than recorded, parsel matched, and semangka wasn't weighed.
    count(
        &app,
        &pemilik,
        &[
            (&jeruk, 10_000, "9650"),
            (&apel, 5_000, "5200"),
            (&parsel, 3, "3"),
            (&semangka, 8_000, ""),
        ],
    )
    .follow_redirects()
    .await
    .assert_inertia()
    .equals("status", "Stok opname disimpan: 2 produk berubah, 1 cocok.");

    let jeruk = Product::find_or_fail(jeruk.id).await?;
    let apel = Product::find_or_fail(apel.id).await?;
    assert_eq!((jeruk.stock, jeruk.avg_cost), (9_650, 15_000));
    assert_eq!((apel.stock, apel.avg_cost), (5_200, 30_000));
    let counted: Vec<(u64, i64, i64)> = StockMovement::query()
        .filter(StockMovement::kind.eq(MovementKind::Opname))
        .order_by(StockMovement::id)
        .get()
        .await?
        .iter()
        .map(|movement| (movement.product_id, movement.quantity, movement.cost))
        .collect();
    // Valued at the average cost: 350 g of Rp15.000/kg jeruk and 200 g of Rp30.000/kg apel.
    assert_eq!(counted, [(jeruk.id, -350, -5_250), (apel.id, 200, 6_000)]);
    for product in [&jeruk, &apel] {
        assert_stock_matches_records(product).await?;
    }
    assert_eq!(Product::find_or_fail(parsel.id).await?.stock, 3);
    assert_eq!(Product::find_or_fail(semangka.id).await?.stock, 8_000);

    Ok(())
}

#[laravel::test]
async fn stock_that_changed_while_weighing_waits_to_be_weighed_again(app: Application) -> laravel::Result<()> {
    let budi = create!(Supplier::factory() { name: "Pak Budi" }).await?;
    let pemilik = User::factory().pemilik().create().await?;
    let kasir = User::factory().on_shift().create().await?;
    let jeruk = Product::factory().create().await?;
    let apel = Product::factory().create().await?;
    actions::stock::receive(&pemilik, jeruk.id, 10_000, 150_000, 0, &budi, StockPayment::Lunas).await?;
    actions::stock::receive(&pemilik, apel.id, 5_000, 150_000, 0, &budi, StockPayment::Lunas).await?;

    // The page showed 10 kg of jeruk, then the cashier sold 1 kg before the count was saved.
    app.post("/sales")
        .acting_as(&kasir)
        .json(json!({
            "uuid": laravel::str::uuid(),
            "payment_method": "qris",
            "items": [{ "product_id": jeruk.id, "quantity": 1_000 }],
        }))
        .await
        .assert_redirect();
    count(&app, &pemilik, &[(&jeruk, 10_000, "8900"), (&apel, 5_000, "4900")])
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("recount", json!([jeruk.id]));

    assert_eq!(Product::find_or_fail(jeruk.id).await?.stock, 9_000);
    assert_eq!(Product::find_or_fail(apel.id).await?.stock, 4_900);

    Ok(())
}

#[laravel::test]
async fn stock_count_differences_count_toward_profit(app: Application) -> laravel::Result<()> {
    let budi = create!(Supplier::factory() { name: "Pak Budi" }).await?;
    let pemilik = User::factory().pemilik().create().await?;
    let jeruk = Product::factory().create().await?;
    let apel = Product::factory().create().await?;
    actions::stock::receive(&pemilik, jeruk.id, 10_000, 150_000, 0, &budi, StockPayment::Lunas).await?;
    actions::stock::receive(&pemilik, apel.id, 5_000, 150_000, 0, &budi, StockPayment::Lunas).await?;

    count(&app, &pemilik, &[(&jeruk, 10_000, "9650"), (&apel, 5_000, "5200")]).await;

    app.get("/reports")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("total.stock_difference", 6_000 - 5_250)
        .equals("total.profit", 6_000 - 5_250)
        .has_count("stock_notes", 4)
        .equals("stock_notes.2.kind", "opname")
        .equals("stock_notes.2.quantity", -350);

    Ok(())
}

#[laravel::test]
async fn a_stock_count_needs_a_weighed_product_and_a_real_scale_reading(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let jeruk = Product::factory().create().await?;

    count(&app, &pemilik, &[(&jeruk, 0, "")])
        .await
        .assert_invalid(&["counts"]);
    count(&app, &pemilik, &[(&jeruk, 0, "-5")])
        .await
        .assert_invalid(&["counts.0.counted"]);
    app.post("/stock-counts")
        .acting_as(&pemilik)
        .json(json!({ "counts": [{ "product_id": jeruk.id + 1, "recorded": 0, "counted": 100 }] }))
        .await
        .assert_invalid(&["counts.0.product_id"]);
    assert_eq!(StockMovement::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn karyawan_cannot_count_stock(app: Application) -> laravel::Result<()> {
    let karyawan = User::factory().on_shift().create().await?;
    let jeruk = Product::factory().create().await?;

    app.get("/stock-counts/create")
        .acting_as(&karyawan)
        .await
        .assert_forbidden();
    count(&app, &karyawan, &[(&jeruk, 0, "100")]).await.assert_forbidden();
    assert_eq!(Product::find_or_fail(jeruk.id).await?.stock, 0);

    Ok(())
}

/// Sends a count the way the page does: every value as text, and blank where nothing was weighed.
/// Posts a stock count of `(product, stock the page showed, what the scale said)`.
fn count(app: &Application, user: &User, counts: &[(&Product, i64, &str)]) -> TestRequest {
    let counts: Vec<_> = counts
        .iter()
        .map(|(product, recorded, counted)| {
            json!({
                "product_id": product.id.to_string(),
                "recorded": recorded.to_string(),
                "counted": counted,
            })
        })
        .collect();

    app.post("/stock-counts")
        .acting_as(user)
        .json(json!({ "counts": counts }))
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
