use app::actions;
use app::actions::sale_returns::ReturnedLine;
use app::actions::sales::{Payment, SaleLine};
use app::models::{
    Customer, MovementKind, PaymentMethod, Product, STORE_TIMEZONE, Sale, SaleItem, SellBy, Settings, Shift, ShiftKind,
    StockMovement, User, round_total,
};
use laravel::model::{create, update};
use laravel::str;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::{ZonedDateTime, civil};
use serde_json::Value;

const MAX_SALE_LINES: usize = 100;
const SEARCH_LIMIT: usize = 50;

#[test]
fn totals_round_to_the_nearest_500_with_halves_going_down() {
    assert_eq!(round_total(24_375), 24_500);
    assert_eq!(round_total(24_200), 24_000);
    assert_eq!(round_total(24_250), 24_000);
    assert_eq!(round_total(42_575), 42_500);
}

#[laravel::test]
async fn weighed_fruit_is_priced_by_the_gram(app: Application) -> laravel::Result<()> {
    let kasir = User::factory().on_shift().create().await?;
    let jeruk = create!(Product::factory() {
        price: 19_500_u32,
        avg_cost: 15_000_u32,
    })
    .await?;
    let apel = create!(Product::factory() { price: 28_000_u32 }).await?;
    let anggur = create!(Product::factory() { price: 21_645_u32 }).await?;

    let sale = sell(
        &app,
        &kasir,
        json!({
            "uuid": str::uuid(),
            "payment_method": "cash",
            "paid_amount": 60_000,
            "items": [
                { "product_id": jeruk.id, "quantity": 1_250 },
                { "product_id": apel.id, "quantity": 650 },
                { "product_id": anggur.id, "quantity": 500 },
            ],
        }),
    )
    .await?;
    let items = items_of(&sale).await?;
    // Rp21.645 x 0,5 kg is Rp10.822,5, and the half rupiah is dropped...
    assert_eq!(subtotals(&items), [24_375, 18_200, 10_822]);
    // Rp53.397 rounds to Rp53.500...
    assert_eq!(
        (sale.total, sale.paid_amount, sale.change_amount),
        (53_500, 60_000, 6_500)
    );
    assert_eq!(sale.user_id, kasir.id);

    let item = &items[0];
    assert_eq!(
        (item.product_name.as_str(), item.sell_by),
        (jeruk.name.as_str(), SellBy::Berat)
    );
    assert_eq!((item.price, item.cost, item.quantity), (19_500, 15_000, 1_250));

    Ok(())
}

#[laravel::test]
async fn wholesale_starts_when_one_sale_holds_the_minimum_weight(app: Application) -> laravel::Result<()> {
    let kasir = User::factory().on_shift().create().await?;
    let jeruk = create!(Product::factory() {
        price: 20_000_u32,
        wholesale_price: 18_000_u32,
        wholesale_min_gram: 5_000_u32,
    })
    .await?;

    let sale = sell(&app, &kasir, qris(&[(&jeruk, 3_000), (&jeruk, 2_000)])).await?;
    let items = items_of(&sale).await?;
    assert!(items.iter().all(|item| item.price == 18_000));
    assert_eq!(subtotals(&items), [54_000, 36_000]);
    assert_eq!(sale.total, 90_000);

    let sale = sell(&app, &kasir, qris(&[(&jeruk, 4_999)])).await?;
    let items = items_of(&sale).await?;
    assert_eq!((items[0].price, items[0].subtotal), (20_000, 99_980));
    assert_eq!(sale.total, 100_000);

    Ok(())
}

#[laravel::test]
async fn discounts_come_off_before_tax_is_added(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().on_shift().create().await?;
    let mut settings = Settings::current().await?;
    update!(settings { tax_percent: 11_u32 }).await?;
    let jeruk = create!(Product::factory() { price: 19_500_u32 }).await?;
    let parsel = create!(Product::factory().paket() { price: 75_000_u32 }).await?;

    let mut order = qris(&[(&jeruk, 1_250), (&parsel, 1)]);
    order["items"][0]["discount"] = json!(2_375);
    let sale = sell(&app, &pemilik, order).await?;

    let items = items_of(&sale).await?;
    assert_eq!(subtotals(&items), [22_000, 75_000]);
    assert_eq!((items[0].discount, items[1].discount), (2_375, 0));
    // 11% of Rp97.000 is Rp10.670, and Rp107.670 rounds to Rp107.500...
    assert_eq!((sale.tax_percent, sale.tax, sale.total), (11, 10_670, 107_500));

    // A later tax leaves the old receipt alone...
    update!(settings { tax_percent: 12_u32 }).await?;
    app.get(format!("/sales/{}", sale.id))
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("items_total", 97_000)
        .equals("sale.tax_percent", 11)
        .equals("sale.tax", 10_670);

    Ok(())
}

