use app::actions;
use app::actions::payrolls::Adjustment;
use app::actions::sale_returns::ReturnedLine;
use app::actions::sales::{Payment, SaleLine};
use app::actions::stock::{FruitPortion, StockCount};
use app::models::{
    CashOutKind, MovementKind, PaymentMethod, Payroll, Product, STORE_TIMEZONE, Sale, Settings, Shift, ShiftKind,
    StockMovement, StockPayment, Supplier, User,
};
use app::reports::{Period, StoreDays};
use laravel::model::{create, update};
use laravel::str;
use laravel::testing::prelude::*;
use laravel::time::{ZonedDateTime, civil};

#[test]
fn weeks_run_from_monday_to_sunday() -> laravel::Result<()> {
    let days = |first, last| StoreDays { first, last };
    let sunday = civil::date(2026, 12, 27);

    assert_eq!(StoreDays::around(sunday, Period::Hari)?, days(sunday, sunday));
    assert_eq!(
        StoreDays::around(sunday, Period::Minggu)?,
        days(civil::date(2026, 12, 21), sunday)
    );
    assert_eq!(
        StoreDays::around(civil::date(2027, 2, 14), Period::Bulan)?,
        days(civil::date(2027, 2, 1), civil::date(2027, 2, 28))
    );
    assert_eq!(
        StoreDays::around(civil::date(2027, 2, 14), Period::Tahun)?,
        days(civil::date(2027, 1, 1), civil::date(2027, 12, 31))
    );

    Ok(())
}

#[test]
fn the_period_before_stops_on_the_same_day_while_this_one_runs() -> laravel::Result<()> {
    let days = |first, last| StoreDays { first, last };
    let date = |month, day| civil::date(2026, month, day);
    let before = |shown: StoreDays, period, today| shown.previous(period, today);

    // A day is held against the whole day before, today too.
    assert_eq!(
        before(days(date(12, 28), date(12, 28)), Period::Hari, date(12, 28))?,
        days(date(12, 27), date(12, 27))
    );
    // Until Wednesday, so Monday to Wednesday of the week before.
    let this_week = days(date(12, 21), date(12, 27));
    assert_eq!(
        before(this_week, Period::Minggu, date(12, 23))?,
        days(date(12, 14), date(12, 16))
    );
    assert_eq!(
        before(this_week, Period::Minggu, date(12, 28))?,
        days(date(12, 14), date(12, 20))
    );
    let december = days(date(12, 1), date(12, 31));
    assert_eq!(
        before(december, Period::Bulan, date(12, 28))?,
        days(date(11, 1), date(11, 28))
    );
    assert_eq!(
        before(days(date(11, 1), date(11, 30)), Period::Bulan, date(12, 28))?,
        days(date(10, 1), date(10, 31))
    );
    // February is shorter, so all of it.
    let march = days(civil::date(2027, 3, 1), civil::date(2027, 3, 31));
    assert_eq!(
        before(march, Period::Bulan, civil::date(2027, 3, 30))?,
        days(civil::date(2027, 2, 1), civil::date(2027, 2, 28))
    );
    // A month that hasn't started yet is held against the whole one before.
    let january = days(civil::date(2027, 1, 1), civil::date(2027, 1, 31));
    assert_eq!(before(january, Period::Bulan, date(12, 28))?, december);
    // Up to 29 December of the year before, and all of 2024, a leap year.
    let this_year = days(date(1, 1), date(12, 31));
    assert_eq!(
        before(this_year, Period::Tahun, date(12, 29))?,
        days(civil::date(2025, 1, 1), civil::date(2025, 12, 29))
    );
    let last_year = days(civil::date(2025, 1, 1), civil::date(2025, 12, 31));
    assert_eq!(
        before(last_year, Period::Tahun, date(12, 29))?,
        days(civil::date(2024, 1, 1), civil::date(2024, 12, 31))
    );
    // A leap day doesn't move the same date, before it or after it.
    let leap_year = days(civil::date(2028, 1, 1), civil::date(2028, 12, 31));
    assert_eq!(
        before(leap_year, Period::Tahun, civil::date(2028, 12, 29))?,
        days(civil::date(2027, 1, 1), civil::date(2027, 12, 29))
    );
    let after_leap_year = days(civil::date(2029, 1, 1), civil::date(2029, 12, 31));
    assert_eq!(
        before(after_leap_year, Period::Tahun, civil::date(2029, 3, 1))?,
        days(civil::date(2028, 1, 1), civil::date(2028, 3, 1))
    );

    Ok(())
}

#[laravel::test]
async fn profit_counts_valid_sales_and_discarded_fruit(app: Application) -> laravel::Result<()> {
    let budi = create!(Supplier::factory() { name: "Pak Budi" }).await?;
    app.travel_to(store_time(21, 10, 0));
    let pemilik = User::factory().pemilik().create().await?;
    let kasir = User::factory().create().await?;
    let shift = actions::shifts::open(&kasir, ShiftKind::Shift1, 500_000).await?;
    let jeruk = jeruk().await?;
    let parsel = create!(Product::factory().paket() {
        price: 75_000_u32,
        stock: 10,
        avg_cost: 50_000_u32,
    })
    .await?;

    // Rp24.375 rounds to Rp24.500, and 1,25 kg cost Rp18.750...
    sell(&kasir, &shift, PaymentMethod::Cash, &[(&jeruk, 1_250)]).await?;
    sell(&kasir, &shift, PaymentMethod::Qris, &[(&jeruk, 1_000), (&parsel, 2)]).await?;
    let voided = sell(&kasir, &shift, PaymentMethod::Transfer, &[(&parsel, 1)]).await?;
    actions::sales::void(&kasir, &voided, "Salah buah").await?;
    actions::stock::discard(&kasir, jeruk.id, 500, "busuk").await?;
    // A later price or cost change leaves past profit alone...
    actions::stock::receive(&kasir, jeruk.id, 10_000, 300_000, 0, &budi, StockPayment::Lunas).await?;

    app.get("/reports")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .component("Reports/Store")
        .equals("period", "hari")
        .equals("total.transactions", 2)
        .equals("total.sales", 24_500 + 169_500)
        .equals("total.cost", 18_750 + 115_000)
        .equals("total.discarded", 7_500)
        .equals("total.profit", 194_000 - 133_750 - 7_500)
        .equals(
            "payments",
            json!({ "cash": 24_500, "qris": 169_500, "transfer": 0, "bon": 0, "bon_paid": 0, "deposits": 0, "deposits_used": 0, "refunds": 0 }),
        );

    Ok(())
}

