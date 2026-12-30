use app::actions;
use app::actions::orders::NewOrder;
use app::actions::sale_returns::ReturnedLine;
use app::actions::sales::{Payment, SaleLine};
use app::models::{Markdown, OfflinePass, PaymentMethod, Product, STORE_TIMEZONE, Sale, SaleItem, Shift, User};
use laravel::model::create;
use laravel::str;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::{ZonedDateTime, civil};
use serde_json::Value;

const PLENTY_OF_CASH: u32 = 1_000_000;

#[laravel::test]
async fn obral_sells_cheaper_until_the_store_day_ends(app: Application) -> laravel::Result<()> {
    app.travel_to(store_time(21, 8, 0));
    // Kasir first, so Iqbal's id isn't the fruit's too.
    let kasir = User::factory().on_shift().create().await?;
    let pemilik = create!(User::factory().pemilik() { name: "Iqbal" }).await?;
    let mangga = mangga().await?;

    start(&app, &kasir, &mangga, 16_000).await.assert_forbidden();
    start(&app, &pemilik, &mangga, 20_000).await.assert_invalid(&["price"]);
    start(&app, &pemilik, &mangga, 0).await.assert_invalid(&["price"]);
    let salak = create!(Product::factory() { price: 20_000_u32, is_active: false }).await?;
    start(&app, &pemilik, &salak, 16_000)
        .await
        .assert_invalid(&["product_id"]);
    start(&app, &pemilik, &mangga, 16_000)
        .await
        .assert_redirect_to("/prices/edit");

    app.get("/prices/edit")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .has_count("markdowns", 1)
        .equals("markdowns.0.product_name", "Mangga")
        .equals("markdowns.0.price", 16_000)
        .equals("markdowns.0.usual_price", 20_000)
        .equals("markdowns.0.created_by", "Iqbal");
    app.get("/sales/create")
        .acting_as(&kasir)
        .await
        .assert_inertia()
        .equals("products.0.markdown_price", 16_000);

    let shift = open_shift(&kasir).await?;
    let on_markdown = sell(&kasir, &shift, &mangga, 1_000).await?;
    assert_eq!(line_of(&on_markdown).await?, (16_000, true, 16_000));
    // Grosir is cheaper than this obral, so a big sale gets grosir.
    let wholesale = sell(&kasir, &shift, &mangga, 6_000).await?;
    assert_eq!(line_of(&wholesale).await?, (15_000, false, 90_000));

    app.travel_to(store_time(22, 8, 0));
    let next_day = sell(&kasir, &shift, &mangga, 1_000).await?;
    assert_eq!(line_of(&next_day).await?, (20_000, false, 20_000));
    app.get("/sales/create")
        .acting_as(&kasir)
        .await
        .assert_inertia()
        .equals("products.0.markdown_price", Value::Null);
    app.get("/prices/edit")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .has_count("markdowns", 0);
    // Yesterday's obral ended with its day, so there is nothing left to end.
    let yesterday = Markdown::query().first_or_fail().await?;
    end(&app, &pemilik, &yesterday).await.assert_invalid(&["markdown"]);
    assert_eq!(Markdown::find_or_fail(yesterday.id).await?.ended_at, None);

    Ok(())
}