#[laravel::test]
async fn a_potongan_comes_off_the_whole_receipt_before_tax(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().on_shift().create().await?;
    let mut settings = Settings::current().await?;
    update!(settings { tax_percent: 10_u32 }).await?;
    let apel = create!(Product::factory() { price: 30_000_u32 }).await?;
    let parsel = create!(Product::factory().paket() { price: 45_000_u32 }).await?;
    // Rp55.000 and Rp45.000 once the apel's own discount is off.
    let with_potongan = |cart_discount: u32| {
        let mut sale = qris(&[(&apel, 2_000), (&parsel, 1)]);
        sale["items"][0]["discount"] = json!(5_000);
        sale["cart_discount"] = json!(cart_discount);
        sale
    };

    app.post("/sales")
        .acting_as(&pemilik)
        .json(with_potongan(100_001))
        .await
        .assert_invalid(&["cart_discount"]);
    assert_eq!(Sale::query().count().await?, 0);

    let sale = sell(&app, &pemilik, with_potongan(3_333)).await?;
    let items = items_of(&sale).await?;
    // Shared by what each line comes to, the rupiah left over going to the first line.
    assert_eq!((items[0].cart_discount, items[1].cart_discount), (1_834, 1_499));
    assert_eq!((items[0].discount, items[1].discount), (5_000, 0));
    assert_eq!(subtotals(&items), [53_166, 43_501]);
    // 10% of Rp96.667 is Rp9.666, and Rp106.333 rounds to Rp106.500.
    assert_eq!((sale.tax, sale.total), (9_666, 106_500));
    app.get("/reports")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("discounts", 5_000 + 3_333);

    // The parsel comes back without its share of the potongan: Rp53.166 and its tax round to Rp58.500.
    let parsel_back = ReturnedLine {
        sale_item_id: items[1].id,
        quantity: 1,
        discarded: false,
    };
    let sale_return = actions::sale_returns::record(&pemilik, &sale, &[parsel_back], "Rusak", None).await?;
    assert_eq!((sale_return.refund, sale_return.tax), (48_000, 4_350));

    // A line given away whole has no room for any of it, not even the rupiah left over.
    let mut given_away = qris(&[(&parsel, 1), (&apel, 1_000), (&parsel, 1)]);
    given_away["items"][0]["discount"] = json!(45_000);
    given_away["cart_discount"] = json!(1_001);
    let sale = sell(&app, &pemilik, given_away).await?;
    let shares: Vec<u32> = items_of(&sale).await?.iter().map(|item| item.cart_discount).collect();
    assert_eq!(shares, [0, 401, 600]);

    // Exactly by value: Rp2.002 of Rp60.000, Rp1.501,5 of Rp45.000, and Rp500,5 of Rp15.000.
    let mut sale = qris(&[(&apel, 2_000), (&parsel, 1), (&apel, 500)]);
    sale["cart_discount"] = json!(4_004);
    let sale = sell(&app, &pemilik, sale).await?;
    let shares: Vec<u32> = items_of(&sale).await?.iter().map(|item| item.cart_discount).collect();
    assert_eq!(shares, [2_003, 1_501, 500]);

    // The whole belanjaan may go.
    let sale = sell(&app, &pemilik, with_potongan(100_000)).await?;
    assert_eq!((sale.tax, sale.total), (0, 0));

    Ok(())
}

