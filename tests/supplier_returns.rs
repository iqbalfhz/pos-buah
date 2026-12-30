use app::actions;
use app::actions::stock::StockCount;
use app::models::{MovementKind, Product, ShiftKind, StockMovement, StockPayment, Supplier, User};
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

#[laravel::test]
async fn fruit_returned_from_stock_on_credit_comes_off_the_debt(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    // A shift is running, but stock bought on credit comes off the debt, not into its drawer.
    User::factory().on_shift().create().await?;
    let darto = create!(Supplier::factory() { name: "Pak Darto" }).await?;
    let jeruk = create!(Product::factory() { name: "Jeruk Medan" }).await?;
    actions::stock::receive(&pemilik, jeruk.id, 10_000, 200_000, 0, &darto, StockPayment::Tempo).await?;
    let entry = latest_movement().await?;

    for quantity in [0, 10_001] {
        give_back(&app, &pemilik, &entry, quantity, "Busuk saat datang", None)
            .await
            .assert_invalid(&["quantity"]);
    }
    give_back(&app, &pemilik, &entry, 2_000, "  ", None)
        .await
        .assert_invalid(&["reason"]);
    give_back(&app, &pemilik, &entry, 2_000, "Busuk saat datang", None)
        .await
        .assert_redirect_to(format!("/stock-entries/{}", entry.id));

    assert_eq!(darto.debt().await?, 160_000);
    let jeruk = Product::find_or_fail(jeruk.id).await?;
    assert_eq!((jeruk.stock, jeruk.avg_cost), (8_000, 20_000));
    assert_eq!(recorded_stock(&jeruk).await?, jeruk.stock);
    let returned = latest_movement().await?;
    assert_eq!(returned.kind, MovementKind::ReturPemasok);
    assert_eq!((returned.quantity, returned.cost), (-2_000, -40_000));
    assert_eq!(returned.stock_entry_id, Some(entry.id));
    assert_eq!(returned.supplier_id, Some(darto.id));
    assert_eq!(returned.supplier_name.as_deref(), Some("Pak Darto"));
    assert!(returned.on_credit);
    assert_eq!(returned.shift_id, None);
    assert_eq!(returned.user_id, pemilik.id);
    assert_eq!(returned.note.as_deref(), Some("Busuk saat datang"));
    assert_eq!(returned.previous_avg_cost, Some(20_000));

    // What is still owed for the entry is what the store kept of it.
    app.get(format!("/suppliers/{}", darto.id))
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("debt", 160_000)
        .has_count("unpaid_stock_in", 1)
        .equals("unpaid_stock_in.0.quantity", 8_000)
        .equals("unpaid_stock_in.0.cost", 160_000)
        .equals("unpaid_stock_in.0.remaining", 160_000)
        .has_count("returns", 1)
        .equals("returns.0.id", returned.id)
        .equals("returns.0.stock_entry_id", entry.id)
        .equals("returns.0.product_name", "Jeruk Medan")
        .equals("returns.0.sell_by", "berat")
        .equals("returns.0.quantity", -2_000)
        .equals("returns.0.cost", -40_000)
        .equals("returns.0.on_credit", true)
        .equals("returns.0.shift_id", json!(null))
        .equals("returns.0.cancelled_at", json!(null));

    app.get(format!("/stock-entries/{}", entry.id))
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .component("StockEntries/Show")
        .has_count("returns", 1)
        .equals("returns.0.id", returned.id)
        .equals("returns.0.note", "Busuk saat datang")
        .equals("returns.0.user_name", pemilik.name.as_str())
        .equals("returned.quantity", 2_000)
        .equals("returned.cost", 40_000)
        .equals("can_return", true)
        // Stock bought on credit comes off the debt, so no drawer takes it.
        .equals("drawer", json!(null));

    Ok(())
}

