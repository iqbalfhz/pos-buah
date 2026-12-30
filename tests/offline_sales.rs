use app::actions;
use app::models::{
    Customer, OfflinePass, PaymentMethod, Product, STORE_TIMEZONE, Sale, SaleItem, Settings, Shift, ShiftKind, User,
};
use laravel::model::{create, update};
use laravel::str;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::{ZonedDateTime, civil};
use serde_json::Value;

const MAX_SALE_LINES: usize = 100;

#[laravel::test]
async fn an_offline_sale_is_saved_as_printed(app: Application) -> laravel::Result<()> {
    app.travel_to(store_time(10, 0));
    let kasir = User::factory().on_shift().create().await?;
    let jeruk = jeruk().await?;
    let sale = offline_sale(&kasir, &jeruk, store_time(10, 30), 4).await?;

    // Someone else is logged in by the time the connection is back...
    app.travel_to(store_time(11, 0));
    let pemilik = User::factory().pemilik().create().await?;
    send(&app, &pemilik, &sale).await.assert_no_content();

    let saved = Sale::query().first_or_fail().await?;
    assert_eq!(saved.number, "21-12-26-1030-OFF-0004");
    assert_eq!(saved.user_id, kasir.id);
    assert_eq!(saved.created_at, store_time(10, 30).timestamp());
    assert_eq!(
        (saved.total, saved.paid_amount, saved.change_amount),
        (24_500, 50_000, 25_500)
    );
    assert!(saved.is_offline);
    assert!(!saved.needs_review);

    let item = SaleItem::query().first_or_fail().await?;
    assert_eq!((item.price, item.quantity, item.subtotal), (19_500, 1_250, 24_375));
    assert_eq!(Product::find_or_fail(jeruk.id).await?.stock, 8_750);

    Ok(())
}

#[laravel::test]
async fn a_sale_priced_differently_is_kept_but_flagged(app: Application) -> laravel::Result<()> {
    let kasir = User::factory().on_shift().create().await?;
    let mut jeruk = jeruk().await?;
    let sale = offline_sale(&kasir, &jeruk, laravel::now(), 1).await?;
    update!(jeruk {
        price: 24_000_u32,
        is_active: false,
    })
    .await?;

    send(&app, &kasir, &sale).await.assert_no_content();

    let saved = Sale::query().first_or_fail().await?;
    assert!(saved.needs_review);
    assert_eq!((saved.total, saved.recalculated_total), (24_500, Some(30_000)));
    assert_eq!(SaleItem::query().first_or_fail().await?.price, 19_500);

    Ok(())
}

#[laravel::test]
async fn offline_discounts_and_tax_are_saved_as_printed(app: Application) -> laravel::Result<()> {
    let kasir = User::factory().on_shift().create().await?;
    let mut jeruk = jeruk().await?;
    let mut settings = Settings::current().await?;
    update!(settings {
        tax_percent: 11_u32,
        max_discount_percent: 10_u32,
    })
    .await?;
    // 11% of Rp22.000 is Rp2.420, and Rp24.420 rounds to Rp24.500...
    let mut sale = offline_sale(&kasir, &jeruk, laravel::now(), 1).await?;
    sale["items"][0]["discount"] = json!(2_375);
    sale["tax_percent"] = json!(11);

    send(&app, &kasir, &sale).await.assert_no_content();

    let saved = Sale::query().first_or_fail().await?;
    assert_eq!((saved.tax_percent, saved.tax, saved.total), (11, 2_420, 24_500));
    assert!(!saved.needs_review);
    let item = SaleItem::query().first_or_fail().await?;
    assert_eq!((item.discount, item.subtotal), (2_375, 22_000));

    // The price fell below the discount before this one arrived, but the customer is long gone...
    let mut sale = offline_sale(&kasir, &jeruk, laravel::now(), 2).await?;
    sale["items"][0]["discount"] = json!(2_375);
    sale["tax_percent"] = json!(11);
    update!(jeruk { price: 1_000_u32 }).await?;

    send(&app, &kasir, &sale).await.assert_no_content();

    let saved = Sale::query().latest(Sale::id).first_or_fail().await?;
    assert_eq!((saved.total, saved.recalculated_total), (24_500, Some(0)));
    assert!(saved.needs_review);

    Ok(())
}