#[laravel::test]
async fn store_costs_lower_profit_but_cash_pemilik_take_does_not(app: Application) -> laravel::Result<()> {
    app.travel_to(store_time(21, 10, 0));
    let pemilik = User::factory().pemilik().create().await?;
    let kasir = User::factory().create().await?;
    let shift = actions::shifts::open(&kasir, ShiftKind::Shift1, 500_000).await?;
    let jeruk = jeruk().await?;
    // Rp19.500 of sales on Rp15.000 of cost leaves Rp4.500.
    sell(&kasir, &shift, PaymentMethod::Cash, &[(&jeruk, 1_000)]).await?;
    actions::cash_outs::record(&kasir, &shift, CashOutKind::BiayaToko, 3_000, "Plastik").await?;
    actions::cash_outs::record(&pemilik, &shift, CashOutKind::DiambilPemilik, 100_000, "Setor ke bank").await?;
    let cancelled = actions::cash_outs::record(&kasir, &shift, CashOutKind::BiayaToko, 2_000, "Es batu").await?;
    actions::cash_outs::cancel(&pemilik, &cancelled, "Tidak jadi").await?;
    app.travel_to(store_time(22, 10, 0));
    let next = actions::shifts::open(&kasir, ShiftKind::Shift1, 100_000).await?;
    actions::cash_outs::record(&kasir, &next, CashOutKind::BiayaToko, 1_000, "Parkir").await?;

    app.get("/reports?date=2026-12-21")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("total.store_costs", 3_000)
        .equals("total.profit", 4_500 - 3_000)
        .equals("earnings.2026-12-21.store_costs", 3_000)
        .has_count("cash_outs", 3)
        .equals("cash_outs.0.note", "Plastik")
        .equals("cash_outs.0.user_name", kasir.name.as_str())
        .equals("cash_outs.1.kind", "diambil_pemilik")
        .equals("cash_outs.2.cancel_reason", "Tidak jadi");
    app.get("/reports?period=minggu&date=2026-12-21")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("total.store_costs", 4_000)
        .equals("total.profit", 4_500 - 4_000)
        .equals("earnings.2026-12-22.store_costs", 1_000)
        .has_count("cash_outs", 4);
    app.get("/")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("days.5.store_costs", 3_000)
        .equals("days.6.store_costs", 1_000)
        .equals("days.6.profit", -1_000);
    app.get("/reports")
        .acting_as(&kasir)
        .await
        .assert_inertia()
        .missing("cash_outs");

    Ok(())
}

#[laravel::test]
async fn each_product_shows_what_it_added_to_profit(app: Application) -> laravel::Result<()> {
    app.travel_to(store_time(21, 10, 0));
    let pemilik = User::factory().pemilik().create().await?;
    let kasir = User::factory().create().await?;
    let shift = actions::shifts::open(&kasir, ShiftKind::Shift1, 0).await?;
    let jeruk = create!(Product::factory() {
        name: "Jeruk Medan",
        price: 19_500_u32,
        stock: 10_000,
        avg_cost: 15_000_u32,
    })
    .await?;
    let pisang = create!(Product::factory() {
        name: "Pisang",
        price: 24_000_u32,
        stock: 5_000,
        avg_cost: 20_000_u32,
    })
    .await?;
    let parsel = create!(Product::factory().paket() {
        name: "Parsel",
        price: 75_000_u32,
        stock: 10,
        avg_cost: 50_000_u32,
    })
    .await?;
    create!(Product::factory() { name: "Apel Fuji" }).await?;

    sell(&kasir, &shift, PaymentMethod::Cash, &[(&jeruk, 1_250)]).await?;
    sell(&kasir, &shift, PaymentMethod::Qris, &[(&jeruk, 1_000), (&parsel, 2)]).await?;
    let voided = sell(&kasir, &shift, PaymentMethod::Transfer, &[(&parsel, 1)]).await?;
    actions::sales::void(&kasir, &voided, "Salah buah").await?;
    actions::stock::discard(&kasir, jeruk.id, 500, "busuk").await?;
    actions::stock::discard(&kasir, pisang.id, 1_000, "busuk").await?;
    let missing_jeruk = StockCount {
        product_id: jeruk.id,
        recorded: 7_250,
        counted: 7_000,
    };
    actions::stock::count(&pemilik, &[missing_jeruk]).await?;

    // Most profitable first. Apel Fuji did nothing today, so it isn't listed. Rounding Rp24.375 up to
    // Rp24.500 belongs to no product, so the products add up to Rp125 less than the store's profit.
    app.get("/reports")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("total.profit", 50_000 - 1_125 - 20_000 + 125)
        .equals(
            "product_earnings",
            json!([
                {
                    "product_id": parsel.id,
                    "product_name": "Parsel",
                    "sell_by": "paket",
                    "sold": 2,
                    "markdown_sold": 0,
                    "sales": 150_000,
                    "cost": 100_000,
                    "discarded_quantity": 0,
                    "discarded": 0,
                    "stock_difference": 0,
                    "profit": 50_000,
                },
                {
                    "product_id": jeruk.id,
                    "product_name": "Jeruk Medan",
                    "sell_by": "berat",
                    "sold": 2_250,
                    "markdown_sold": 0,
                    "sales": 24_375 + 19_500,
                    "cost": 18_750 + 15_000,
                    "discarded_quantity": 500,
                    "discarded": 7_500,
                    "stock_difference": -3_750,
                    "profit": 43_875 - 33_750 - 7_500 - 3_750,
                },
                {
                    "product_id": pisang.id,
                    "product_name": "Pisang",
                    "sell_by": "berat",
                    "sold": 0,
                    "markdown_sold": 0,
                    "sales": 0,
                    "cost": 0,
                    "discarded_quantity": 1_000,
                    "discarded": 20_000,
                    "stock_difference": 0,
                    "profit": -20_000,
                },
            ]),
        );

    Ok(())
}

