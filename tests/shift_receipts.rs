use app::actions;
use app::actions::orders::NewOrder;
use app::actions::sale_returns::ReturnedLine;
use app::actions::sales::{Payment, SaleLine};
use app::models::{CashOutKind, Customer, PaymentMethod, Product, STORE_TIMEZONE, Sale, Shift, ShiftKind, User};
use laravel::model::create;
use laravel::str;
use laravel::testing::prelude::*;
use laravel::time::{ZonedDateTime, civil};

#[laravel::test]
async fn a_closed_shift_prints_what_it_sold_and_held(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let rina = create!(User::factory() { name: "Rina" }).await?;
    let ani = create!(Customer::factory() { name: "Bu Ani", debt_limit: Some(500_000_u32) }).await?;
    let jeruk = create!(Product::factory() { price: 20_000_u32, stock: 50_000 }).await?;
    let parsel = create!(Product::factory().paket() { price: 75_000_u32, stock: 10 }).await?;
    app.travel_to(store_time(7, 0));
    let order =
        actions::orders::record(&pemilik, None, &parsel_order(&parsel, 25_000, PaymentMethod::Transfer)).await?;

    app.travel_to(store_time(8, 0));
    let mut shift = actions::shifts::open(&rina, ShiftKind::Shift1, 100_000).await?;
    let cash_sale = sell(&rina, &shift, PaymentMethod::Cash, &jeruk, 1_000, None).await?;
    sell(&rina, &shift, PaymentMethod::Qris, &parsel, 1, None).await?;
    let transfer_sale = sell(&rina, &shift, PaymentMethod::Transfer, &jeruk, 2_000, None).await?;
    sell(&rina, &shift, PaymentMethod::Bon, &jeruk, 1_000, Some(&ani)).await?;
    let mistake = sell(&rina, &shift, PaymentMethod::Cash, &parsel, 1, None).await?;
    actions::sales::void(&rina, &mistake, "Salah barang").await?;
    // Only what is left after the deposit comes in now.
    actions::orders::pick_up(&rina, Some(&shift), &order, Some(PaymentMethod::Cash), Some(50_000)).await?;
    actions::orders::record(&rina, Some(&shift), &parsel_order(&parsel, 30_000, PaymentMethod::Cash)).await?;
    actions::debt_payments::record(&rina, Some(&shift), &ani, 10_000, PaymentMethod::Cash).await?;
    actions::cash_outs::record(&rina, &shift, CashOutKind::BiayaToko, 5_000, "Plastik").await?;
    give_back(&rina, &cash_sale, 500, None).await?;
    app.travel_to(store_time(14, 50));
    actions::shifts::close(&mut shift, Some(193_000)).await?;

    // Without an open shift, Rina may still print the shift she just closed.
    let receipt_url = format!("/shifts/{}/receipt", shift.id);
    app.get(&receipt_url)
        .acting_as(&rina)
        .await
        .assert_inertia()
        .component("Shifts/Receipt/Show")
        .equals("shown_shift.id", shift.id)
        .equals("cashier", "Rina")
        .has("settings");

    // What happens later to the shift's receipts still counts for it, but not the next shift's sales or
    // their returns.
    app.travel_to(store_time(15, 0));
    let next = actions::shifts::open(&pemilik, ShiftKind::Reguler, 0).await?;
    let next_sale = sell(&pemilik, &next, PaymentMethod::Cash, &jeruk, 1_000, None).await?;
    give_back(&pemilik, &next_sale, 500, Some(true)).await?;
    give_back(&pemilik, &transfer_sale, 1_000, None).await?;

    for user in [&rina, &pemilik] {
        app.get(&receipt_url)
            .acting_as(user)
            .await
            .assert_inertia()
            .equals(
                "sales",
                json!({
                    "transactions": 5,
                    "cash": 70_000,
                    "qris": 75_000,
                    "transfer": 40_000,
                    "bon": 20_000,
                    "voids": 1,
                    "voided": 75_000,
                    "returns": 2,
                    "refunded": 30_000,
                }),
            )
            .equals(
                "drawer",
                json!({
                    "debt_payments": 10_000,
                    "deposits": 30_000,
                    "refunded_by_suppliers": 0,
                    "cash_taken_out": 5_000,
                    "paid_to_suppliers": 0,
                    "refunded_deposits": 0,
                    "refunded_returns": 10_000,
                    "advances": 0,
                    // Rp100.000 + Rp70.000 + Rp10.000 + Rp30.000 − Rp5.000 − Rp10.000.
                    "expected_cash": 195_000,
                    "cash_difference": -2_000,
                }),
            );
    }

    Ok(())
}