#[laravel::test]
async fn karyawan_discounts_stay_within_the_limit(app: Application) -> laravel::Result<()> {
    let kasir = User::factory().on_shift().create().await?;
    let parsel = create!(Product::factory().paket() { price: 50_000_u32 }).await?;
    let discounted = |discount: u32| {
        let mut order = qris(&[(&parsel, 1), (&parsel, 1)]);
        order["items"][0]["discount"] = json!(discount);
        order
    };

    // Pemilik haven't allowed any discount yet...
    app.post("/sales")
        .acting_as(&kasir)
        .json(discounted(500))
        .await
        .assert_invalid(&["items"]);

    // The limit counts the whole sale, so one bruised fruit may get more...
    let mut settings = Settings::current().await?;
    update!(settings {
        max_discount_percent: 10_u32
    })
    .await?;
    assert_eq!(sell(&app, &kasir, discounted(10_000)).await?.total, 90_000);
    app.post("/sales")
        .acting_as(&kasir)
        .json(discounted(10_001))
        .await
        .assert_invalid(&["items"]);
    // ...counting the potongan along with the lines' own discounts.
    let with_potongan = |cart_discount: u32| {
        let mut sale = discounted(4_000);
        sale["cart_discount"] = json!(cart_discount);
        sale
    };
    assert_eq!(sell(&app, &kasir, with_potongan(6_000)).await?.total, 90_000);
    app.post("/sales")
        .acting_as(&kasir)
        .json(with_potongan(6_001))
        .await
        .assert_invalid(&["items"]);

    let pemilik = User::factory().pemilik().on_shift().create().await?;
    assert_eq!(sell(&app, &pemilik, discounted(50_000)).await?.total, 50_000);
    // Nobody can give back more than the fruit costs...
    app.post("/sales")
        .acting_as(&pemilik)
        .json(discounted(50_001))
        .await
        .assert_invalid(&["items.0.discount"]);

    Ok(())
}

#[laravel::test]
async fn sales_take_stock_even_below_zero(app: Application) -> laravel::Result<()> {
    let kasir = User::factory().on_shift().create().await?;
    let jeruk = create!(Product::factory() {
        stock: 10_000,
        avg_cost: 20_000_u32,
    })
    .await?;
    let parsel = create!(Product::factory().paket() {
        stock: 1,
        avg_cost: 40_000_u32,
    })
    .await?;

    let sale = sell(&app, &kasir, qris(&[(&jeruk, 1_500), (&parsel, 3)])).await?;
    assert_eq!(Product::find_or_fail(jeruk.id).await?.stock, 8_500);
    assert_eq!(Product::find_or_fail(parsel.id).await?.stock, -2);

    let sold = movements().await?;
    assert!(sold.iter().all(|movement| movement.kind == MovementKind::Terjual));
    assert!(sold.iter().all(|movement| movement.sale_id == Some(sale.id)));
    let changes: Vec<(i64, i64)> = sold.iter().map(|movement| (movement.quantity, movement.cost)).collect();
    assert_eq!(changes, [(-1_500, -30_000), (-3, -120_000)]);

    Ok(())
}

#[laravel::test]
async fn a_failed_sale_saves_nothing(app: Application) -> laravel::Result<()> {
    let kasir = User::factory().on_shift().create().await?;
    let jeruk = create!(Product::factory() { stock: 10_000 }).await?;
    let layu = Product::factory().inactive().create().await?;

    app.post("/sales")
        .acting_as(&kasir)
        .json(qris(&[(&jeruk, 1_000), (&layu, 500)]))
        .await
        .assert_invalid(&["items.1.product_id"]);

    app.post("/sales")
        .acting_as(&kasir)
        .json(json!({
            "uuid": str::uuid(),
            "payment_method": "cash",
            "paid_amount": 1,
            "items": [{ "product_id": jeruk.id, "quantity": 1_000 }],
        }))
        .await
        .assert_invalid(&["paid_amount"]);

    app.post("/sales")
        .acting_as(&kasir)
        .json(qris(&[]))
        .await
        .assert_invalid(&["items"]);

    app.post("/sales")
        .acting_as(&kasir)
        .json(qris(&vec![(&jeruk, 1_000); MAX_SALE_LINES + 1]))
        .await
        .assert_invalid(&["items"]);

    assert_eq!(Sale::query().count().await?, 0);
    assert_eq!(SaleItem::query().count().await?, 0);
    assert!(movements().await?.is_empty());
    assert_eq!(Product::find_or_fail(jeruk.id).await?.stock, 10_000);

    Ok(())
}