#[laravel::test]
async fn products_show_how_long_their_stock_lasts(app: Application) -> laravel::Result<()> {
    app.travel_to(store_time(14, 10, 0));
    let pemilik = User::factory().pemilik().create().await?;
    let shift = actions::shifts::open(&pemilik, ShiftKind::Reguler, 0).await?;
    let jeruk = create!(Product::factory() { name: "Jeruk Medan", stock: 20_100 }).await?;
    let mangga = create!(Product::factory() { name: "Mangga", stock: 9_000 }).await?;
    let melon = create!(Product::factory() { name: "Melon", stock: 0 }).await?;
    let mut salak = create!(Product::factory() { name: "Salak", stock: 5_000 }).await?;
    let parsel = create!(Product::factory().paket() { name: "Parsel", stock: 5 }).await?;

    // Before the last 7 full store days, so it doesn't count.
    sell(&pemilik, &shift, PaymentMethod::Cash, &[(&jeruk, 5_000)]).await?;
    // Still 14 December in UTC, but already the first of those days in the store.
    app.travel_to(store_time(15, 0, 30));
    let first_day = [(&jeruk, 1_000), (&mangga, 7_000), (&melon, 500), (&salak, 1_000)];
    sell(&pemilik, &shift, PaymentMethod::Cash, &first_day).await?;
    let voided = sell(&pemilik, &shift, PaymentMethod::Cash, &[(&jeruk, 2_000)]).await?;
    actions::sales::void(&pemilik, &voided, "Salah buah").await?;
    let jeruk_for_parsel = FruitPortion {
        product_id: jeruk.id,
        grams: 1_500,
    };
    actions::stock::pack(&pemilik, parsel.id, 1, &[jeruk_for_parsel]).await?;
    // Cancelled the same day, so its fruit wasn't used.
    let packed_by_mistake = FruitPortion {
        product_id: jeruk.id,
        grams: 2_000,
    };
    actions::stock::pack(&pemilik, parsel.id, 1, &[packed_by_mistake]).await?;
    actions::stock::cancel_packing(&pemilik, &latest_packing().await?, "Salah buah").await?;
    app.travel_to(store_time(21, 23, 30));
    sell(&pemilik, &shift, PaymentMethod::Cash, &[(&jeruk, 1_000)]).await?;
    update!(salak { is_active: false }).await?;
    // Today isn't over, so it doesn't count either.
    app.travel_to(store_time(22, 10, 0));
    sell(&pemilik, &shift, PaymentMethod::Cash, &[(&jeruk, 3_000)]).await?;

    // Jeruk used 3,5 kg in 7 days, half a kilo a day, so its 8,6 kg last 17 whole days. Melon is
    // below zero, Parsel sold nothing, and Salak isn't sold anymore, so none of them is guessed.
    app.get("/products")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("products.0.name", "Jeruk Medan")
        .equals("products.0.stock", 8_600)
        .equals("products.0.used_last_week", 1_000 + 1_500 + 1_000)
        .equals("products.0.days_left", 17)
        .equals("products.0.is_running_out", false)
        .equals("products.1.name", "Mangga")
        .equals("products.1.days_left", 2)
        .equals("products.1.is_running_out", false)
        .equals("products.2.name", "Melon")
        .equals("products.2.used_last_week", 500)
        .equals("products.2.days_left", json!(null))
        .equals("products.3.name", "Parsel")
        .equals("products.3.used_last_week", 0)
        .equals("products.3.days_left", json!(null))
        .equals("products.4.name", "Salak")
        .equals("products.4.days_left", json!(null));

    Ok(())
}

#[laravel::test]
async fn pemilik_are_reminded_of_stock_running_out(app: Application) -> laravel::Result<()> {
    app.travel_to(store_time(21, 10, 0));
    let pemilik = User::factory().pemilik().create().await?;
    let shift = actions::shifts::open(&pemilik, ShiftKind::Reguler, 0).await?;
    let anggur = create!(Product::factory() { name: "Anggur", stock: 4_000 }).await?;
    let mangga = create!(Product::factory() { name: "Mangga", stock: 9_000 }).await?;
    let pisang = create!(Product::factory() { name: "Pisang", stock: 1_000 }).await?;
    let sold = [(&anggur, 3_500), (&mangga, 7_000), (&pisang, 1_000)];
    sell(&pemilik, &shift, PaymentMethod::Cash, &sold).await?;
    app.travel_to(store_time(22, 10, 0));

    // Under 2 days by default: Pisang is gone and Anggur lasts a day, but Mangga lasts 2.
    for page in ["/", "/reports"] {
        app.get(page)
            .acting_as(&pemilik)
            .await
            .assert_inertia()
            .has_count("running_out", 2)
            .equals("running_out.0.name", "Pisang")
            .equals("running_out.0.days_left", 0)
            .equals("running_out.1.name", "Anggur")
            .equals("running_out.1.days_left", 1);
    }
    app.get("/")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("stock.0.name", "Anggur")
        .equals("stock.0.days_left", 1)
        .equals("stock.0.is_running_out", true)
        .equals("stock.1.name", "Mangga")
        .equals("stock.1.is_running_out", false);

    let mut settings = Settings::current().await?;
    update!(settings {
        stock_reminder_days: Some(3)
    })
    .await?;
    app.get("/")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .has_count("running_out", 3)
        .equals("running_out.2.name", "Mangga");

    update!(settings {
        stock_reminder_days: None
    })
    .await?;
    app.get("/")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .has_count("running_out", 0);

    let kasir = User::factory().on_shift().create().await?;
    for page in ["/", "/reports"] {
        app.get(page)
            .acting_as(&kasir)
            .await
            .assert_inertia()
            .missing("running_out");
    }

    Ok(())
}

#[laravel::test]
async fn tax_is_no_profit_and_discounts_are_listed(app: Application) -> laravel::Result<()> {
    app.travel_to(store_time(21, 10, 0));
    let pemilik = User::factory().pemilik().create().await?;
    let mut settings = Settings::current().await?;
    update!(settings { tax_percent: 10_u32 }).await?;
    let shift = actions::shifts::open(&pemilik, ShiftKind::Reguler, 0).await?;
    let parsel = create!(Product::factory().paket() {
        price: 75_000_u32,
        avg_cost: 50_000_u32,
    })
    .await?;
    let discounted = [SaleLine {
        product_id: parsel.id,
        quantity: 1,
        discount: 5_000,
    }];
    let sell = || {
        actions::sales::record(
            &pemilik,
            &shift,
            str::uuid(),
            &discounted,
            0,
            &Payment {
                method: PaymentMethod::Qris,
                paid_amount: None,
                cash_part: None,
                customer_id: None,
            },
        )
    };
    sell().await?;
    let voided = sell().await?;
    actions::sales::void(&pemilik, &voided, "Salah buah").await?;

    app.get("/reports")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("total.sales", 77_000)
        .equals("total.tax", 7_000)
        .equals("total.profit", 77_000 - 7_000 - 50_000)
        .equals("discounts", 5_000)
        .equals("product_earnings.0.sales", 75_000 - 5_000)
        .equals("product_earnings.0.profit", 77_000 - 7_000 - 50_000);

    Ok(())
}

