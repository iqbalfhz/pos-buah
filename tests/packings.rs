use app::actions;
use app::actions::stock::{FruitPortion, StockCount};
use app::models::{MovementKind, Product, STORE_TIMEZONE, StockMovement, StockPayment, Supplier, User};
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::{ZonedDateTime, civil};

const REASON: &str = "Salah jumlah, harusnya 4 paket";

#[laravel::test]
async fn the_packing_page_lists_todays_packings(app: Application) -> laravel::Result<()> {
    let budi = Supplier::factory().create().await?;
    let pemilik = User::factory().pemilik().create().await?;
    let jeruk = fruit_in_stock(20_000).await?;
    let apel = fruit_in_stock(30_000).await?;
    let parsel = paket_in_stock().await?;

    app.travel_to(store_time(23, 21, 0));
    pack(&pemilik, &parsel, 1, &[(&jeruk, 500)]).await?;
    app.travel_to(store_time(24, 9, 0));
    pack(&pemilik, &parsel, 1, &[(&apel, 600)]).await?;
    app.travel_to(store_time(24, 10, 0));
    let packing = pack(&pemilik, &parsel, 5, &[(&jeruk, 3_000), (&apel, 3_000)]).await?;
    // Other changes to the stock aren't packings, whether they add stock or take it away.
    actions::stock::receive(&pemilik, jeruk.id, 1_000, 20_000, 0, &budi, StockPayment::Lunas).await?;
    actions::stock::discard(&pemilik, jeruk.id, 100, "busuk").await?;

    // Only today's, newest first, each with the fruit it took.
    app.get("/packings/create")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .component("Packings/Create")
        .has_count("packings", 2)
        .equals("packings.0.id", packing.id)
        .equals("packings.0.product_name", parsel.name.as_str())
        .equals("packings.0.quantity", 5)
        .equals("packings.0.cost", 150_000)
        .equals("packings.0.user_name", pemilik.name.as_str())
        .equals("packings.0.cancelled_at", json!(null))
        .equals(
            "packings.0.fruits",
            json!([
                { "product_name": jeruk.name, "sell_by": "berat", "quantity": -3_000, "cost": -60_000 },
                { "product_name": apel.name, "sell_by": "berat", "quantity": -3_000, "cost": -90_000 },
            ]),
        )
        .equals("packings.1.fruits.0.quantity", -600);

    Ok(())
}

#[laravel::test]
async fn cancelling_a_packing_puts_the_fruit_back(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let jeruk = fruit_in_stock(20_000).await?;
    let apel = fruit_in_stock(30_000).await?;
    let parsel = paket_in_stock().await?;
    let packing = pack(&pemilik, &parsel, 5, &[(&jeruk, 3_000), (&apel, 3_000)]).await?;
    // (2 x Rp25.000 + Rp150.000) / 7 pakets.
    assert_eq!(stock_and_cost(&parsel).await?, (7, 28_571));

    cancel(&app, &pemilik, &packing, "  ")
        .await
        .assert_invalid_messages(&[("reason", "Tulis alasan pembatalan.")]);
    cancel(&app, &pemilik, &packing, REASON)
        .await
        .assert_redirect_to(format!("/packings/{}", packing.id));

    // The fruit comes back at the cost it left with, and the pakets take their average cost back.
    assert_eq!(stock_and_cost(&jeruk).await?, (6_000, 20_000));
    assert_eq!(stock_and_cost(&apel).await?, (6_000, 30_000));
    assert_eq!(stock_and_cost(&parsel).await?, (2, 25_000));

    let mut undone = movements_of_kind(MovementKind::BatalPacking).await?;
    undone.sort_by_key(|movement| movement.product_id);
    let changes: Vec<(u64, i64, i64)> = undone
        .iter()
        .map(|movement| (movement.product_id, movement.quantity, movement.cost))
        .collect();
    assert_eq!(
        changes,
        [
            (jeruk.id, 3_000, 60_000),
            (apel.id, 3_000, 90_000),
            (parsel.id, -5, -150_000)
        ]
    );
    for movement in &undone {
        assert_eq!(movement.user_id, pemilik.id);
        assert_eq!(movement.note.as_deref(), Some(REASON));
    }
    // Every row of the packing is marked, so the stock forecast leaves its fruit out too.
    let packed = movements_of_kind(MovementKind::Packing).await?;
    assert_eq!(packed.len(), 3);
    for movement in &packed {
        assert!(movement.cancelled_at.is_some());
        assert_eq!(movement.cancelled_by, Some(pemilik.id));
        assert_eq!(movement.cancel_reason.as_deref(), Some(REASON));
    }

    // A packing is cancelled once.
    cancel(&app, &pemilik, &packing, "Lagi")
        .await
        .assert_invalid_messages(&[("reason", "sudah dibatalkan")]);
    assert_eq!(stock_and_cost(&parsel).await?, (2, 25_000));
    app.get(format!("/packings/{}", packing.id))
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .component("Packings/Show")
        .equals("packing.id", packing.id)
        .has_count("packing.fruits", 2)
        .equals("cancelling.by", pemilik.name.as_str())
        .equals("cancelling.reason", REASON)
        .equals("can_cancel", false);

    Ok(())
}