#[laravel::test]
async fn the_last_of_a_stock_entry_takes_what_is_left_of_its_price(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let sri = Supplier::factory().create().await?;
    let parsel = Product::factory().paket().create().await?;
    actions::stock::receive(&pemilik, parsel.id, 3, 200_000, 0, &sri, StockPayment::Tempo).await?;
    let entry = latest_movement().await?;

    for _ in 0..2 {
        give_back(&app, &pemilik, &entry, 1, "Penyok", None)
            .await
            .assert_redirect();
        // A third of Rp200.000, rounded to the rupiah.
        assert_eq!(latest_movement().await?.cost, -66_667);
    }
    give_back(&app, &pemilik, &entry, 2, "Penyok", None)
        .await
        .assert_invalid(&["quantity"]);
    give_back(&app, &pemilik, &entry, 1, "Penyok", None)
        .await
        .assert_redirect();

    assert_eq!(latest_movement().await?.cost, -66_666);
    assert_eq!(sri.debt().await?, 0);
    assert!(sri.unpaid_stock_in().await?.is_empty());
    assert_eq!(Product::find_or_fail(parsel.id).await?.stock, 0);

    // Nothing is left to return.
    give_back(&app, &pemilik, &entry, 1, "Penyok", None)
        .await
        .assert_invalid(&["quantity"]);
    app.get(format!("/stock-entries/{}", entry.id))
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .has_count("returns", 3)
        .equals("returned.quantity", 3)
        .equals("returned.cost", 200_000)
        .equals("can_return", false);

    Ok(())
}

#[laravel::test]
async fn the_debt_must_still_hold_what_is_returned(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let darto = Supplier::factory().create().await?;
    let jeruk = Product::factory().create().await?;
    actions::stock::receive(&pemilik, jeruk.id, 10_000, 100_000, 0, &darto, StockPayment::Tempo).await?;
    let entry = latest_movement().await?;
    actions::supplier_payments::record(&pemilik, None, &darto, 90_000).await?;

    // Most of it is paid, so taking Rp50.000 off would leave the supplier owing the store.
    give_back(&app, &pemilik, &entry, 5_000, "Busuk", None)
        .await
        .assert_invalid(&["quantity"]);
    assert_eq!(darto.debt().await?, 10_000);
    assert_eq!(Product::find_or_fail(jeruk.id).await?.stock, 10_000);
    assert_eq!(latest_movement().await?.id, entry.id);

    give_back(&app, &pemilik, &entry, 1_000, "Busuk", None)
        .await
        .assert_redirect();
    assert_eq!(darto.debt().await?, 0);

    Ok(())
}

#[laravel::test]
async fn returns_come_off_their_stock_before_payments_pay_off_the_oldest(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let darto = Supplier::factory().create().await?;
    let jeruk = Product::factory().create().await?;
    actions::stock::receive(&pemilik, jeruk.id, 10_000, 100_000, 0, &darto, StockPayment::Tempo).await?;
    let older = latest_movement().await?;
    actions::stock::receive(&pemilik, jeruk.id, 5_000, 50_000, 0, &darto, StockPayment::Tempo).await?;
    let newer = latest_movement().await?;
    actions::supplier_payments::record(&pemilik, None, &darto, 100_000).await?;

    give_back(&app, &pemilik, &older, 2_000, "Busuk", None)
        .await
        .assert_redirect();

    // The older entry now costs Rp80.000, so the payment covers it and Rp20.000 of the newer one.
    assert_eq!(darto.debt().await?, 30_000);
    let unpaid = darto.unpaid_stock_in().await?;
    assert_eq!(unpaid.len(), 1);
    assert_eq!(unpaid[0].stock_in.id, newer.id);
    assert_eq!(unpaid[0].remaining, 30_000);

    Ok(())
}