#[laravel::test]
async fn weeks_and_months_add_up_their_days(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let parsel = create!(Product::factory().paket() {
        price: 75_000_u32,
        avg_cost: 50_000_u32,
    })
    .await?;
    app.travel_to(store_time(20, 9, 0));
    let shift = actions::shifts::open(&pemilik, ShiftKind::Reguler, 0).await?;

    for time in [
        store_time(20, 23, 59),
        store_time(21, 0, 30),
        store_time(22, 12, 0),
        store_time(22, 13, 0),
    ] {
        app.travel_to(time);
        sell(&pemilik, &shift, PaymentMethod::Qris, &[(&parsel, 1)]).await?;
    }

    app.get("/reports?period=minggu&date=2026-12-24")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("days", json!({ "first": "2026-12-21", "last": "2026-12-27" }))
        .has_count("earnings", 2)
        .equals("earnings.2026-12-21.sales", 75_000)
        .equals("earnings.2026-12-22.sales", 150_000)
        .equals("total.sales", 225_000)
        .equals("total.profit", 75_000)
        .equals("product_earnings.0.sold", 3);

    app.get("/reports?period=bulan&date=2026-12-24")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .has_count("earnings", 3)
        .equals("total.sales", 300_000);

    Ok(())
}

#[laravel::test]
async fn reports_hold_their_numbers_against_the_same_days_before(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let parsel = create!(Product::factory().paket() {
        price: 75_000_u32,
        avg_cost: 50_000_u32,
    })
    .await?;
    let november = |day| civil::date(2026, 11, day).at(9, 0, 0, 0).in_tz(STORE_TIMEZONE);
    app.travel_to(november(10)?);
    let shift = actions::shifts::open(&pemilik, ShiftKind::Reguler, 100_000).await?;
    sell(&pemilik, &shift, PaymentMethod::Qris, &[(&parsel, 2)]).await?;
    actions::cash_outs::record(&pemilik, &shift, CashOutKind::BiayaToko, 5_000, "Plastik").await?;
    // After November 28, so past where December is today.
    app.travel_to(november(29)?);
    sell(&pemilik, &shift, PaymentMethod::Qris, &[(&parsel, 1)]).await?;
    app.travel_to(store_time(28, 9, 0));
    sell(&pemilik, &shift, PaymentMethod::Qris, &[(&parsel, 1)]).await?;

    app.get("/reports?period=bulan&date=2026-12-24")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("previous_days", json!({ "first": "2026-11-01", "last": "2026-11-28" }))
        .equals("previous_total.sales", 150_000)
        .equals("previous_total.transactions", 1)
        .equals("previous_total.profit", 50_000 - 5_000);

    app.get("/reports?period=bulan&date=2026-11-24")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("previous_days", json!({ "first": "2026-10-01", "last": "2026-10-31" }))
        .equals("previous_total.transactions", 0);

    Ok(())
}

#[laravel::test]
async fn a_year_adds_up_by_month_and_lists_only_drawers_that_were_off(app: Application) -> laravel::Result<()> {
    let pemilik = create!(User::factory().pemilik() { name: "Iqbal" }).await?;
    let rina = create!(User::factory() { name: "Rina" }).await?;
    let dewi = create!(User::factory() { name: "Dewi" }).await?;
    let parsel = create!(Product::factory().paket() {
        price: 75_000_u32,
        avg_cost: 50_000_u32,
    })
    .await?;
    let at = |year, month, day, hour| civil::date(year, month, day).at(hour, 0, 0, 0).in_tz(STORE_TIMEZONE);

    // 30 December 2025 is past where 2026 is today.
    app.travel_to(at(2025, 3, 10, 9)?);
    let old_shift = actions::shifts::open(&pemilik, ShiftKind::Reguler, 0).await?;
    sell(&pemilik, &old_shift, PaymentMethod::Qris, &[(&parsel, 1)]).await?;
    app.travel_to(at(2025, 12, 30, 9)?);
    sell(&pemilik, &old_shift, PaymentMethod::Qris, &[(&parsel, 1)]).await?;

    // A drawer that came out right stays off the list, but its cashier still counts.
    app.travel_to(at(2026, 1, 15, 8)?);
    let mut exact = actions::shifts::open(&rina, ShiftKind::Shift1, 0).await?;
    sell(&rina, &exact, PaymentMethod::Cash, &[(&parsel, 1)]).await?;
    actions::shifts::close(&mut exact, Some(75_000)).await?;
    app.travel_to(at(2026, 1, 20, 8)?);
    // Over is off too, even without a sale.
    let mut over = actions::shifts::open(&dewi, ShiftKind::Shift1, 50_000).await?;
    actions::shifts::close(&mut over, Some(51_000)).await?;
    app.travel_to(at(2026, 3, 3, 8)?);
    let mut short = actions::shifts::open(&rina, ShiftKind::Shift1, 0).await?;
    sell(&rina, &short, PaymentMethod::Cash, &[(&parsel, 1)]).await?;
    sell(&rina, &short, PaymentMethod::Cash, &[(&parsel, 1)]).await?;
    actions::shifts::close(&mut short, Some(148_000)).await?;
    app.travel_to(at(2026, 12, 21, 9)?);
    let uncounted = actions::shifts::open(&pemilik, ShiftKind::Reguler, 0).await?;
    sell(&pemilik, &uncounted, PaymentMethod::Qris, &[(&parsel, 1)]).await?;
    // Still running today, so nothing to count yet.
    app.travel_to(at(2026, 12, 22, 15)?);
    actions::shifts::open(&rina, ShiftKind::Shift2, 0).await?;

    app.travel_to(at(2026, 12, 29, 10)?);
    app.get("/reports?period=tahun&date=2026-06-15")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("period", "tahun")
        .equals("days", json!({ "first": "2026-01-01", "last": "2026-12-31" }))
        .equals("previous_days", json!({ "first": "2025-01-01", "last": "2025-12-29" }))
        .equals("previous_total.transactions", 1)
        .equals("total.sales", 300_000)
        .has_count("earnings", 3)
        .equals("earnings.2026-01-01.sales", 75_000)
        .equals("earnings.2026-03-01.transactions", 2)
        .equals("earnings.2026-03-01.profit", 50_000)
        .equals("earnings.2026-12-01.sales", 75_000)
        .has_count("shifts", 3)
        .equals("shifts.0.id", over.id)
        .equals("shifts.1.id", short.id)
        .equals("shifts.2.id", uncounted.id)
        .has_count("cashiers", 3)
        .equals("cashiers.0.cash_short", 2_000)
        .equals("cashiers.1.uncounted_shifts", 1)
        .equals("cashiers.2.name", "Dewi");

    Ok(())
}