#[laravel::test]
async fn a_split_payment_prints_its_cash_and_the_rest_apart(app: Application) -> laravel::Result<()> {
    let rina = User::factory().create().await?;
    let jeruk = create!(Product::factory() { price: 20_000_u32, stock: 50_000 }).await?;
    app.travel_to(store_time(8, 0));
    let mut shift = actions::shifts::open(&rina, ShiftKind::Shift1, 100_000).await?;
    let line = SaleLine {
        product_id: jeruk.id,
        quantity: 2_000,
        discount: 0,
    };
    let split = Payment {
        method: PaymentMethod::Qris,
        paid_amount: None,
        cash_part: Some(15_000),
        customer_id: None,
    };
    let sale = actions::sales::record(&rina, &shift, str::uuid(), &[line], 0, &split).await?;
    // Half a kilo comes back, and its Rp10.000 goes back in cash from the drawer.
    give_back(&rina, &sale, 500, None).await?;
    actions::shifts::close(&mut shift, Some(105_000)).await?;

    app.get(format!("/shifts/{}/receipt", shift.id))
        .acting_as(&rina)
        .await
        .assert_inertia()
        .equals("sales.cash", 15_000)
        .equals("sales.qris", 25_000)
        .equals("sales.refunded", 10_000)
        .equals("drawer.refunded_returns", 10_000)
        // Rp100.000 + Rp15.000 − Rp10.000.
        .equals("drawer.expected_cash", 105_000)
        .equals("drawer.cash_difference", 0);

    Ok(())
}

#[laravel::test]
async fn only_a_closed_shift_prints_for_its_cashier_and_pemilik(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let rina = User::factory().create().await?;
    let budi = User::factory().create().await?;
    app.travel_to(store_time(8, 0));
    let mut shift = actions::shifts::open(&rina, ShiftKind::Shift1, 100_000).await?;
    let shift_url = format!("/shifts/{}", shift.id);
    let receipt_url = format!("{shift_url}/receipt");

    app.get(&receipt_url).acting_as(&rina).await.assert_forbidden();
    app.get(&shift_url)
        .acting_as(&rina)
        .await
        .assert_inertia()
        .equals("can_print", false);

    // Closed without counting still prints.
    actions::shifts::close(&mut shift, None).await?;
    for user in [&rina, &pemilik] {
        app.get(&receipt_url).acting_as(user).await.assert_ok();
        app.get(&shift_url)
            .acting_as(user)
            .await
            .assert_inertia()
            .equals("can_print", true);
    }
    actions::shifts::open(&budi, ShiftKind::Shift2, 0).await?;
    app.get(&receipt_url).acting_as(&budi).await.assert_forbidden();

    Ok(())
}

fn parsel_order(parsel: &Product, deposit: u32, deposit_method: PaymentMethod) -> NewOrder {
    NewOrder {
        customer_name: "Pak Darto".to_owned(),
        phone: None,
        pickup_on: store_time(8, 0).date(),
        note: None,
        lines: vec![SaleLine {
            product_id: parsel.id,
            quantity: 1,
            discount: 0,
        }],
        deposit,
        deposit_method: Some(deposit_method),
        delivery: None,
    }
}

async fn sell(
    cashier: &User,
    shift: &Shift,
    payment_method: PaymentMethod,
    product: &Product,
    quantity: u32,
    customer: Option<&Customer>,
) -> laravel::Result<Sale> {
    const PLENTY_OF_CASH: u32 = 1_000_000;
    let line = SaleLine {
        product_id: product.id,
        quantity,
        discount: 0,
    };
    let paid_amount = (payment_method != PaymentMethod::Bon).then_some(PLENTY_OF_CASH);

    actions::sales::record(
        cashier,
        shift,
        str::uuid(),
        &[line],
        0,
        &Payment {
            method: payment_method,
            paid_amount,
            cash_part: None,
            customer_id: customer.map(|customer| customer.id),
        },
    )
    .await
}

/// Takes `quantity` of the sale's first line back into stock.
async fn give_back(user: &User, sale: &Sale, quantity: u32, from_drawer: Option<bool>) -> laravel::Result<()> {
    let item = &sale.items().await?[0];
    let line = ReturnedLine {
        sale_item_id: item.id,
        quantity,
        discarded: false,
    };
    actions::sale_returns::record(user, sale, &[line], "Busuk", from_drawer).await?;

    Ok(())
}

fn store_time(hour: i8, minute: i8) -> ZonedDateTime {
    civil::date(2026, 12, 21)
        .at(hour, minute, 0, 0)
        .in_tz(STORE_TIMEZONE)
        .expect("the store's timezone should exist")
}