#[laravel::test]
async fn fruit_returned_from_paid_stock_brings_the_money_back_in_or_outside_the_drawer(
    app: Application,
) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let kasir = User::factory().create().await?;
    let mut shift = actions::shifts::open(&kasir, ShiftKind::Shift2, 100_000).await?;
    let darto = Supplier::factory().create().await?;
    let jeruk = Product::factory().create().await?;
    actions::stock::receive(&kasir, jeruk.id, 10_000, 200_000, 0, &darto, StockPayment::Lunas).await?;
    let entry = latest_movement().await?;

    app.get(format!("/stock-entries/{}", entry.id))
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("drawer.cashier", kasir.name.as_str())
        .equals("drawer.expected_cash", 100_000);

    give_back(&app, &pemilik, &entry, 1_000, "Busuk", None)
        .await
        .assert_invalid(&["to_drawer"]);
    give_back(&app, &pemilik, &entry, 1_000, "Busuk", Some(true))
        .await
        .assert_redirect();
    let into_drawer = latest_movement().await?;
    assert_eq!(into_drawer.shift_id, Some(shift.id));
    assert!(!into_drawer.on_credit);
    give_back(&app, &pemilik, &entry, 2_000, "Busuk", Some(false))
        .await
        .assert_redirect();
    assert_eq!(latest_movement().await?.shift_id, None);

    // Only the cash into the drawer is in it, and paid stock owes nothing.
    assert_eq!(shift.expected_cash().await?, 120_000);
    assert_eq!(darto.debt().await?, 0);

    actions::shifts::close(&mut shift, Some(120_000)).await?;
    app.get(format!("/shifts/{}", shift.id))
        .acting_as(&kasir)
        .await
        .assert_inertia()
        .equals("drawer.refunded_by_suppliers", 20_000)
        .equals("drawer.expected_cash", 120_000)
        .equals("drawer.cash_difference", 0);

    // With no shift running, there is no drawer to take the cash.
    give_back(&app, &pemilik, &entry, 1_000, "Busuk", Some(true))
        .await
        .assert_invalid(&["to_drawer"]);

    // 3 kg of it went back already, so only 7 kg is left to return.
    give_back(&app, &pemilik, &entry, 7_001, "Busuk", Some(false))
        .await
        .assert_invalid(&["quantity"]);

    // Paid stock owes nothing, so only its returns keep it from being cancelled.
    cancel_entry(&app, &pemilik, &entry, "Salah catat")
        .await
        .assert_invalid(&["reason"]);

    Ok(())
}

#[laravel::test]
async fn a_return_gives_back_the_purchase_price_while_the_ongkos_stays_in_the_cost(
    app: Application,
) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let darto = Supplier::factory().create().await?;
    let jeruk = Product::factory().create().await?;
    actions::stock::receive(&pemilik, jeruk.id, 10_000, 200_000, 20_000, &darto, StockPayment::Tempo).await?;
    let entry = latest_movement().await?;
    assert_eq!(Product::find_or_fail(jeruk.id).await?.avg_cost, 22_000);

    give_back(&app, &pemilik, &entry, 5_000, "Busuk", None)
        .await
        .assert_redirect();

    // The supplier takes back half the fruit's price, but the ongkos was paid for good, so the
    // 5 kg left carry it: (Rp22.000 x 10 kg - Rp100.000) / 5 kg.
    assert_eq!(latest_movement().await?.cost, -100_000);
    assert_eq!(darto.debt().await?, 100_000);
    let jeruk = Product::find_or_fail(jeruk.id).await?;
    assert_eq!((jeruk.stock, jeruk.avg_cost), (5_000, 24_000));

    Ok(())
}