#[laravel::test]
async fn pemilik_see_what_was_bought_from_each_supplier(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let mut sri = create!(Supplier::factory() { name: "Bu Sri" }).await?;
    let budi = create!(Supplier::factory() { name: "Pak Budi" }).await?;
    let joko = create!(Supplier::factory() { name: "Pak Joko" }).await?;
    let agus = create!(Supplier::factory() { name: "Pak Agus" }).await?;
    let jeruk = jeruk().await?;
    let parsel = Product::factory().paket().create().await?;
    let latest_entry = || {
        StockMovement::query()
            .order_by(StockMovement::id.desc())
            .first_or_fail()
    };

    // Bought before the week, given back during it.
    app.travel_to(store_time(18, 9, 0));
    actions::stock::receive(&pemilik, jeruk.id, 10_000, 150_000, 0, &budi, StockPayment::Tempo).await?;
    let before_the_week = latest_entry().await?;
    app.travel_to(store_time(21, 9, 0));
    actions::stock::receive(&pemilik, jeruk.id, 5_000, 80_000, 0, &budi, StockPayment::Tempo).await?;
    actions::stock::receive(&pemilik, jeruk.id, 2_000, 30_000, 0, &budi, StockPayment::Lunas).await?;
    app.travel_to(store_time(22, 9, 0));
    actions::stock::return_to_supplier(&pemilik, &before_the_week, 2_000, "Busuk", None).await?;
    actions::stock::receive(&pemilik, parsel.id, 3, 200_000, 0, &sri, StockPayment::Lunas).await?;
    actions::stock::receive(&pemilik, jeruk.id, 10_000, 170_000, 0, &sri, StockPayment::Tempo).await?;
    actions::stock::receive(&pemilik, jeruk.id, 1_000, 50_000, 0, &sri, StockPayment::Lunas).await?;
    actions::stock::cancel_entry(&pemilik, &latest_entry().await?, "Salah harga").await?;
    // As much as Pak Budi bought, so the name puts him first.
    actions::stock::receive(&pemilik, jeruk.id, 5_000, 110_000, 0, &agus, StockPayment::Lunas).await?;
    // Entries typed before suppliers were kept have none, and come last however much they cost.
    app.travel_to(store_time(23, 9, 0));
    actions::stock::receive(&pemilik, jeruk.id, 20_000, 500_000, 0, &budi, StockPayment::Lunas).await?;
    let mut nameless = latest_entry().await?;
    update!(nameless {
        supplier_id: None::<u64>,
        supplier_name: None::<String>,
    })
    .await?;
    // Paying pays the oldest entry off first: Rp120.000 left of it after the return, then Rp10.000.
    app.travel_to(store_time(24, 9, 0));
    actions::supplier_payments::record(&pemilik, None, &budi, 130_000).await?;
    update!(sri { name: "Bu Sri Rahayu" }).await?;
    app.travel_to(store_time(28, 9, 0));
    actions::stock::receive(&pemilik, jeruk.id, 5_000, 100_000, 0, &joko, StockPayment::Lunas).await?;

    app.get("/reports?period=minggu&date=2026-12-21")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals(
            "supplier_purchases",
            json!([
                {
                    "supplier_id": sri.id,
                    "supplier_name": "Bu Sri Rahayu",
                    "entries": 2,
                    "bought": 370_000,
                    "returned": 0,
                    "net": 370_000,
                    "unpaid": 170_000,
                },
                {
                    "supplier_id": agus.id,
                    "supplier_name": "Pak Agus",
                    "entries": 1,
                    "bought": 110_000,
                    "returned": 0,
                    "net": 110_000,
                    "unpaid": 0,
                },
                {
                    "supplier_id": budi.id,
                    "supplier_name": "Pak Budi",
                    "entries": 2,
                    "bought": 110_000,
                    "returned": 30_000,
                    "net": 80_000,
                    "unpaid": 70_000,
                },
                {
                    "supplier_id": null,
                    "supplier_name": null,
                    "entries": 1,
                    "bought": 500_000,
                    "returned": 0,
                    "net": 500_000,
                    "unpaid": 0,
                },
            ]),
        );

    Ok(())
}

#[laravel::test]
async fn sales_add_up_by_the_store_hour_they_were_made_in(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    // With tax, each sale is Rp82.500, counted whole like the report's sales.
    let mut settings = Settings::current().await?;
    update!(settings { tax_percent: 10_u32 }).await?;
    let parsel = create!(Product::factory().paket() { price: 75_000_u32 }).await?;
    app.travel_to(store_time(21, 8, 0));
    let shift = actions::shifts::open(&pemilik, ShiftKind::Reguler, 0).await?;

    for time in [store_time(21, 8, 5), store_time(21, 8, 59), store_time(21, 10, 30)] {
        app.travel_to(time);
        sell(&pemilik, &shift, PaymentMethod::Cash, &[(&parsel, 1)]).await?;
    }
    app.travel_to(store_time(21, 11, 15));
    let voided = sell(&pemilik, &shift, PaymentMethod::Cash, &[(&parsel, 1)]).await?;
    actions::sales::void(&pemilik, &voided, "Salah buah").await?;
    app.travel_to(store_time(22, 8, 30));
    sell(&pemilik, &shift, PaymentMethod::Cash, &[(&parsel, 1)]).await?;

    // From the first hour that sold to the last, with the quiet hour between them.
    app.get("/reports?period=hari&date=2026-12-21")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("total.sales", 3 * 82_500)
        .equals("hourly.open_days", 1)
        .has_count("hourly.hours", 3)
        .equals(
            "hourly.hours.0",
            json!({ "hour": 8, "transactions": 2, "sales": 165_000 }),
        )
        .equals("hourly.hours.1", json!({ "hour": 9, "transactions": 0, "sales": 0 }))
        .equals(
            "hourly.hours.2",
            json!({ "hour": 10, "transactions": 1, "sales": 82_500 }),
        );

    app.get("/reports?period=minggu&date=2026-12-21")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("hourly.open_days", 2)
        .equals(
            "hourly.hours.0",
            json!({ "hour": 8, "transactions": 3, "sales": 247_500 }),
        );

    app.get("/reports?period=hari&date=2026-12-23")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("hourly.open_days", 0)
        .has_count("hourly.hours", 0);

    Ok(())
}