#[laravel::test]
async fn an_offline_potongan_is_saved_as_printed_and_flagged_over_the_limit(app: Application) -> laravel::Result<()> {
    let kasir = User::factory().on_shift().create().await?;
    let jeruk = jeruk().await?;
    let mut settings = Settings::current().await?;
    update!(settings {
        max_discount_percent: 10_u32
    })
    .await?;
    // Rp24.375 of jeruk, with a Rp2.375 potongan.
    let with_potongan = async |sequence: u32, cart_discount: u32, total: u32| -> laravel::Result<Value> {
        let mut sale = offline_sale(&kasir, &jeruk, laravel::now(), sequence).await?;
        sale["cart_discount"] = json!(cart_discount);
        sale["total"] = json!(total);
        Ok(sale)
    };

    send(&app, &kasir, &with_potongan(1, 2_375, 22_000).await?)
        .await
        .assert_no_content();

    let saved = Sale::query().first_or_fail().await?;
    assert_eq!((saved.total, saved.recalculated_total), (22_000, Some(22_000)));
    assert!(!saved.needs_review);
    let item = SaleItem::query().first_or_fail().await?;
    assert_eq!((item.discount, item.cart_discount, item.subtotal), (0, 2_375, 22_000));

    // 10% of Rp24.375 is Rp2.437, so the fruit left anyway, but pemilik get to look.
    send(&app, &kasir, &with_potongan(2, 2_500, 22_000).await?)
        .await
        .assert_no_content();
    let saved = Sale::query().latest(Sale::id).first_or_fail().await?;
    assert_eq!((saved.total, saved.recalculated_total), (22_000, Some(22_000)));
    assert!(saved.needs_review);

    // Nobody can take off more than the belanjaan.
    send(&app, &kasir, &with_potongan(3, 24_376, 0).await?)
        .await
        .assert_invalid(&["cart_discount"]);
    assert_eq!(Sale::query().count().await?, 2);

    // The price fell below the potongan before this one arrived, which then takes all of it.
    let sale = with_potongan(4, 20_000, 4_500).await?;
    let mut jeruk = jeruk;
    update!(jeruk { price: 10_000_u32 }).await?;
    send(&app, &kasir, &sale).await.assert_no_content();
    let saved = Sale::query().latest(Sale::id).first_or_fail().await?;
    assert_eq!((saved.total, saved.recalculated_total), (4_500, Some(0)));
    assert!(saved.needs_review);

    Ok(())
}

#[laravel::test]
async fn offline_discounts_over_the_limit_are_flagged(app: Application) -> laravel::Result<()> {
    let kasir = User::factory().on_shift().create().await?;
    let jeruk = jeruk().await?;
    let mut sale = offline_sale(&kasir, &jeruk, laravel::now(), 1).await?;
    sale["items"][0]["discount"] = json!(4_375);
    sale["total"] = json!(20_000);

    send(&app, &kasir, &sale).await.assert_no_content();

    let saved = Sale::query().first_or_fail().await?;
    assert_eq!((saved.total, saved.recalculated_total), (20_000, Some(20_000)));
    assert!(saved.needs_review);

    // A made-up price can't hide that the fruit was given away...
    let mut settings = Settings::current().await?;
    update!(settings {
        max_discount_percent: 10_u32
    })
    .await?;
    let mut sale = offline_sale(&kasir, &jeruk, laravel::now(), 2).await?;
    sale["items"][0]["price"] = json!(195_000);
    sale["items"][0]["discount"] = json!(24_375);
    sale["total"] = json!(0);

    send(&app, &kasir, &sale).await.assert_no_content();

    let saved = Sale::query().latest(Sale::id).first_or_fail().await?;
    assert_eq!((saved.total, saved.recalculated_total), (0, Some(0)));
    assert!(saved.needs_review);

    Ok(())
}

#[laravel::test]
async fn sending_the_same_sale_twice_saves_it_once(app: Application) -> laravel::Result<()> {
    let kasir = User::factory().on_shift().create().await?;
    let jeruk = jeruk().await?;
    let sale = offline_sale(&kasir, &jeruk, laravel::now(), 1).await?;

    send(&app, &kasir, &sale).await.assert_no_content();
    send(&app, &kasir, &sale).await.assert_no_content();

    assert_eq!(Sale::query().count().await?, 1);
    assert_eq!(Product::find_or_fail(jeruk.id).await?.stock, 8_750);

    Ok(())
}