#[laravel::test]
async fn the_average_cost_leaves_with_the_returned_fruit(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let darto = Supplier::factory().create().await?;
    let jeruk = Product::factory().create().await?;
    actions::stock::receive(&pemilik, jeruk.id, 5_000, 50_000, 0, &darto, StockPayment::Lunas).await?;
    actions::stock::receive(&pemilik, jeruk.id, 5_000, 150_000, 0, &darto, StockPayment::Lunas).await?;
    let dear = latest_movement().await?;
    assert_eq!(Product::find_or_fail(jeruk.id).await?.avg_cost, 20_000);

    give_back(&app, &pemilik, &dear, 2_000, "Busuk", Some(false))
        .await
        .assert_redirect();

    // (Rp20.000 x 10 kg - Rp60.000) / 8 kg.
    let jeruk = Product::find_or_fail(jeruk.id).await?;
    assert_eq!((jeruk.stock, jeruk.avg_cost), (8_000, 17_500));

    // Stock left at zero or below, or worth less than nothing, keeps its average.
    let apel = Product::factory().create().await?;
    actions::stock::receive(&pemilik, apel.id, 1_000, 20_000, 0, &darto, StockPayment::Lunas).await?;
    let apel_entry = latest_movement().await?;
    actions::stock::discard(&pemilik, apel.id, 1_000, "busuk").await?;
    give_back(&app, &pemilik, &apel_entry, 1_000, "Busuk", Some(false))
        .await
        .assert_redirect();
    let apel = Product::find_or_fail(apel.id).await?;
    assert_eq!((apel.stock, apel.avg_cost), (-1_000, 20_000));

    let mangga = Product::factory().create().await?;
    actions::stock::receive(&pemilik, mangga.id, 1_000, 10_000, 0, &darto, StockPayment::Lunas).await?;
    actions::stock::receive(&pemilik, mangga.id, 1_000, 90_000, 0, &darto, StockPayment::Lunas).await?;
    let mangga_entry = latest_movement().await?;
    actions::stock::discard(&pemilik, mangga.id, 1_500, "busuk").await?;
    // 500 g at Rp50.000 is worth Rp25.000, less than the Rp36.000 returned.
    give_back(&app, &pemilik, &mangga_entry, 400, "Busuk", Some(false))
        .await
        .assert_redirect();
    let mangga = Product::find_or_fail(mangga.id).await?;
    assert_eq!((mangga.stock, mangga.avg_cost), (100, 50_000));

    // 1 kg at Rp10.000 was worth exactly the Rp10.000 returned, so what is left is worth nothing.
    let salak = Product::factory().create().await?;
    actions::stock::receive(&pemilik, salak.id, 1_000, 0, 0, &darto, StockPayment::Lunas).await?;
    actions::stock::receive(&pemilik, salak.id, 1_000, 20_000, 0, &darto, StockPayment::Lunas).await?;
    let salak_entry = latest_movement().await?;
    actions::stock::discard(&pemilik, salak.id, 1_000, "busuk").await?;
    give_back(&app, &pemilik, &salak_entry, 500, "Busuk", Some(false))
        .await
        .assert_redirect();
    let salak = Product::find_or_fail(salak.id).await?;
    assert_eq!((salak.stock, salak.avg_cost), (500, 0));

    // A free kilo and 2 kg for Rp20.002 average Rp6.667, rounded down, so once the 2 kg go back the
    // free kilo is worth a little less than nothing and keeps the average too.
    let nanas = Product::factory().create().await?;
    actions::stock::receive(&pemilik, nanas.id, 1_000, 0, 0, &darto, StockPayment::Lunas).await?;
    actions::stock::receive(&pemilik, nanas.id, 2_000, 20_002, 0, &darto, StockPayment::Lunas).await?;
    let nanas_entry = latest_movement().await?;
    give_back(&app, &pemilik, &nanas_entry, 2_000, "Busuk", Some(false))
        .await
        .assert_redirect();
    let nanas = Product::find_or_fail(nanas.id).await?;
    assert_eq!((nanas.stock, nanas.avg_cost), (1_000, 6_667));

    Ok(())
}

#[laravel::test]
async fn only_pemilik_return_fruit_and_only_from_stock_entries_still_standing(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let kasir = User::factory().on_shift().create().await?;
    let darto = Supplier::factory().create().await?;
    let jeruk = Product::factory().create().await?;
    actions::stock::receive(&kasir, jeruk.id, 1_000, 20_000, 0, &darto, StockPayment::Lunas).await?;
    let entry = latest_movement().await?;

    give_back(&app, &kasir, &entry, 500, "Busuk", Some(false))
        .await
        .assert_forbidden();
    app.get(format!("/stock-entries/{}", entry.id))
        .acting_as(&kasir)
        .await
        .assert_inertia()
        .equals("can_return", false);
    assert_eq!(latest_movement().await?.id, entry.id);

    actions::stock::discard(&pemilik, jeruk.id, 100, "busuk").await?;
    let loss = latest_movement().await?;
    give_back(&app, &pemilik, &loss, 100, "Busuk", None)
        .await
        .assert_not_found();

    actions::stock::cancel_entry(&pemilik, &entry, "Salah produk").await?;
    give_back(&app, &pemilik, &entry, 500, "Busuk", Some(false))
        .await
        .assert_invalid(&["quantity"]);
    app.get(format!("/stock-entries/{}", entry.id))
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("can_return", false);
    assert_eq!(Product::find_or_fail(jeruk.id).await?.stock, -100);

    Ok(())
}