#[laravel::test]
async fn daily_reports_list_typed_stock_notes(app: Application) -> laravel::Result<()> {
    let budi = create!(Supplier::factory() { name: "Pak Budi" }).await?;
    app.travel_to(store_time(21, 10, 0));
    let pemilik = User::factory().pemilik().create().await?;
    let kasir = User::factory().create().await?;
    let shift = actions::shifts::open(&kasir, ShiftKind::Shift1, 0).await?;
    let jeruk = jeruk().await?;
    actions::stock::receive(&kasir, jeruk.id, 10_000, 150_000, 0, &budi, StockPayment::Lunas).await?;
    sell(&kasir, &shift, PaymentMethod::Qris, &[(&jeruk, 1_000)]).await?;
    actions::stock::discard(&kasir, jeruk.id, 500, "busuk").await?;

    app.get("/reports")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .has_count("stock_notes", 2)
        .equals("stock_notes.0.kind", "masuk")
        .equals("stock_notes.0.product_name", jeruk.name.as_str())
        .equals("stock_notes.0.supplier_name", "Pak Budi")
        .equals("stock_notes.0.user_name", kasir.name.as_str())
        .equals("stock_notes.1.kind", "terbuang")
        .equals("stock_notes.1.note", "busuk");

    Ok(())
}

#[laravel::test]
async fn daily_reports_list_cancelled_stock_entries(app: Application) -> laravel::Result<()> {
    let budi = Supplier::factory().create().await?;
    app.travel_to(store_time(21, 10, 0));
    let pemilik = User::factory().pemilik().create().await?;
    let jeruk = jeruk().await?;
    actions::stock::receive(&pemilik, jeruk.id, 10_000, 150_000, 0, &budi, StockPayment::Lunas).await?;
    let entry = StockMovement::query().first_or_fail().await?;
    actions::stock::cancel_entry(&pemilik, &entry, "Salah produk").await?;

    app.get("/reports")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .has_count("stock_notes", 2)
        .equals("stock_notes.1.kind", "batal_masuk")
        .equals("stock_notes.1.quantity", -10_000)
        .equals("stock_notes.1.note", "Salah produk");

    Ok(())
}

#[laravel::test]
async fn a_cancelled_discard_no_longer_counts_against_profit(app: Application) -> laravel::Result<()> {
    app.travel_to(store_time(21, 10, 0));
    let pemilik = User::factory().pemilik().create().await?;
    let jeruk = jeruk().await?;
    actions::stock::discard(&pemilik, jeruk.id, 500, "busuk").await?;
    let mistake = StockMovement::query().first_or_fail().await?;
    actions::stock::cancel_discard(&pemilik, &mistake, "Salah produk").await?;
    actions::stock::discard(&pemilik, jeruk.id, 200, "rusak").await?;

    // Only the 200 g that stands counts, at Rp15.000 per kg.
    app.get("/reports")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("total.discarded", 3_000)
        .equals("total.profit", -3_000)
        .equals("product_earnings.0.discarded_quantity", 200)
        .equals("product_earnings.0.discarded", 3_000)
        .has_count("stock_notes", 3)
        .equals("stock_notes.1.kind", "batal_terbuang")
        .equals("stock_notes.1.quantity", 500)
        .equals("stock_notes.1.cost", 7_500)
        .equals("stock_notes.1.note", "Salah produk");

    Ok(())
}

#[laravel::test]
async fn wages_come_off_the_profit_on_the_day_they_were_paid(app: Application) -> laravel::Result<()> {
    app.travel_to(store_time(21, 8, 0));
    let pemilik = User::factory().pemilik().create().await?;
    let rina = create!(User::factory() { shift_wage: 80_000_u32 }).await?;
    let budi = create!(User::factory() { shift_wage: 70_000_u32 }).await?;
    let mut rina_shift = actions::shifts::open(&rina, ShiftKind::Shift1, 0).await?;
    let mut budi_shift = actions::shifts::open(&budi, ShiftKind::Shift1, 0).await?;
    let shift = actions::shifts::open(&pemilik, ShiftKind::Reguler, 0).await?;
    let jeruk = jeruk().await?;
    sell(&pemilik, &shift, PaymentMethod::Cash, &[(&jeruk, 1_000)]).await?;
    app.travel_to(store_time(21, 14, 50));
    actions::shifts::close(&mut rina_shift, Some(0)).await?;
    actions::shifts::close(&mut budi_shift, Some(0)).await?;

    // Still the 21st in the store, with a minute left.
    app.travel_to(store_time(21, 23, 59));
    pay_wages(&pemilik, &rina, 21, 80_000).await?;
    // Already the 22nd in the store, while still the 21st in UTC.
    app.travel_to(store_time(22, 0, 10));
    pay_wages(&pemilik, &budi, 21, 70_000).await?;

    // The profit stays as it was, with what's left after the wages below it.
    app.get("/reports?period=hari&date=2026-12-21")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("total.profit", 4_500)
        .equals("net_profit.wages", 80_000)
        .equals("net_profit.net", 4_500 - 80_000);
    app.get("/reports?period=minggu&date=2026-12-21")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("total.profit", 4_500)
        .equals("net_profit.wages", 80_000 + 70_000)
        .equals("net_profit.net", 4_500 - 80_000 - 70_000);
    app.get("/reports?period=hari&date=2026-12-20")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("net_profit.wages", 0)
        .equals("net_profit.net", 0);

    Ok(())
}

#[laravel::test]
async fn cancelled_wages_leave_the_profit_alone(app: Application) -> laravel::Result<()> {
    app.travel_to(store_time(21, 8, 0));
    let pemilik = User::factory().pemilik().create().await?;
    let rina = create!(User::factory() { shift_wage: 80_000_u32 }).await?;
    let mut shift = actions::shifts::open(&rina, ShiftKind::Shift1, 0).await?;
    app.travel_to(store_time(21, 14, 50));
    actions::shifts::close(&mut shift, Some(0)).await?;
    pay_wages(&pemilik, &rina, 21, 80_000).await?;
    let payroll = Payroll::query().first_or_fail().await?;

    actions::payrolls::cancel(&pemilik, &payroll, "Salah orang").await?;

    app.get("/reports?period=hari&date=2026-12-21")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("net_profit.wages", 0);

    Ok(())
}