#[laravel::test]
async fn pemilik_change_or_end_obral_before_the_day_does(app: Application) -> laravel::Result<()> {
    app.travel_to(store_time(21, 8, 0));
    let pemilik = User::factory().pemilik().create().await?;
    let kasir = User::factory().on_shift().create().await?;
    let mangga = mangga().await?;
    let shift = open_shift(&kasir).await?;

    start(&app, &pemilik, &mangga, 16_000).await;
    app.travel_to(store_time(21, 9, 0));
    start(&app, &pemilik, &mangga, 14_000).await;
    let first = Markdown::query().order_by(Markdown::id).first_or_fail().await?;
    assert_eq!(
        (first.ended_at, first.ended_by),
        (Some(store_time(21, 9, 0).timestamp()), Some(pemilik.id))
    );
    let cheaper = sell(&kasir, &shift, &mangga, 1_000).await?;
    assert_eq!(line_of(&cheaper).await?, (14_000, true, 14_000));

    let running = Markdown::query().order_by(Markdown::id.desc()).first_or_fail().await?;
    end(&app, &kasir, &running).await.assert_forbidden();
    app.travel_to(store_time(21, 10, 0));
    end(&app, &pemilik, &running).await.assert_redirect_to("/prices/edit");
    end(&app, &pemilik, &running).await.assert_invalid(&["markdown"]);
    let ended = Markdown::find_or_fail(running.id).await?;
    assert_eq!(
        (ended.ended_at, ended.ended_by),
        (Some(store_time(21, 10, 0).timestamp()), Some(pemilik.id))
    );

    let usual = sell(&kasir, &shift, &mangga, 1_000).await?;
    assert_eq!(line_of(&usual).await?, (20_000, false, 20_000));

    Ok(())
}

#[laravel::test]
async fn orders_keep_the_usual_price_since_they_are_picked_up_later(app: Application) -> laravel::Result<()> {
    app.travel_to(store_time(21, 8, 0));
    let pemilik = User::factory().pemilik().create().await?;
    let kasir = User::factory().on_shift().create().await?;
    let mangga = mangga().await?;
    start(&app, &pemilik, &mangga, 16_000).await;

    let order = NewOrder {
        customer_name: "Bu Sari".to_owned(),
        phone: None,
        pickup_on: civil::date(2026, 12, 22),
        note: None,
        lines: vec![line(&mangga, 1_000)],
        deposit: 0,
        deposit_method: None,
        delivery: None,
    };
    let order = actions::orders::record(&kasir, None, &order).await?;

    assert_eq!(order.items().await?[0].price, 20_000);
    app.get("/orders/create")
        .acting_as(&kasir)
        .await
        .assert_inertia()
        .equals("products.0.markdown_price", Value::Null);

    Ok(())
}

#[laravel::test]
async fn an_offline_sale_at_obral_counts_as_obral_while_it_runs(app: Application) -> laravel::Result<()> {
    app.travel_to(store_time(21, 8, 0));
    let pemilik = User::factory().pemilik().create().await?;
    let kasir = User::factory().on_shift().create().await?;
    let mangga = mangga().await?;
    start(&app, &pemilik, &mangga, 16_000).await;

    let on_time = offline_sale(&kasir, &mangga, 1).await?;
    send(&app, &kasir, &on_time).await.assert_no_content();
    let saved = Sale::query().first_or_fail().await?;
    assert!(!saved.needs_review);
    assert_eq!(line_of(&saved).await?, (16_000, true, 16_000));

    // Sent after the obral ended, the server prices it at the usual price, just like a price change.
    let late = offline_sale(&kasir, &mangga, 2).await?;
    let running = Markdown::query().first_or_fail().await?;
    end(&app, &pemilik, &running).await;
    send(&app, &kasir, &late).await.assert_no_content();
    let flagged = Sale::query().order_by(Sale::id.desc()).first_or_fail().await?;
    assert!(flagged.needs_review);
    assert_eq!(line_of(&flagged).await?, (16_000, false, 16_000));

    Ok(())
}

#[laravel::test]
async fn reports_say_how_much_sold_at_obral(app: Application) -> laravel::Result<()> {
    app.travel_to(store_time(21, 8, 0));
    let pemilik = User::factory().pemilik().create().await?;
    let kasir = User::factory().on_shift().create().await?;
    let mangga = mangga().await?;
    let shift = open_shift(&kasir).await?;
    let usual = sell(&kasir, &shift, &mangga, 1_000).await?;
    start(&app, &pemilik, &mangga, 16_000).await;
    let on_markdown = sell(&kasir, &shift, &mangga, 2_000).await?;
    for (sale, quantity) in [(&on_markdown, 500), (&usual, 200)] {
        let line = ReturnedLine {
            sale_item_id: sale.items().await?[0].id,
            quantity,
            discarded: false,
        };
        actions::sale_returns::record(&kasir, sale, &[line], "Busuk", Some(false)).await?;
    }

    app.get("/reports?period=hari&date=2026-12-21")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("product_earnings.0.sold", 2_300)
        .equals("product_earnings.0.markdown_sold", 1_500);

    Ok(())
}