#[laravel::test]
async fn cancelling_a_return_puts_the_fruit_the_average_and_the_debt_back(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let kasir = User::factory().on_shift().create().await?;
    let darto = Supplier::factory().create().await?;
    let jeruk = Product::factory().create().await?;
    actions::stock::receive(&pemilik, jeruk.id, 5_000, 50_000, 0, &darto, StockPayment::Lunas).await?;
    actions::stock::receive(&pemilik, jeruk.id, 5_000, 150_000, 0, &darto, StockPayment::Tempo).await?;
    let entry = latest_movement().await?;
    give_back(&app, &pemilik, &entry, 2_000, "Busuk", None)
        .await
        .assert_redirect();
    let returned = latest_movement().await?;
    assert_eq!(darto.debt().await?, 90_000);

    // Some of the entry went back, so it is cancelled only once that return is.
    cancel_entry(&app, &pemilik, &entry, "Salah catat")
        .await
        .assert_invalid(&["reason"]);
    cancel_return(&app, &kasir, &entry, &returned, "Masih bagus")
        .await
        .assert_forbidden();
    cancel_return(&app, &pemilik, &entry, &returned, "  ")
        .await
        .assert_invalid(&["reason"]);
    cancel_return(&app, &pemilik, &entry, &returned, "Masih bagus")
        .await
        .assert_redirect_to(format!("/stock-entries/{}", entry.id));

    // Nothing changed the stock since, so the average from before the return comes back.
    let jeruk = Product::find_or_fail(jeruk.id).await?;
    assert_eq!((jeruk.stock, jeruk.avg_cost), (10_000, 20_000));
    assert_eq!(recorded_stock(&jeruk).await?, jeruk.stock);
    assert_eq!(darto.debt().await?, 150_000);
    let unpaid = darto.unpaid_stock_in().await?;
    assert_eq!((unpaid[0].stock_in.quantity, unpaid[0].stock_in.cost), (5_000, 150_000));
    let returned = StockMovement::find_or_fail(returned.id).await?;
    assert!(returned.cancelled_at.is_some());
    assert_eq!(returned.cancelled_by, Some(pemilik.id));
    assert_eq!(returned.cancel_reason.as_deref(), Some("Masih bagus"));
    let put_back = latest_movement().await?;
    assert_eq!(put_back.kind, MovementKind::BatalReturPemasok);
    assert_eq!((put_back.quantity, put_back.cost), (2_000, 60_000));
    assert_eq!(put_back.note.as_deref(), Some("Masih bagus"));

    // A return is cancelled once.
    cancel_return(&app, &pemilik, &entry, &returned, "Lagi")
        .await
        .assert_invalid(&["reason"]);
    app.get(format!("/stock-entries/{}", entry.id))
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("returns.0.cancel_reason", "Masih bagus")
        .equals("returned.quantity", 0)
        .equals("can_return", true);
    cancel_entry(&app, &pemilik, &entry, "Salah catat")
        .await
        .assert_redirect();

    Ok(())
}

#[laravel::test]
async fn a_cancelled_return_keeps_an_average_the_stock_changed_since(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let darto = Supplier::factory().create().await?;
    let jeruk = Product::factory().create().await?;
    actions::stock::receive(&pemilik, jeruk.id, 5_000, 50_000, 0, &darto, StockPayment::Lunas).await?;
    actions::stock::receive(&pemilik, jeruk.id, 5_000, 150_000, 0, &darto, StockPayment::Lunas).await?;
    let entry = latest_movement().await?;
    let returned = actions::stock::return_to_supplier(&pemilik, &entry, 2_000, "Busuk", Some(false)).await?;
    actions::stock::discard(&pemilik, jeruk.id, 1_000, "busuk").await?;

    cancel_return(&app, &pemilik, &entry, &returned, "Masih bagus")
        .await
        .assert_redirect();

    let jeruk = Product::find_or_fail(jeruk.id).await?;
    assert_eq!((jeruk.stock, jeruk.avg_cost), (9_000, 17_500));

    Ok(())
}

#[laravel::test]
async fn a_cancelled_return_takes_its_cash_out_of_the_drawer_again(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let kasir = User::factory().create().await?;
    let shift = actions::shifts::open(&kasir, ShiftKind::Shift2, 100_000).await?;
    let darto = Supplier::factory().create().await?;
    let jeruk = Product::factory().create().await?;
    actions::stock::receive(&kasir, jeruk.id, 10_000, 200_000, 0, &darto, StockPayment::Lunas).await?;
    let entry = latest_movement().await?;
    let returned = actions::stock::return_to_supplier(&pemilik, &entry, 1_000, "Busuk", Some(true)).await?;
    assert_eq!(shift.expected_cash().await?, 120_000);

    cancel_return(&app, &pemilik, &entry, &returned, "Salah catat")
        .await
        .assert_redirect();

    assert_eq!(shift.expected_cash().await?, 100_000);

    Ok(())
}

