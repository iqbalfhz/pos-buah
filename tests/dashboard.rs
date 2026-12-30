use app::actions;
use app::actions::sale_returns::ReturnedLine;
use app::actions::sales::{Payment, SaleLine};
use app::models::{PaymentMethod, Product, STORE_TIMEZONE, Sale, Shift, ShiftKind, User};
use laravel::model::create;
use laravel::str;
use laravel::testing::prelude::*;
use laravel::time::{ZonedDateTime, civil};

#[laravel::test]
async fn pemilik_see_today_against_the_week_before(app: Application) -> laravel::Result<()> {
    app.travel_to(store_time(20, 10, 0));
    let pemilik = User::factory().pemilik().create().await?;
    let kasir = User::factory().create().await?;
    let jeruk = jeruk().await?;
    let parsel = create!(Product::factory().paket() {
        price: 75_000_u32,
        stock: 1,
        avg_cost: 50_000_u32,
    })
    .await?;
    let yesterday = actions::shifts::open(&kasir, ShiftKind::Shift1, 0).await?;
    sell(&kasir, &yesterday, PaymentMethod::Cash, &[(&jeruk, 1_000)]).await?;

    // Opening today's shift closes yesterday's without a count...
    app.travel_to(store_time(21, 10, 0));
    let today = actions::shifts::open(&kasir, ShiftKind::Shift1, 0).await?;
    sell(&kasir, &today, PaymentMethod::Cash, &[(&jeruk, 1_250)]).await?;
    sell(&kasir, &today, PaymentMethod::Qris, &[(&parsel, 2)]).await?;
    let voided = sell(&kasir, &today, PaymentMethod::Transfer, &[(&jeruk, 5_000)]).await?;
    actions::sales::void(&kasir, &voided, "Salah buah").await?;

    app.get("/")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .component("Dashboard")
        .equals("today", "2026-12-21")
        .has_count("days", 7)
        .equals("days.0.date", "2026-12-15")
        .equals("days.0.sales", 0)
        .equals("days.5.sales", 19_500)
        .equals("days.6.transactions", 2)
        .equals("days.6.sales", 24_500 + 150_000)
        // 1,25 kg of jeruk cost Rp18.750, and two parsel Rp100.000...
        .equals("days.6.profit", 24_500 + 150_000 - 18_750 - 100_000)
        .equals("payments.cash", 24_500)
        .equals("payments.qris", 150_000)
        .equals("payments.transfer", 0)
        .has_count("best_sellers", 2)
        .equals("best_sellers.0.product_name", parsel.name.as_str())
        .equals("best_sellers.0.quantity", 2)
        .equals("best_sellers.0.sales", 150_000)
        .equals("best_sellers.1.quantity", 1_250)
        .equals("best_sellers.1.sales", 24_375)
        .has_count("negative_stock", 1)
        .equals("negative_stock.0.id", parsel.id)
        .has_count("uncounted_shifts", 1)
        .equals("uncounted_shifts.0.id", yesterday.id)
        .has_count("sales_to_review", 0)
        .has_count("stock", 2);

    Ok(())
}

#[laravel::test]
async fn karyawan_see_their_own_sales_without_profit(app: Application) -> laravel::Result<()> {
    app.travel_to(store_time(21, 10, 0));
    let pemilik = User::factory().pemilik().create().await?;
    let kasir = User::factory().create().await?;
    let jeruk = jeruk().await?;
    let earlier = actions::shifts::open(&pemilik, ShiftKind::Shift1, 0).await?;
    sell(&pemilik, &earlier, PaymentMethod::Cash, &[(&jeruk, 1_000)]).await?;
    let shift = actions::shifts::open(&kasir, ShiftKind::Shift1, 0).await?;
    sell(&kasir, &shift, PaymentMethod::Qris, &[(&jeruk, 1_250)]).await?;
    let voided = sell(&kasir, &shift, PaymentMethod::Cash, &[(&jeruk, 500)]).await?;
    actions::sales::void(&kasir, &voided, "Salah buah").await?;

    app.get("/")
        .acting_as(&kasir)
        .await
        .assert_inertia()
        .component("Dashboard")
        .equals("today", "2026-12-21")
        .equals("transactions", 1)
        .equals("payments.qris", 24_500)
        .equals("payments.cash", 0)
        // Voided sales stay in the list, newest first...
        .has_count("recent_sales", 2)
        .equals("recent_sales.0.id", voided.id)
        .missing("days")
        .missing("best_sellers")
        .missing("stock");

    Ok(())
}

#[laravel::test]
async fn a_split_payment_counts_its_cash_and_transfer_apart(app: Application) -> laravel::Result<()> {
    app.travel_to(store_time(21, 10, 0));
    let pemilik = User::factory().pemilik().create().await?;
    let kasir = User::factory().create().await?;
    let jeruk = jeruk().await?;
    let shift = actions::shifts::open(&kasir, ShiftKind::Shift1, 0).await?;
    let line = SaleLine {
        product_id: jeruk.id,
        quantity: 2_000,
        discount: 0,
    };
    let split = Payment {
        method: PaymentMethod::Transfer,
        paid_amount: None,
        cash_part: Some(25_000),
        customer_id: None,
    };
    let sale = actions::sales::record(&kasir, &shift, str::uuid(), &[line], 0, &split).await?;
    // 1,5 kg left comes to Rp29.250, rounded to Rp29.000, so Rp10.000 goes back, and in cash.
    let returned = ReturnedLine {
        sale_item_id: sale.items().await?[0].id,
        quantity: 500,
        discarded: false,
    };
    actions::sale_returns::record(&kasir, &sale, &[returned], "Busuk", None).await?;

    app.get("/")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("payments.cash", 25_000 - 10_000)
        .equals("payments.transfer", 39_000 - 25_000)
        .equals("payments.refunds", 10_000);

    Ok(())
}

async fn jeruk() -> laravel::Result<Product> {
    create!(Product::factory() {
        price: 19_500_u32,
        stock: 10_000,
        avg_cost: 15_000_u32,
    })
    .await
}

async fn sell(
    cashier: &User,
    shift: &Shift,
    payment_method: PaymentMethod,
    items: &[(&Product, u32)],
) -> laravel::Result<Sale> {
    const PLENTY_OF_CASH: u32 = 1_000_000;
    let lines: Vec<SaleLine> = items
        .iter()
        .map(|(product, quantity)| SaleLine {
            product_id: product.id,
            quantity: *quantity,
            discount: 0,
        })
        .collect();

    actions::sales::record(
        cashier,
        shift,
        str::uuid(),
        &lines,
        0,
        &Payment {
            method: payment_method,
            paid_amount: Some(PLENTY_OF_CASH),
            cash_part: None,
            customer_id: None,
        },
    )
    .await
}

fn store_time(day: i8, hour: i8, minute: i8) -> ZonedDateTime {
    civil::date(2026, 12, day)
        .at(hour, minute, 0, 0)
        .in_tz(STORE_TIMEZONE)
        .expect("the store's timezone should exist")
}