#[laravel::test]
async fn labels_print_the_obral_price(app: Application) -> laravel::Result<()> {
    app.travel_to(store_time(21, 8, 0));
    let pemilik = User::factory().pemilik().create().await?;
    let mangga = mangga().await?;

    app.travel_to(store_time(22, 8, 0));
    start(&app, &pemilik, &mangga, 16_000).await;

    app.get("/price-labels")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("products.0.markdown_price", 16_000)
        .equals("products.0.changed_today", true);

    Ok(())
}

async fn start(app: &Application, user: &User, product: &Product, price: u32) -> TestResponse {
    app.post("/markdowns")
        .acting_as(user)
        .json(json!({ "product_id": product.id, "price": price }))
        .await
}

async fn end(app: &Application, user: &User, markdown: &Markdown) -> TestResponse {
    app.delete(format!("/markdowns/{}", markdown.id)).acting_as(user).await
}

/// Rp20.000 a kg, or Rp15.000 from 5 kg.
async fn mangga() -> laravel::Result<Product> {
    create!(Product::factory() {
        name: "Mangga",
        price: 20_000_u32,
        wholesale_price: 15_000_u32,
        wholesale_min_gram: 5_000_u32,
        stock: 50_000,
        avg_cost: 12_000_u32,
    })
    .await
}

async fn open_shift(cashier: &User) -> laravel::Result<Shift> {
    Ok(Shift::open_for(cashier)
        .await?
        .expect("the cashier should have an open shift"))
}

fn line(product: &Product, quantity: u32) -> SaleLine {
    SaleLine {
        product_id: product.id,
        quantity,
        discount: 0,
    }
}

async fn sell(cashier: &User, shift: &Shift, product: &Product, quantity: u32) -> laravel::Result<Sale> {
    actions::sales::record(
        cashier,
        shift,
        str::uuid(),
        &[line(product, quantity)],
        0,
        &Payment {
            method: PaymentMethod::Cash,
            paid_amount: Some(PLENTY_OF_CASH),
            cash_part: None,
            customer_id: None,
        },
    )
    .await
}

/// The price, whether it was obral, and the subtotal of a sale's only line.
async fn line_of(sale: &Sale) -> laravel::Result<(u32, bool, u32)> {
    let item = SaleItem::query()
        .filter(SaleItem::sale_id.eq(sale.id))
        .first_or_fail()
        .await?;

    Ok((item.price, item.is_markdown, item.subtotal))
}

async fn send(app: &Application, user: &User, sale: &Value) -> TestResponse {
    app.post("/offline-sales").acting_as(user).json(sale.clone()).await
}

/// 1 kg of mangga at the obral price, paid in cash, as the browser keeps it.
async fn offline_sale(cashier: &User, mangga: &Product, sequence: u32) -> laravel::Result<Value> {
    let shift = open_shift(cashier).await?;

    Ok(json!({
        "uuid": str::uuid(),
        "offline_pass": OfflinePass::issue(cashier)?,
        "shift_uuid": shift.uuid,
        "sequence": sequence,
        "created_at": laravel::now().timestamp(),
        "payment_method": "cash",
        "paid_amount": 20_000,
        "total": 16_000,
        "items": [{ "product_id": mangga.id, "price": 16_000, "quantity": 1_000 }],
    }))
}

fn store_time(day: i8, hour: i8, minute: i8) -> ZonedDateTime {
    civil::date(2026, 12, day)
        .at(hour, minute, 0, 0)
        .in_tz(STORE_TIMEZONE)
        .expect("the store's timezone should exist")
}