#[laravel::test]
async fn a_sale_saved_online_without_an_answer_takes_the_printed_receipt(app: Application) -> laravel::Result<()> {
    app.travel_to(store_time(10, 30));
    let kasir = User::factory().on_shift().create().await?;
    let jeruk = jeruk().await?;
    let offline = offline_sale(&kasir, &jeruk, store_time(10, 30), 1).await?;
    let online = json!({
        "uuid": offline["uuid"],
        "payment_method": "qris",
        "cash_part": 20_000,
        "items": [{ "product_id": jeruk.id, "quantity": 1_250 }],
    });

    app.post("/sales").acting_as(&kasir).json(online.clone()).await;
    let receipt = format!("/sales/{}", Sale::query().first_or_fail().await?.id);
    app.post("/sales")
        .acting_as(&kasir)
        .json(online)
        .await
        .assert_redirect_to(&receipt);
    send(&app, &kasir, &offline).await.assert_no_content();

    assert_eq!(Sale::query().count().await?, 1);
    assert_eq!(Product::find_or_fail(jeruk.id).await?.stock, 8_750);
    let saved = Sale::query().first_or_fail().await?;
    assert_eq!(saved.number, "21-12-26-1030-OFF-0001");
    // The printed receipt was paid all in cash.
    assert_eq!((saved.payment_method, saved.cash_part), (PaymentMethod::Cash, 0));
    assert!(saved.is_offline);
    assert!(!saved.needs_review);

    Ok(())
}

#[laravel::test]
async fn a_bon_saved_without_an_answer_becomes_the_printed_receipt(app: Application) -> laravel::Result<()> {
    let kasir = User::factory().on_shift().create().await?;
    let jeruk = jeruk().await?;
    let siti = Customer::factory().create().await?;
    let offline = offline_sale(&kasir, &jeruk, laravel::now(), 1).await?;

    // The bon reached the server, but the cashier never saw it and the customer paid cash instead...
    app.post("/sales")
        .acting_as(&kasir)
        .json(json!({
            "uuid": offline["uuid"],
            "payment_method": "bon",
            "customer_id": siti.id,
            "items": [{ "product_id": jeruk.id, "quantity": 1_250 }],
        }))
        .await
        .assert_redirect();
    send(&app, &kasir, &offline).await.assert_no_content();

    let saved = Sale::query().first_or_fail().await?;
    assert_eq!(saved.payment_method, PaymentMethod::Cash);
    assert_eq!((saved.customer_id, saved.customer_debt), (None, None));
    assert_eq!(siti.debt().await?, 0);

    Ok(())
}