#[laravel::test]
async fn pakets_sold_or_thrown_away_since_still_come_out(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let jeruk = fruit_in_stock(20_000).await?;
    let parsel = paket_in_stock().await?;
    let packing = pack(&pemilik, &parsel, 3, &[(&jeruk, 3_000)]).await?;
    actions::stock::discard(&pemilik, parsel.id, 4, "rusak").await?;

    cancel(&app, &pemilik, &packing, REASON).await.assert_redirect();

    // All three pakets come out, so the stock goes below zero until pemilik pack again. The average
    // cost already holds what happened since, so it stays.
    assert_eq!(stock_and_cost(&parsel).await?, (-2, 22_000));
    assert_eq!(stock_and_cost(&jeruk).await?, (6_000, 20_000));

    Ok(())
}

#[laravel::test]
async fn karyawan_cannot_see_or_cancel_a_packing(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let karyawan = User::factory().on_shift().create().await?;
    let jeruk = fruit_in_stock(20_000).await?;
    let parsel = paket_in_stock().await?;
    let packing = pack(&pemilik, &parsel, 1, &[(&jeruk, 500)]).await?;

    app.get(format!("/packings/{}", packing.id))
        .acting_as(&karyawan)
        .await
        .assert_forbidden();
    cancel(&app, &karyawan, &packing, REASON).await.assert_forbidden();
    assert_eq!(stock_and_cost(&parsel).await?.0, 3);

    Ok(())
}

#[laravel::test]
async fn only_todays_packings_can_be_cancelled(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let jeruk = fruit_in_stock(20_000).await?;
    let parsel = paket_in_stock().await?;
    app.travel_to(store_time(23, 23, 50));
    let packing = pack(&pemilik, &parsel, 1, &[(&jeruk, 500)]).await?;

    assert_can_cancel(&app, &pemilik, &packing, true).await;

    // A new store day began at midnight WIB, and a past day's stock notes stay as they are.
    app.travel_to(store_time(24, 0, 10));
    assert_can_cancel(&app, &pemilik, &packing, false).await;
    cancel(&app, &pemilik, &packing, REASON).await.assert_forbidden();
    assert_eq!(stock_and_cost(&parsel).await?.0, 3);

    Ok(())
}

#[laravel::test]
async fn a_stock_count_after_the_packing_keeps_it(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let jeruk = fruit_in_stock(20_000).await?;
    let apel = fruit_in_stock(30_000).await?;
    let mangga = fruit_in_stock(25_000).await?;
    let parsel = paket_in_stock().await?;
    count(&pemilik, &jeruk, 5_900).await?;
    let counted_before = pack(&pemilik, &parsel, 1, &[(&jeruk, 500)]).await?;
    // Only a later count of the packing's own products matters.
    count(&pemilik, &mangga, 5_900).await?;

    cancel(&app, &pemilik, &counted_before, REASON).await.assert_redirect();
    assert_eq!(stock_and_cost(&jeruk).await?.0, 5_900);

    // The count already set the stock to what was weighed, for one of the fruit or for the pakets.
    let fruit_counted = pack(&pemilik, &parsel, 1, &[(&jeruk, 500), (&apel, 500)]).await?;
    count(&pemilik, &apel, 5_000).await?;
    assert_kept_by_count(&app, &pemilik, &fruit_counted).await?;

    let paket_counted = pack(&pemilik, &parsel, 1, &[(&jeruk, 500)]).await?;
    count(&pemilik, &parsel, 3).await?;
    assert_kept_by_count(&app, &pemilik, &paket_counted).await?;

    assert_eq!(stock_and_cost(&jeruk).await?.0, 4_900);

    Ok(())
}