#[laravel::test]
async fn qris_and_transfer_pay_the_exact_total(app: Application) -> laravel::Result<()> {
    let kasir = User::factory().on_shift().create().await?;
    let parsel = create!(Product::factory().paket() { price: 75_000_u32 }).await?;

    let sale = sell(
        &app,
        &kasir,
        json!({
            "uuid": str::uuid(),
            "payment_method": "transfer",
            "paid_amount": 100_000,
            "items": [{ "product_id": parsel.id, "quantity": 1 }],
        }),
    )
    .await?;
    assert_eq!((sale.total, sale.paid_amount, sale.change_amount), (75_000, 75_000, 0));

    Ok(())
}

#[laravel::test]
async fn a_sale_paid_partly_in_cash_takes_the_rest_by_qris_or_transfer(app: Application) -> laravel::Result<()> {
    let kasir = User::factory().on_shift().create().await?;
    let parsel = create!(Product::factory().paket() { price: 75_000_u32 }).await?;
    let shift = Shift::open_for(&kasir).await?.expect("the kasir should be on shift");

    for (method, cash_part) in [("cash", 50_000), ("bon", 50_000), ("qris", 0), ("transfer", 75_000)] {
        let mut sale = qris(&[(&parsel, 1)]);
        sale["payment_method"] = json!(method);
        sale["paid_amount"] = json!(100_000);
        sale["cash_part"] = json!(cash_part);
        app.post("/sales")
            .acting_as(&kasir)
            .json(sale)
            .await
            .assert_invalid(&["cash_part"]);
    }
    assert_eq!(Sale::query().count().await?, 0);

    let mut split = qris(&[(&parsel, 1)]);
    split["cash_part"] = json!(50_000);
    let sale = sell(&app, &kasir, split).await?;
    // There's no change: what the cash didn't cover went by QRIS...
    assert_eq!(
        (
            sale.payment_method,
            sale.cash_part,
            sale.paid_amount,
            sale.change_amount
        ),
        (PaymentMethod::Qris, 50_000, 75_000, 0)
    );
    assert_eq!(shift.expected_cash().await?, 50_000);

    void(&app, &kasir, &sale, "Salah buah").await;
    assert_eq!(shift.expected_cash().await?, 0);

    let mut by_transfer = qris(&[(&parsel, 1)]);
    by_transfer["payment_method"] = json!("transfer");
    by_transfer["cash_part"] = json!(25_000);
    let sale = sell(&app, &kasir, by_transfer).await?;
    assert_eq!((sale.payment_method, sale.cash_part), (PaymentMethod::Transfer, 25_000));
    assert_eq!(shift.expected_cash().await?, 25_000);

    Ok(())
}

#[laravel::test]
async fn receipt_numbers_count_up_each_store_day(app: Application) -> laravel::Result<()> {
    let kasir = User::factory().on_shift().create().await?;
    let parsel = Product::factory().paket().create().await?;

    for (time, number) in [
        (store_time(20, 10, 30), "20-12-26-1030-0001"),
        (store_time(20, 10, 31), "20-12-26-1031-0002"),
        // Half past midnight in WIB is still the 20th in UTC, but it starts a new store day...
        (store_time(21, 0, 30), "21-12-26-0030-0001"),
    ] {
        app.travel_to(time);
        let sale = sell(&app, &kasir, qris(&[(&parsel, 1)])).await?;

        assert_eq!(sale.number, number);
    }

    Ok(())
}