#[laravel::test]
async fn costs_outside_the_drawer_come_off_the_net_profit_on_the_day_they_were_paid(
    app: Application,
) -> laravel::Result<()> {
    app.travel_to(store_time(21, 8, 0));
    let pemilik = User::factory().pemilik().create().await?;
    let rina = create!(User::factory() { shift_wage: 80_000_u32 }).await?;
    let mut rina_shift = actions::shifts::open(&rina, ShiftKind::Shift1, 0).await?;
    let shift = actions::shifts::open(&pemilik, ShiftKind::Reguler, 0).await?;
    let jeruk = jeruk().await?;
    sell(&pemilik, &shift, PaymentMethod::Cash, &[(&jeruk, 1_000)]).await?;
    app.travel_to(store_time(21, 14, 50));
    actions::shifts::close(&mut rina_shift, Some(0)).await?;
    pay_wages(&pemilik, &rina, 21, 80_000).await?;

    // Noted a week later, each on the day it was paid.
    app.travel_to(store_time(28, 9, 0));
    actions::expenses::record(&pemilik, civil::date(2026, 12, 20), 50_000, "Bensin").await?;
    actions::expenses::record(&pemilik, civil::date(2026, 12, 21), 1_000_000, "Sewa Desember").await?;
    actions::expenses::record(&pemilik, civil::date(2026, 12, 27), 25_000, "Parkir").await?;
    let mistake = actions::expenses::record(&pemilik, civil::date(2026, 12, 21), 70_000, "Sewa").await?;
    actions::expenses::cancel(&pemilik, &mistake, "Tercatat dua kali").await?;

    // The profit stays as it was, with the wages and the costs below it.
    app.get("/reports?period=hari&date=2026-12-21")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("total.profit", 4_500)
        .equals("net_profit.wages", 80_000)
        .equals("net_profit.expenses", 1_000_000)
        .equals("net_profit.net", 4_500 - 80_000 - 1_000_000);
    app.get("/reports?period=hari&date=2026-12-20")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("net_profit.wages", 0)
        .equals("net_profit.expenses", 50_000)
        .equals("net_profit.net", -50_000);
    // The week runs from Monday the 21st to Sunday the 27th.
    app.get("/reports?period=minggu&date=2026-12-21")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("total.profit", 4_500)
        .equals("net_profit.expenses", 1_000_000 + 25_000)
        .equals("net_profit.net", 4_500 - 80_000 - 1_000_000 - 25_000);
    app.get("/reports?period=bulan&date=2026-12-21")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("net_profit.expenses", 50_000 + 1_000_000 + 25_000);

    Ok(())
}

#[laravel::test]
async fn a_cancelled_packing_stays_in_the_stock_notes(app: Application) -> laravel::Result<()> {
    app.travel_to(store_time(21, 10, 0));
    let pemilik = User::factory().pemilik().create().await?;
    let jeruk = jeruk().await?;
    let parsel = create!(Product::factory().paket() { name: "Parsel" }).await?;
    let portion = FruitPortion {
        product_id: jeruk.id,
        grams: 1_000,
    };
    actions::stock::pack(&pemilik, parsel.id, 2, &[portion]).await?;
    actions::stock::cancel_packing(&pemilik, &latest_packing().await?, "Salah paket").await?;

    // Packing only moves the fruit's cost into the pakets, and cancelling it moves it back.
    app.get("/reports")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("total.profit", 0)
        .has_count("stock_notes", 4)
        .equals("stock_notes.2.kind", "batal_packing")
        .equals("stock_notes.2.product_name", "Parsel")
        .equals("stock_notes.2.quantity", -2)
        .equals("stock_notes.2.cost", -15_000)
        .equals("stock_notes.3.kind", "batal_packing")
        .equals("stock_notes.3.quantity", 1_000)
        .equals("stock_notes.3.cost", 15_000)
        .equals("stock_notes.3.note", "Salah paket");

    Ok(())
}

#[laravel::test]
async fn reports_warn_about_negative_stock_and_uncounted_shifts(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let kasir = User::factory().create().await?;
    let minus = create!(Product::factory() { stock: -500 }).await?;
    create!(Product::factory() { stock: 500 }).await?;
    app.travel_to(store_time(21, 8, 0));
    actions::shifts::open(&kasir, ShiftKind::Shift1, 0).await?;

    app.get("/reports")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .has_count("negative_stock", 1)
        .equals("negative_stock.0.id", minus.id)
        .equals("shifts.0.is_uncounted", false);

    // Nobody touched the app after 15.00, so Shift 1 is still open but already over...
    app.travel_to(store_time(21, 15, 0));
    app.get("/reports")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("shifts.0.is_uncounted", true)
        .equals("shifts.0.cashier", kasir.name.as_str());

    Ok(())
}

#[laravel::test]
async fn overtime_starts_at_ten(app: Application) -> laravel::Result<()> {
    let kasir = User::factory().create().await?;

    for (closed_at, counted_cash, overtime) in [
        (store_time(21, 21, 50), Some(0), Some(0)),
        (store_time(21, 23, 15), Some(0), Some(75)),
        // Past midnight still counts from the opening day's 22.00...
        (store_time(22, 0, 30), Some(0), Some(150)),
        // An uncounted shift closes when the next one opens, which says nothing about overtime...
        (store_time(22, 8, 0), None, None),
    ] {
        app.travel_to(store_time(21, 15, 0));
        let mut shift = actions::shifts::open(&kasir, ShiftKind::Shift2, 0).await?;
        app.travel_to(closed_at);
        actions::shifts::close(&mut shift, counted_cash).await?;

        assert_eq!(shift.overtime_minutes()?, overtime);
    }

    Ok(())
}