#[laravel::test]
async fn a_return_stays_once_its_stock_was_counted_or_under_another_entry(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let darto = Supplier::factory().create().await?;
    let jeruk = Product::factory().create().await?;
    let apel = Product::factory().create().await?;
    actions::stock::receive(&pemilik, jeruk.id, 10_000, 200_000, 0, &darto, StockPayment::Tempo).await?;
    let entry = latest_movement().await?;
    actions::stock::receive(&pemilik, apel.id, 1_000, 30_000, 0, &darto, StockPayment::Tempo).await?;
    let apel_entry = latest_movement().await?;
    let returned = actions::stock::return_to_supplier(&pemilik, &entry, 2_000, "Busuk", None).await?;

    // Only under the entry it came from.
    cancel_return(&app, &pemilik, &apel_entry, &returned, "Salah catat")
        .await
        .assert_not_found();

    // The count already set the stock to what was weighed, so bringing the fruit back would count it twice.
    actions::stock::count(
        &pemilik,
        &[StockCount {
            product_id: jeruk.id,
            recorded: 8_000,
            counted: 7_500,
        }],
    )
    .await?;
    cancel_return(&app, &pemilik, &entry, &returned, "Salah catat")
        .await
        .assert_invalid(&["reason"]);
    assert!(StockMovement::find_or_fail(returned.id).await?.cancelled_at.is_none());
    assert_eq!(Product::find_or_fail(jeruk.id).await?.stock, 7_500);

    Ok(())
}

#[laravel::test]
async fn daily_reports_list_returns_to_suppliers(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let darto = create!(Supplier::factory() { name: "Pak Darto" }).await?;
    let jeruk = Product::factory().create().await?;
    actions::stock::receive(&pemilik, jeruk.id, 10_000, 200_000, 0, &darto, StockPayment::Tempo).await?;
    let entry = latest_movement().await?;
    let returned = actions::stock::return_to_supplier(&pemilik, &entry, 2_000, "Busuk", None).await?;
    actions::stock::cancel_supplier_return(&pemilik, &returned, "Masih bagus").await?;

    app.get("/reports")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .has_count("stock_notes", 3)
        .equals("stock_notes.1.kind", "retur_pemasok")
        .equals("stock_notes.1.quantity", -2_000)
        .equals("stock_notes.1.supplier_name", "Pak Darto")
        .equals("stock_notes.1.note", "Busuk")
        .equals("stock_notes.2.kind", "batal_retur_pemasok")
        .equals("stock_notes.2.note", "Masih bagus");

    Ok(())
}

async fn give_back(
    app: &Application,
    user: &User,
    entry: &StockMovement,
    quantity: u32,
    reason: &str,
    to_drawer: Option<bool>,
) -> TestResponse {
    app.post(format!("/stock-entries/{}/supplier-returns", entry.id))
        .acting_as(user)
        .json(json!({ "quantity": quantity, "reason": reason, "to_drawer": to_drawer }))
        .await
}

async fn cancel_return(
    app: &Application,
    user: &User,
    entry: &StockMovement,
    supplier_return: &StockMovement,
    reason: &str,
) -> TestResponse {
    app.post(format!(
        "/stock-entries/{}/supplier-returns/{}/cancellations",
        entry.id, supplier_return.id
    ))
    .acting_as(user)
    .json(json!({ "reason": reason }))
    .await
}

async fn cancel_entry(app: &Application, user: &User, entry: &StockMovement, reason: &str) -> TestResponse {
    app.post(format!("/stock-entries/{}/cancellations", entry.id))
        .acting_as(user)
        .json(json!({ "reason": reason }))
        .await
}

async fn latest_movement() -> laravel::Result<StockMovement> {
    StockMovement::query()
        .order_by(StockMovement::id.desc())
        .first_or_fail()
        .await
}

/// Stock is the sum of every change to it.
async fn recorded_stock(product: &Product) -> laravel::Result<i64> {
    let recorded: Option<i64> = StockMovement::query()
        .filter(StockMovement::product_id.eq(product.id))
        .sum(StockMovement::quantity)
        .await?;

    Ok(recorded.unwrap_or_default())
}