#[laravel::test]
async fn only_packings_are_shown_and_cancelled_here(app: Application) -> laravel::Result<()> {
    let budi = Supplier::factory().create().await?;
    let pemilik = User::factory().pemilik().create().await?;
    let jeruk = fruit_in_stock(20_000).await?;
    let parsel = paket_in_stock().await?;
    let packing = pack(&pemilik, &parsel, 1, &[(&jeruk, 500)]).await?;
    // The fruit's side of the packing isn't a packing of its own.
    let packed_fruit = StockMovement::query()
        .filter(StockMovement::packing_id.eq(packing.id))
        .first_or_fail()
        .await?;
    actions::stock::receive(&pemilik, jeruk.id, 1_000, 20_000, 0, &budi, StockPayment::Lunas).await?;
    let entry = latest_movement().await?;
    actions::stock::discard(&pemilik, jeruk.id, 100, "busuk").await?;
    let loss = latest_movement().await?;

    for movement in [&packed_fruit, &entry, &loss] {
        app.get(format!("/packings/{}", movement.id))
            .acting_as(&pemilik)
            .await
            .assert_not_found();
        cancel(&app, &pemilik, movement, REASON).await.assert_not_found();
    }

    assert_eq!(stock_and_cost(&jeruk).await?.0, 6_400);
    assert!(StockMovement::find_or_fail(packing.id).await?.cancelled_at.is_none());

    Ok(())
}

#[laravel::test]
async fn packings_recorded_before_cancelling_stay(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let parsel = paket_in_stock().await?;
    // Back then the fruit's rows didn't name their packing, so what to put back is unknown.
    let packing = create!(StockMovement {
        product_id: parsel.id,
        user_id: pemilik.id,
        kind: MovementKind::Packing,
        quantity: 3_i64,
        cost: 60_000_i64,
    })
    .await?;

    cancel(&app, &pemilik, &packing, REASON)
        .await
        .assert_invalid_messages(&[("reason", "sebelum")]);
    assert_eq!(stock_and_cost(&parsel).await?.0, 2);

    Ok(())
}

async fn cancel(app: &Application, user: &User, packing: &StockMovement, reason: &str) -> TestResponse {
    app.post(format!("/packings/{}/cancellations", packing.id))
        .acting_as(user)
        .json(json!({ "reason": reason }))
        .await
}

async fn assert_can_cancel(app: &Application, user: &User, packing: &StockMovement, can_cancel: bool) {
    app.get(format!("/packings/{}", packing.id))
        .acting_as(user)
        .await
        .assert_inertia()
        .equals("can_cancel", can_cancel);
}

async fn assert_kept_by_count(app: &Application, pemilik: &User, packing: &StockMovement) -> laravel::Result<()> {
    cancel(app, pemilik, packing, REASON)
        .await
        .assert_invalid_messages(&[("reason", "stok opname")]);
    let packing = StockMovement::find_or_fail(packing.id).await?;
    assert!(packing.cancelled_at.is_none());

    Ok(())
}

/// Packs `fruits`, as grams of each, into `count` of `paket`, and gives back the paket's row.
async fn pack(user: &User, paket: &Product, count: u32, fruits: &[(&Product, u32)]) -> laravel::Result<StockMovement> {
    let portions: Vec<FruitPortion> = fruits
        .iter()
        .map(|(fruit, grams)| FruitPortion {
            product_id: fruit.id,
            grams: *grams,
        })
        .collect();
    actions::stock::pack(user, paket.id, count, &portions).await?;

    StockMovement::query()
        .filter(StockMovement::kind.eq(MovementKind::Packing))
        .filter(StockMovement::quantity.gt(0))
        .order_by(StockMovement::id.desc())
        .first_or_fail()
        .await
}

/// Weighs `product` as `counted`, against the stock it has now.
async fn count(user: &User, product: &Product, counted: u32) -> laravel::Result<()> {
    let recorded = Product::find_or_fail(product.id).await?.stock;
    let weighed = StockCount {
        product_id: product.id,
        recorded,
        counted,
    };
    actions::stock::count(user, &[weighed]).await?;

    Ok(())
}

async fn stock_and_cost(product: &Product) -> laravel::Result<(i64, u32)> {
    let product = Product::find_or_fail(product.id).await?;

    Ok((product.stock, product.avg_cost))
}

/// 6 kg at `avg_cost` per kg.
async fn fruit_in_stock(avg_cost: u32) -> laravel::Result<Product> {
    create!(Product::factory() {
        stock: 6_000,
        avg_cost,
    })
    .await
}

/// 2 pakets at Rp25.000 each.
async fn paket_in_stock() -> laravel::Result<Product> {
    create!(Product::factory().paket() {
        stock: 2,
        avg_cost: 25_000_u32,
    })
    .await
}

async fn movements_of_kind(kind: MovementKind) -> laravel::Result<Vec<StockMovement>> {
    StockMovement::query()
        .filter(StockMovement::kind.eq(kind))
        .order_by(StockMovement::id)
        .get()
        .await
}

async fn latest_movement() -> laravel::Result<StockMovement> {
    StockMovement::query()
        .order_by(StockMovement::id.desc())
        .first_or_fail()
        .await
}

fn store_time(day: i8, hour: i8, minute: i8) -> ZonedDateTime {
    civil::date(2026, 12, day)
        .at(hour, minute, 0, 0)
        .in_tz(STORE_TIMEZONE)
        .expect("the store's timezone should exist")
}