#[laravel::test]
async fn pemilik_open_a_shift_before_selling(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let parsel = Product::factory().paket().create().await?;

    app.post("/sales")
        .acting_as(&pemilik)
        .json(qris(&[(&parsel, 1)]))
        .await
        .assert_redirect_to("/shifts/create");

    assert_eq!(Sale::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn cashiers_get_prices_but_not_costs(app: Application) -> laravel::Result<()> {
    let kasir = User::factory().on_shift().create().await?;
    let pemilik = User::factory().pemilik().create().await?;
    create!(Product::factory() {
        price: 20_000_u32,
        avg_cost: 15_000_u32,
        code: 12_u16,
    })
    .await?;
    Product::factory().inactive().create().await?;

    app.get("/sales/create")
        .acting_as(&kasir)
        .await
        .assert_inertia()
        .component("Sales/Create")
        .has_count("products", 1)
        .equals("products.0.price", 20_000)
        .equals("products.0.code", 12)
        .missing("products.0.avg_cost");

    app.get("/sales/create")
        .acting_as(&pemilik)
        .await
        .assert_redirect_to("/shifts/create");

    Ok(())
}

#[laravel::test]
async fn receipts_are_for_their_cashier_and_pemilik(app: Application) -> laravel::Result<()> {
    let kasir = User::factory().on_shift().create().await?;
    let jeruk = create!(Product::factory() { price: 19_500_u32 }).await?;
    let sale = sell(&app, &kasir, qris(&[(&jeruk, 1_250)])).await?;
    let receipt = format!("/sales/{}", sale.id);

    app.get(&receipt)
        .acting_as(&kasir)
        .await
        .assert_inertia()
        .component("Sales/Show")
        .equals("sale.number", sale.number.as_str())
        .equals("cashier", kasir.name.as_str())
        .has_count("items", 1)
        .missing("items.0.cost")
        .equals("items_total", 24_375)
        .equals("sale.total", 24_500);

    let pemilik = User::factory().pemilik().create().await?;
    app.get(&receipt).acting_as(&pemilik).await.assert_ok();

    let other = User::factory().on_shift().create().await?;
    app.get(&receipt).acting_as(&other).await.assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn voiding_a_sale_returns_its_stock_once(app: Application) -> laravel::Result<()> {
    let kasir = User::factory().on_shift().create().await?;
    let jeruk = create!(Product::factory() {
        stock: 10_000,
        avg_cost: 20_000_u32,
    })
    .await?;
    let parsel = create!(Product::factory().paket() {
        stock: 1,
        avg_cost: 40_000_u32,
    })
    .await?;
    let sale = sell(&app, &kasir, qris(&[(&jeruk, 1_500), (&parsel, 3), (&jeruk, 500)])).await?;

    void(&app, &kasir, &sale, "Salah buah")
        .await
        .assert_redirect_to(format!("/sales/{}", sale.id));
    void(&app, &kasir, &sale, "Salah lagi")
        .await
        .assert_invalid(&["reason"]);

    assert!(Sale::find_or_fail(sale.id).await?.voided_at.is_some());
    assert_eq!(Product::find_or_fail(jeruk.id).await?.stock, 10_000);
    assert_eq!(Product::find_or_fail(parsel.id).await?.stock, 1);

    let returned: Vec<StockMovement> = movements()
        .await?
        .into_iter()
        .filter(|movement| movement.kind == MovementKind::Batal)
        .collect();
    let changes: Vec<(i64, i64)> = returned
        .iter()
        .map(|movement| (movement.quantity, movement.cost))
        .collect();
    assert_eq!(changes, [(1_500, 30_000), (3, 120_000), (500, 10_000)]);
    assert!(returned.iter().all(|movement| movement.sale_id == Some(sale.id)));
    assert!(
        returned
            .iter()
            .all(|movement| movement.note.as_deref() == Some("Salah buah"))
    );

    Ok(())
}

#[laravel::test]
async fn voiding_needs_a_reason(app: Application) -> laravel::Result<()> {
    let kasir = User::factory().on_shift().create().await?;
    let parsel = Product::factory().paket().create().await?;
    let sale = sell(&app, &kasir, qris(&[(&parsel, 1)])).await?;

    void(&app, &kasir, &sale, "  ").await.assert_invalid(&["reason"]);

    assert!(Sale::find_or_fail(sale.id).await?.voided_at.is_none());

    Ok(())
}

#[laravel::test]
async fn karyawan_void_only_sales_of_their_open_shift(app: Application) -> laravel::Result<()> {
    let kasir = User::factory().on_shift().create().await?;
    let parsel = Product::factory().paket().create().await?;
    let sale = sell(&app, &kasir, qris(&[(&parsel, 1)])).await?;
    let confirmation = format!("/sales/{}/voids/create", sale.id);

    app.get(&confirmation)
        .acting_as(&kasir)
        .await
        .assert_inertia()
        .component("Sales/Voids/Create")
        .equals("sale.id", sale.id);

    let other = User::factory().on_shift().create().await?;
    app.get(&confirmation).acting_as(&other).await.assert_forbidden();
    void(&app, &other, &sale, "Salah buah").await.assert_forbidden();

    let mut shift = Shift::find_or_fail(sale.shift_id).await?;
    actions::shifts::close(&mut shift, None).await?;
    create!(Shift {
        uuid: str::uuid(),
        user_id: kasir.id,
        kind: ShiftKind::Shift2,
        opening_cash: 0,
        opened_at: laravel::now(),
    })
    .await?;
    app.get(format!("/sales/{}", sale.id))
        .acting_as(&kasir)
        .await
        .assert_inertia()
        .equals("can_void", false);
    void(&app, &kasir, &sale, "Salah buah").await.assert_forbidden();

    let pemilik = User::factory().pemilik().create().await?;
    void(&app, &pemilik, &sale, "Salah buah")
        .await
        .assert_redirect_to(format!("/sales/{}", sale.id));

    Ok(())
}

#[laravel::test]
async fn voided_cash_leaves_the_drawer(app: Application) -> laravel::Result<()> {
    let kasir = User::factory().on_shift().create().await?;
    let parsel = create!(Product::factory().paket() { price: 75_000_u32 }).await?;
    let sale = sell(
        &app,
        &kasir,
        json!({
            "uuid": str::uuid(),
            "payment_method": "cash",
            "paid_amount": 100_000,
            "items": [{ "product_id": parsel.id, "quantity": 1 }],
        }),
    )
    .await?;
    let shift = Shift::find_or_fail(sale.shift_id).await?;
    let cash_with_sale = shift.expected_cash().await?;

    void(&app, &kasir, &sale, "Salah buah").await;

    assert_eq!(shift.expected_cash().await?, cash_with_sale - 75_000);

    Ok(())
}

#[laravel::test]
async fn voided_receipts_say_who_and_why(app: Application) -> laravel::Result<()> {
    let kasir = User::factory().on_shift().create().await?;
    let pemilik = User::factory().pemilik().create().await?;
    let parsel = Product::factory().paket().create().await?;
    let sale = sell(&app, &kasir, qris(&[(&parsel, 1)])).await?;
    let receipt = format!("/sales/{}", sale.id);

    app.get(&receipt)
        .acting_as(&kasir)
        .await
        .assert_inertia()
        .equals("voiding", Value::Null)
        .equals("can_void", true);

    void(&app, &pemilik, &sale, "Salah buah").await;

    app.get(&receipt)
        .acting_as(&kasir)
        .await
        .assert_inertia()
        .equals("voiding.by", pemilik.name.as_str())
        .equals("voiding.reason", "Salah buah")
        .equals("can_void", false);
    app.get(format!("{receipt}/voids/create"))
        .acting_as(&kasir)
        .await
        .assert_redirect_to(&receipt);

    Ok(())
}

#[laravel::test]
async fn history_shows_a_shift_to_karyawan_and_a_day_to_pemilik(app: Application) -> laravel::Result<()> {
    let kasir = User::factory().on_shift().create().await?;
    let other = User::factory().on_shift().create().await?;
    let pemilik = User::factory().pemilik().create().await?;
    let parsel = Product::factory().paket().create().await?;

    app.travel_to(store_time(20, 23, 59));
    let last_night = sell(&app, &kasir, qris(&[(&parsel, 1)])).await?;
    app.travel_to(store_time(21, 0, 30));
    let today = sell(&app, &other, qris(&[(&parsel, 1)])).await?;

    // Karyawan can't pick a day...
    app.get("/sales?date=2026-12-21")
        .acting_as(&kasir)
        .await
        .assert_inertia()
        .component("Sales/Index")
        .has_count("sales", 1)
        .equals("sales.0.id", last_night.id);

    app.get("/sales")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("date", "2026-12-21")
        .has_count("sales", 1)
        .equals("sales.0.id", today.id);

    app.get("/sales?date=2026-12-20")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .has_count("sales", 1)
        .equals("sales.0.id", last_night.id);

    Ok(())
}

#[laravel::test]
async fn pemilik_search_every_day_by_receipt_number_or_bon_customer(app: Application) -> laravel::Result<()> {
    let kasir = User::factory().on_shift().create().await?;
    let pemilik = User::factory().pemilik().create().await?;
    let parsel = Product::factory().paket().create().await?;
    let siti = create!(Customer::factory() { name: "Bu Siti" }).await?;

    app.travel_to(store_time(20, 10, 30));
    let yesterday = sell(&app, &kasir, qris(&[(&parsel, 1)])).await?;
    app.travel_to(store_time(21, 9, 0));
    let bon_sale = sell(&app, &kasir, bon(&siti, &[(&parsel, 1)])).await?;
    let latest = sell(&app, &kasir, qris(&[(&parsel, 1)])).await?;

    app.get("/sales?search=1030")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("search", "1030")
        .has_count("sales", 1)
        .equals("sales.0.id", yesterday.id);

    app.get("/sales?search=Siti")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .has_count("sales", 1)
        .equals("sales.0.id", bon_sale.id)
        .equals("sales.0.customer", "Bu Siti");

    app.get("/sales?search=21-12-26")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .has_count("sales", 2)
        .equals("sales.0.id", latest.id)
        .equals("sales.0.customer", Value::Null)
        .equals("sales.1.id", bon_sale.id);

    // ...and karyawan only ever see their open shift.
    app.get("/sales?search=1030")
        .acting_as(&kasir)
        .await
        .assert_inertia()
        .equals("search", Value::Null)
        .has_count("sales", 3)
        .equals("sales.1.customer", "Bu Siti");

    Ok(())
}

#[laravel::test]
async fn a_search_shows_only_the_newest_receipts(app: Application) -> laravel::Result<()> {
    let kasir = User::factory().on_shift().create().await?;
    let pemilik = User::factory().pemilik().create().await?;
    let parsel = Product::factory().paket().create().await?;
    let shift = Shift::open_for(&kasir).await?.expect("the kasir should be on shift");
    let lines = [SaleLine {
        product_id: parsel.id,
        quantity: 1,
        discount: 0,
    }];
    for _ in 0..=SEARCH_LIMIT {
        actions::sales::record(
            &kasir,
            &shift,
            str::uuid(),
            &lines,
            0,
            &Payment {
                method: PaymentMethod::Qris,
                paid_amount: None,
                cash_part: None,
                customer_id: None,
            },
        )
        .await?;
    }
    let newest = Sale::query().latest(Sale::id).first_or_fail().await?;

    app.get("/sales?search=-")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("search_limit", SEARCH_LIMIT)
        .has_count("sales", SEARCH_LIMIT)
        .equals("sales.0.id", newest.id);

    Ok(())
}

async fn void(app: &Application, user: &User, sale: &Sale, reason: &str) -> TestResponse {
    app.post(format!("/sales/{}/voids", sale.id))
        .acting_as(user)
        .json(json!({ "reason": reason }))
        .await
}

async fn sell(app: &Application, cashier: &User, sale: Value) -> laravel::Result<Sale> {
    let response = app.post("/sales").acting_as(cashier).json(sale).await;
    let sale = Sale::query().latest(Sale::id).first_or_fail().await?;

    response.assert_redirect_to(format!("/sales/{}", sale.id));

    Ok(sale)
}

fn qris(lines: &[(&Product, u32)]) -> Value {
    let items: Vec<Value> = lines
        .iter()
        .map(|(product, quantity)| json!({ "product_id": product.id, "quantity": quantity }))
        .collect();

    json!({ "uuid": str::uuid(), "payment_method": "qris", "items": items })
}

fn bon(customer: &Customer, lines: &[(&Product, u32)]) -> Value {
    let mut sale = qris(lines);
    sale["payment_method"] = json!("bon");
    sale["customer_id"] = json!(customer.id);

    sale
}

async fn items_of(sale: &Sale) -> laravel::Result<Vec<SaleItem>> {
    SaleItem::query()
        .filter(SaleItem::sale_id.eq(sale.id))
        .order_by(SaleItem::id)
        .get()
        .await
}

fn subtotals(items: &[SaleItem]) -> Vec<u32> {
    items.iter().map(|item| item.subtotal).collect()
}

async fn movements() -> laravel::Result<Vec<StockMovement>> {
    StockMovement::query().order_by(StockMovement::id).get().await
}

fn store_time(day: i8, hour: i8, minute: i8) -> ZonedDateTime {
    civil::date(2026, 12, day)
        .at(hour, minute, 0, 0)
        .in_tz(STORE_TIMEZONE)
        .expect("the store's timezone should exist")
}