#[laravel::test]
async fn karyawan_see_only_their_own_sales_today(app: Application) -> laravel::Result<()> {
    let kasir = User::factory().create().await?;
    let other = User::factory().create().await?;
    let parsel = create!(Product::factory().paket() {
        price: 75_000_u32,
        avg_cost: 50_000_u32,
    })
    .await?;
    app.travel_to(store_time(20, 16, 0));
    let yesterday = actions::shifts::open(&kasir, ShiftKind::Shift2, 0).await?;
    sell(&kasir, &yesterday, PaymentMethod::Cash, &[(&parsel, 1)]).await?;
    app.travel_to(store_time(21, 8, 0));
    let morning = actions::shifts::open(&other, ShiftKind::Shift1, 0).await?;
    sell(&other, &morning, PaymentMethod::Cash, &[(&parsel, 1)]).await?;
    app.travel_to(store_time(21, 16, 0));
    let afternoon = actions::shifts::open(&kasir, ShiftKind::Shift2, 0).await?;
    sell(&kasir, &afternoon, PaymentMethod::Cash, &[(&parsel, 2)]).await?;

    // Picking a longer period changes nothing, and cost and profit never arrive...
    app.get("/reports?period=bulan&date=2026-12-20")
        .acting_as(&kasir)
        .await
        .assert_inertia()
        .component("Reports/Cashier")
        .equals("transactions", 1)
        .equals("payments.cash", 150_000)
        .has_count("shifts", 1)
        .equals("shifts.0.id", afternoon.id)
        .missing("total")
        .missing("earnings")
        .missing("stock_notes")
        .missing("product_earnings")
        .missing("hourly")
        .missing("cashiers")
        .missing("supplier_purchases")
        .missing("negative_stock");

    Ok(())
}

#[laravel::test]
async fn pemilik_see_what_each_cashier_sold(app: Application) -> laravel::Result<()> {
    let pemilik = create!(User::factory().pemilik() { name: "Iqbal" }).await?;
    let rina = create!(User::factory() { name: "Rina" }).await?;
    let budi = create!(User::factory() { name: "Budi" }).await?;
    let dewi = create!(User::factory() { name: "Dewi" }).await?;
    // Nobody who neither sold nor opened a shift gets a row.
    User::factory().create().await?;
    let jeruk = jeruk().await?;
    let parsel = create!(Product::factory().paket() {
        price: 75_000_u32,
        stock: 10,
        avg_cost: 50_000_u32,
    })
    .await?;

    // A sale voided the day before belongs to that day.
    app.travel_to(store_time(20, 9, 0));
    let yesterday = actions::shifts::open(&rina, ShiftKind::Shift1, 0).await?;
    let mistake = sell(&rina, &yesterday, PaymentMethod::Cash, &[(&jeruk, 1_000)]).await?;
    actions::sales::void(&rina, &mistake, "Salah buah").await?;
    // Dewi opened a shift and sold nothing, as little as Rina kept, so the names set the order.
    app.travel_to(store_time(20, 10, 0));
    actions::shifts::open(&dewi, ShiftKind::Shift1, 0).await?;

    app.travel_to(store_time(21, 8, 0));
    let mut morning = actions::shifts::open(&rina, ShiftKind::Shift1, 100_000).await?;
    sell(&rina, &morning, PaymentMethod::Cash, &[(&jeruk, 1_000)]).await?;
    let returned = sell(&rina, &morning, PaymentMethod::Qris, &[(&jeruk, 2_000)]).await?;
    let voided = sell(&rina, &morning, PaymentMethod::Qris, &[(&parsel, 1)]).await?;
    // Pemilik undid and took back, but the receipts are still Rina's.
    actions::sales::void(&pemilik, &voided, "Salah buah").await?;
    let line = ReturnedLine {
        sale_item_id: returned.items().await?[0].id,
        quantity: 1_000,
        discarded: false,
    };
    actions::sale_returns::record(&pemilik, &returned, &[line], "Busuk", None).await?;
    // Rp119.500 should be in the drawer.
    app.travel_to(store_time(21, 14, 50));
    actions::shifts::close(&mut morning, Some(117_500)).await?;

    app.travel_to(store_time(21, 15, 0));
    let mut afternoon = actions::shifts::open(&budi, ShiftKind::Shift2, 50_000).await?;
    sell(&budi, &afternoon, PaymentMethod::Cash, &[(&parsel, 1)]).await?;
    app.travel_to(store_time(21, 16, 0));
    actions::shifts::close(&mut afternoon, Some(126_000)).await?;
    app.travel_to(store_time(21, 16, 30));
    actions::shifts::open(&budi, ShiftKind::Shift2, 0).await?;
    // Opening the drawer again ends Budi's second shift before anyone counted it.
    app.travel_to(store_time(21, 18, 0));
    let evening = actions::shifts::open(&pemilik, ShiftKind::Reguler, 0).await?;
    sell(&pemilik, &evening, PaymentMethod::Cash, &[(&jeruk, 1_000)]).await?;

    app.get("/reports?date=2026-12-21")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("total.sales", 75_000 + 39_000 + 19_500)
        .equals(
            "cashiers",
            json!([
                {
                    "user_id": budi.id, "name": "Budi", "transactions": 1, "sales": 75_000,
                    "voids": 0, "voided": 0, "returns": 0, "refunded": 0,
                    "cash_short": 0, "cash_over": 1_000, "uncounted_shifts": 1,
                },
                {
                    "user_id": rina.id, "name": "Rina", "transactions": 2, "sales": 19_500 + 39_000 - 19_500,
                    "voids": 1, "voided": 75_000, "returns": 1, "refunded": 19_500,
                    "cash_short": 2_000, "cash_over": 0, "uncounted_shifts": 0,
                },
                {
                    "user_id": pemilik.id, "name": "Iqbal", "transactions": 1, "sales": 19_500,
                    "voids": 0, "voided": 0, "returns": 0, "refunded": 0,
                    "cash_short": 0, "cash_over": 0, "uncounted_shifts": 0,
                },
            ]),
        );
    app.get("/reports?date=2026-12-20")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .has_count("cashiers", 2)
        .equals("cashiers.0.name", "Dewi")
        .equals("cashiers.1.name", "Rina")
        .equals("cashiers.1.sales", 0)
        .equals("cashiers.1.voids", 1)
        .equals("cashiers.1.voided", 19_500);

    Ok(())
}

/// Pays `karyawan` for their shifts up to `last_day` of December 2026, as much as pemilik saw.
async fn pay_wages(pemilik: &User, karyawan: &User, last_day: i8, total: u32) -> laravel::Result<()> {
    let adjustment = Adjustment {
        bonus: 0,
        deduction: 0,
        advance_deduction: 0,
        note: None,
    };
    actions::payrolls::pay(pemilik, karyawan, civil::date(2026, 12, last_day), adjustment, total).await?;

    Ok(())
}

/// The paket's row of the latest packing.
async fn latest_packing() -> laravel::Result<StockMovement> {
    StockMovement::query()
        .filter(StockMovement::kind.eq(MovementKind::Packing))
        .filter(StockMovement::quantity.gt(0))
        .order_by(StockMovement::id.desc())
        .first_or_fail()
        .await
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