#[laravel::test]
async fn bon_is_refused_offline(app: Application) -> laravel::Result<()> {
    let kasir = User::factory().on_shift().create().await?;
    let jeruk = jeruk().await?;
    let mut sale = offline_sale(&kasir, &jeruk, laravel::now(), 1).await?;
    sale["payment_method"] = json!("bon");

    send(&app, &kasir, &sale).await.assert_invalid(&["payment_method"]);
    assert_eq!(Sale::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn an_offline_sale_may_be_paid_partly_in_cash(app: Application) -> laravel::Result<()> {
    let kasir = User::factory().on_shift().create().await?;
    let jeruk = jeruk().await?;
    for (method, cash_part) in [("cash", 20_000), ("qris", 0), ("qris", 24_500)] {
        let mut sale = offline_sale(&kasir, &jeruk, laravel::now(), 1).await?;
        sale["payment_method"] = json!(method);
        sale["cash_part"] = json!(cash_part);
        send(&app, &kasir, &sale).await.assert_invalid(&["cash_part"]);
    }
    assert_eq!(Sale::query().count().await?, 0);

    for (sequence, method) in [(1, "transfer"), (2, "qris")] {
        let mut sale = offline_sale(&kasir, &jeruk, laravel::now(), sequence).await?;
        sale["payment_method"] = json!(method);
        sale["paid_amount"] = json!(24_500);
        sale["cash_part"] = json!(20_000);
        send(&app, &kasir, &sale).await.assert_no_content();
    }

    let saved: Vec<_> = Sale::query()
        .order_by(Sale::id)
        .get()
        .await?
        .into_iter()
        .map(|sale| {
            (
                sale.payment_method,
                sale.cash_part,
                sale.paid_amount,
                sale.change_amount,
            )
        })
        .collect();
    assert_eq!(
        saved,
        [
            (PaymentMethod::Transfer, 20_000, 24_500, 0),
            (PaymentMethod::Qris, 20_000, 24_500, 0)
        ]
    );

    Ok(())
}

#[laravel::test]
async fn online_and_offline_receipts_share_one_daily_sequence(app: Application) -> laravel::Result<()> {
    app.travel_to(store_time(10, 0));
    let kasir = User::factory().on_shift().create().await?;
    let jeruk = jeruk().await?;

    app.get("/sales/create")
        .acting_as(&kasir)
        .await
        .assert_inertia()
        .equals("last_receipt.day", "2026-12-21")
        .equals("last_receipt.sequence", 0);

    for sequence in [1, 2] {
        let sale = offline_sale(&kasir, &jeruk, store_time(10, 0), sequence).await?;
        send(&app, &kasir, &sale).await.assert_no_content();
    }
    app.post("/sales")
        .acting_as(&kasir)
        .json(json!({
            "uuid": str::uuid(),
            "payment_method": "qris",
            "items": [{ "product_id": jeruk.id, "quantity": 500 }],
        }))
        .await;
    assert_eq!(
        Sale::query().latest(Sale::id).first_or_fail().await?.number,
        "21-12-26-1000-0003"
    );

    // Another sale can't take a number that's already on a receipt...
    let duplicate = offline_sale(&kasir, &jeruk, store_time(10, 0), 2).await?;
    send(&app, &kasir, &duplicate).await.assert_invalid(&["sequence"]);
    assert_eq!(Sale::query().count().await?, 3);

    Ok(())
}

#[laravel::test]
async fn sales_arrive_after_their_shift_ended(app: Application) -> laravel::Result<()> {
    app.travel_to(store_time(9, 0));
    let kasir = User::factory().create().await?;
    let shift = actions::shifts::open(&kasir, ShiftKind::Shift1, 0).await?;
    let jeruk = jeruk().await?;
    let on_time = offline_sale(&kasir, &jeruk, store_time(14, 50), 1).await?;
    let too_late = offline_sale(&kasir, &jeruk, store_time(15, 30), 2).await?;

    // Shift 1 is over, but sending its sales doesn't log anyone out...
    app.travel_to(store_time(15, 40));
    send(&app, &kasir, &on_time).await.assert_no_content();
    send(&app, &kasir, &too_late).await.assert_no_content();

    let sales = Sale::query().order_by(Sale::id).get().await?;
    assert!(sales.iter().all(|sale| sale.shift_id == shift.id));
    let flags: Vec<bool> = sales.iter().map(|sale| sale.needs_review).collect();
    assert_eq!(flags, [false, true]);

    Ok(())
}

#[laravel::test]
async fn a_sale_must_come_from_the_cashier_of_its_shift(app: Application) -> laravel::Result<()> {
    let kasir = User::factory().on_shift().create().await?;
    let jeruk = jeruk().await?;
    let sale = offline_sale(&kasir, &jeruk, laravel::now(), 1).await?;

    app.post("/offline-sales")
        .json(sale.clone())
        .await
        .assert_unauthorized();

    let mut forged = sale.clone();
    forged["offline_pass"] = json!("1");
    send(&app, &kasir, &forged).await.assert_invalid(&["offline_pass"]);

    let other = User::factory().create().await?;
    let mut borrowed = sale.clone();
    borrowed["offline_pass"] = json!(OfflinePass::issue(&other)?);
    send(&app, &kasir, &borrowed).await.assert_invalid(&["shift_uuid"]);

    let mut short = sale;
    short["paid_amount"] = json!(1_000);
    send(&app, &kasir, &short).await.assert_invalid(&["paid_amount"]);

    assert_eq!(Sale::query().count().await?, 0);
    assert_eq!(Product::find_or_fail(jeruk.id).await?.stock, 10_000);

    Ok(())
}

#[laravel::test]
async fn an_offline_sale_holds_at_most_100_lines(app: Application) -> laravel::Result<()> {
    let kasir = User::factory().on_shift().create().await?;
    let jeruk = jeruk().await?;
    let mut sale = offline_sale(&kasir, &jeruk, laravel::now(), 1).await?;
    sale["items"] = json!(vec![sale["items"][0].clone(); MAX_SALE_LINES + 1]);

    send(&app, &kasir, &sale).await.assert_invalid(&["items"]);

    assert_eq!(Sale::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn a_sale_from_the_future_is_flagged_and_counts_today(app: Application) -> laravel::Result<()> {
    app.travel_to(store_time(10, 0));
    let kasir = User::factory().on_shift().create().await?;
    let jeruk = jeruk().await?;
    let sale = offline_sale(&kasir, &jeruk, store_time(10, 0).tomorrow()?, 1).await?;

    send(&app, &kasir, &sale).await.assert_no_content();

    let saved = Sale::query().first_or_fail().await?;
    assert!(saved.needs_review);
    assert_eq!(saved.number, "22-12-26-1000-OFF-0001");
    assert_eq!(saved.created_at, store_time(10, 0).timestamp());

    Ok(())
}

#[laravel::test]
async fn cashiers_cannot_rewrite_each_others_sales(app: Application) -> laravel::Result<()> {
    let victim = User::factory().on_shift().create().await?;
    let thief = User::factory().on_shift().create().await?;
    let jeruk = jeruk().await?;
    let uuid = str::uuid();
    app.post("/sales")
        .acting_as(&victim)
        .json(json!({
            "uuid": uuid,
            "payment_method": "qris",
            "items": [{ "product_id": jeruk.id, "quantity": 1_250 }],
        }))
        .await;
    let mut rewritten = offline_sale(&thief, &jeruk, laravel::now(), 1).await?;
    rewritten["uuid"] = json!(uuid);
    rewritten["total"] = json!(500);

    send(&app, &thief, &rewritten).await.assert_invalid(&["uuid"]);
    assert_eq!(Sale::query().first_or_fail().await?.total, 24_500);

    Ok(())
}

#[laravel::test]
async fn pemilik_clear_flagged_sales(app: Application) -> laravel::Result<()> {
    let kasir = User::factory().on_shift().create().await?;
    let pemilik = User::factory().pemilik().create().await?;
    let mut jeruk = jeruk().await?;
    let sale = offline_sale(&kasir, &jeruk, laravel::now(), 1).await?;
    update!(jeruk { price: 24_000_u32 }).await?;
    send(&app, &kasir, &sale).await;
    let sale = Sale::query().first_or_fail().await?;
    let receipt = format!("/sales/{}", sale.id);
    let review = format!("{receipt}/reviews");

    app.get("/reports")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .has_count("sales_to_review", 1)
        .equals("sales_to_review.0.id", sale.id);
    app.get(&receipt)
        .acting_as(&kasir)
        .await
        .assert_inertia()
        .equals("can_review", false)
        .missing("sale.uuid");
    app.post(&review).acting_as(&kasir).await.assert_forbidden();
    app.get(&receipt)
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("can_review", true);

    app.post(&review).acting_as(&pemilik).await.assert_redirect_to(&receipt);

    app.get("/reports")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .has_count("sales_to_review", 0);

    Ok(())
}

#[laravel::test]
async fn the_offline_screen_opens_for_everyone_without_data(app: Application) -> laravel::Result<()> {
    app.get("/offline-sales/create")
        .await
        .assert_inertia()
        .component("OfflineSales/Create")
        .equals("user", Value::Null)
        .missing("products");

    Ok(())
}

async fn send(app: &Application, user: &User, sale: &Value) -> TestResponse {
    app.post("/offline-sales").acting_as(user).json(sale.clone()).await
}

/// 1,25 kg of jeruk paid in cash, as the browser keeps it.
async fn offline_sale(
    cashier: &User,
    jeruk: &Product,
    sold_at: ZonedDateTime,
    sequence: u32,
) -> laravel::Result<Value> {
    let shift = Shift::open_for(cashier)
        .await?
        .expect("the cashier should have an open shift");

    Ok(json!({
        "uuid": str::uuid(),
        "offline_pass": OfflinePass::issue(cashier)?,
        "shift_uuid": shift.uuid,
        "sequence": sequence,
        "created_at": sold_at.timestamp(),
        "payment_method": "cash",
        "paid_amount": 50_000,
        "total": 24_500,
        "items": [{ "product_id": jeruk.id, "price": 19_500, "quantity": 1_250 }],
    }))
}

async fn jeruk() -> laravel::Result<Product> {
    create!(Product::factory() {
        price: 19_500_u32,
        stock: 10_000,
    })
    .await
}

fn store_time(hour: i8, minute: i8) -> ZonedDateTime {
    civil::date(2026, 12, 21)
        .at(hour, minute, 0, 0)
        .in_tz(STORE_TIMEZONE)
        .expect("the store's timezone should exist")
}
