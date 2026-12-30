use app::actions;
use app::actions::orders::{Delivery, NewOrder};
use app::actions::sale_returns::ReturnedLine;
use app::actions::sales::{Payment, SaleLine};
use app::actions::stock::{FruitPortion, StockCount};
use app::models::{
    CashOutKind, ChangeLog, Customer, DepositOutcome, MovementKind, PaperWidth, PaymentKind, PaymentMethod, Payroll,
    Product, STORE_TIMEZONE, Sale, Settings, Shift, ShiftKind, StockMovement, StockPayment, Supplier, User,
};
use laravel::model::{create, update};
use laravel::str;
use laravel::testing::prelude::*;
use laravel::time::{ZonedDateTime, civil};
use serde::Deserialize;
use serde_json::Value;

const PLENTY_OF_CASH: u32 = 1_000_000;

/// One row of the activity page, without its time.
#[derive(Debug, PartialEq, Deserialize)]
struct Listed {
    title: String,
    user: Option<String>,
    details: Vec<String>,
    amount: Option<u64>,
    href: String,
}

#[laravel::test]
async fn cash_moved_by_hand_is_listed_newest_first_with_who_did_it(app: Application) -> laravel::Result<()> {
    let pemilik = create!(User::factory().pemilik() { name: "Iqbal" }).await?;
    let rina = create!(User::factory() { name: "Rina" }).await?;
    app.travel_to(store_time(28, 20, 0));
    let mut shift = actions::shifts::open(&rina, ShiftKind::Shift2, 100_000).await?;
    app.travel_to(store_time(28, 20, 30));
    let plastic = actions::cash_outs::record(&rina, &shift, CashOutKind::BiayaToko, 20_000, "Plastik").await?;

    // Yesterday's cash out, cancelled today, is on today's list only by its cancellation.
    app.travel_to(store_time(29, 8, 0));
    actions::cash_outs::cancel(&pemilik, &plastic, "Salah catat").await?;
    app.travel_to(store_time(29, 9, 0));
    let ice = actions::cash_outs::record(&rina, &shift, CashOutKind::BiayaToko, 15_000, "Es batu").await?;
    app.travel_to(store_time(29, 10, 0));
    let electricity = actions::expenses::record(&pemilik, civil::date(2026, 12, 29), 300_000, "Listrik").await?;
    app.travel_to(store_time(29, 10, 30));
    actions::expenses::cancel(&pemilik, &electricity, "Dobel").await?;
    app.travel_to(store_time(29, 21, 0));
    actions::shifts::close(&mut shift, Some(85_000)).await?;

    let expenses = "/expenses?date=2026-12-29";
    assert_eq!(
        activities(&app, &pemilik, "?date=2026-12-29").await,
        [
            listed(
                "Tutup shift · Shift 2",
                &rina,
                &[],
                Some(85_000),
                &format!("/shifts/{}", shift.id)
            ),
            listed(
                "Batal biaya di luar laci",
                &pemilik,
                &["Dobel"],
                Some(300_000),
                expenses
            ),
            listed("Biaya di luar laci", &pemilik, &["Listrik"], Some(300_000), expenses),
            listed(
                "Kas keluar · Biaya toko",
                &rina,
                &["Es batu"],
                Some(15_000),
                &format!("/cash-outs/{}", ice.id)
            ),
            listed(
                "Batal kas keluar · Biaya toko",
                &pemilik,
                &["Salah catat"],
                Some(20_000),
                &format!("/cash-outs/{}", plastic.id)
            ),
        ]
    );
    assert_eq!(
        activities(&app, &pemilik, "?date=2026-12-28").await,
        [
            listed(
                "Kas keluar · Biaya toko",
                &rina,
                &["Plastik"],
                Some(20_000),
                &format!("/cash-outs/{}", plastic.id)
            ),
            listed(
                "Buka shift · Shift 2",
                &rina,
                &[],
                Some(100_000),
                &format!("/shifts/{}", shift.id)
            ),
        ]
    );

    Ok(())
}

#[laravel::test]
async fn a_shift_ended_without_counting_says_so(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let rina = create!(User::factory() { name: "Rina" }).await?;
    app.travel_to(store_time(29, 7, 0));
    let mut shift = actions::shifts::open(&rina, ShiftKind::Shift1, 0).await?;
    app.travel_to(store_time(29, 15, 0));
    actions::shifts::close(&mut shift, None).await?;

    let href = format!("/shifts/{}", shift.id);
    assert_eq!(
        activities(&app, &pemilik, "?date=2026-12-29").await,
        [
            listed("Shift berakhir · Shift 1", &rina, &["Belum dihitung"], None, &href),
            listed("Buka shift · Shift 1", &rina, &[], Some(0), &href),
        ]
    );

    Ok(())
}

#[laravel::test]
async fn debts_paid_off_are_listed_with_who_took_or_paid_the_money(app: Application) -> laravel::Result<()> {
    let pemilik = create!(User::factory().pemilik() { name: "Iqbal" }).await?;
    let rina = create!(User::factory() { name: "Rina" }).await?;
    let ani = create!(Customer::factory() { name: "Bu Ani" }).await?;
    let segar = create!(Supplier::factory() { name: "CV Segar" }).await?;
    let mangga = fruit("Mangga").await?;
    app.travel_to(store_time(29, 7, 0));
    let shift = actions::shifts::open(&rina, ShiftKind::Shift2, 0).await?;
    sell(&rina, &shift, &mangga, 2_000, PaymentMethod::Bon, Some(&ani)).await?;
    app.travel_to(store_time(29, 8, 0));
    let debt_payment = actions::debt_payments::record(&rina, Some(&shift), &ani, 30_000, PaymentMethod::Cash).await?;
    app.travel_to(store_time(29, 8, 30));
    actions::debt_payments::cancel(&pemilik, &debt_payment, "Salah pelanggan").await?;
    app.travel_to(store_time(29, 9, 0));
    actions::stock::receive(&pemilik, mangga.id, 5_000, 75_000, 0, &segar, StockPayment::Tempo).await?;
    let entry = latest(MovementKind::Masuk).await?;
    app.travel_to(store_time(29, 10, 0));
    let supplier_payment = actions::supplier_payments::record(&pemilik, None, &segar, 50_000).await?;
    app.travel_to(store_time(29, 10, 30));
    actions::supplier_payments::cancel(&pemilik, &supplier_payment, "Belum dibayar").await?;

    let debt_payment_href = format!("/debt-payments/{}", debt_payment.id);
    let supplier_payment_href = format!("/supplier-payments/{}", supplier_payment.id);
    assert_eq!(
        activities(&app, &pemilik, "?date=2026-12-29").await,
        [
            listed(
                "Batal bayar pemasok · CV Segar",
                &pemilik,
                &["Belum dibayar"],
                Some(50_000),
                &supplier_payment_href
            ),
            listed(
                "Bayar pemasok · CV Segar",
                &pemilik,
                &[],
                Some(50_000),
                &supplier_payment_href
            ),
            listed(
                "Stok masuk · Mangga",
                &pemilik,
                &["5 kg dari CV Segar, tempo"],
                Some(75_000),
                &format!("/stock-entries/{}", entry.id)
            ),
            listed(
                "Batal bayar bon · Bu Ani",
                &pemilik,
                &["Salah pelanggan"],
                Some(30_000),
                &debt_payment_href
            ),
            listed("Bayar bon · Bu Ani", &rina, &[], Some(30_000), &debt_payment_href),
            listed(
                "Buka shift · Shift 2",
                &rina,
                &[],
                Some(0),
                &format!("/shifts/{}", shift.id)
            ),
        ]
    );

    Ok(())
}

#[laravel::test]
async fn stock_changes_are_listed_with_their_value(app: Application) -> laravel::Result<()> {
    let pemilik = create!(User::factory().pemilik() { name: "Iqbal" }).await?;
    let rina = create!(User::factory() { name: "Rina" }).await?;
    let segar = create!(Supplier::factory() { name: "CV Segar" }).await?;
    let mangga = fruit("Mangga").await?;
    let parsel = create!(Product::factory().paket() { name: "Parsel" }).await?;

    app.travel_to(store_time(29, 8, 0));
    actions::stock::receive(&rina, mangga.id, 12_000, 180_000, 12_000, &segar, StockPayment::Lunas).await?;
    let first_entry = latest(MovementKind::Masuk).await?;
    app.travel_to(store_time(29, 8, 10));
    actions::stock::receive(&rina, mangga.id, 3_000, 45_000, 0, &segar, StockPayment::Lunas).await?;
    let second_entry = latest(MovementKind::Masuk).await?;
    app.travel_to(store_time(29, 8, 20));
    actions::stock::cancel_entry(&pemilik, &second_entry, "Salah berat").await?;
    app.travel_to(store_time(29, 8, 30));
    actions::stock::discard(&rina, mangga.id, 1_500, "Busuk").await?;
    let loss = latest(MovementKind::Terbuang).await?;
    app.travel_to(store_time(29, 8, 40));
    actions::stock::cancel_discard(&pemilik, &loss, "Masih bagus").await?;
    app.travel_to(store_time(29, 8, 50));
    let portion = FruitPortion {
        product_id: mangga.id,
        grams: 1_000,
    };
    actions::stock::pack(&pemilik, parsel.id, 2, &[portion]).await?;
    let packing = StockMovement::query()
        .filter(StockMovement::kind.eq(MovementKind::Packing))
        .filter(StockMovement::quantity.gt(0))
        .first_or_fail()
        .await?;
    app.travel_to(store_time(29, 9, 0));
    actions::stock::cancel_packing(&pemilik, &packing, "Salah isi").await?;
    app.travel_to(store_time(29, 9, 10));
    let supplier_return =
        actions::stock::return_to_supplier(&pemilik, &first_entry, 2_000, "Memar", Some(false)).await?;
    app.travel_to(store_time(29, 9, 20));
    actions::stock::cancel_supplier_return(&pemilik, &supplier_return, "Diganti").await?;
    app.travel_to(store_time(29, 9, 30));
    let recorded = Product::find_or_fail(mangga.id).await?.stock;
    let count = StockCount {
        product_id: mangga.id,
        recorded,
        counted: u32::try_from(recorded - 500).expect("the stock should be positive"),
    };
    actions::stock::count(&pemilik, &[count]).await?;
    let opname = latest(MovementKind::Opname).await?;

    let value_of = |movement: &StockMovement| Some(movement.cost.unsigned_abs());
    let first_entry_href = format!("/stock-entries/{}", first_entry.id);
    let second_entry_href = format!("/stock-entries/{}", second_entry.id);
    let loss_href = format!("/stock-losses/{}", loss.id);
    let packing_href = format!("/packings/{}", packing.id);
    assert_eq!(
        activities(&app, &pemilik, "?date=2026-12-29").await,
        [
            listed(
                "Stok opname · Mangga",
                &pemilik,
                &["Kurang 0,5 kg"],
                value_of(&opname),
                &format!("/products/{}/stock-movements", mangga.id)
            ),
            listed(
                "Batal retur pemasok · Mangga",
                &pemilik,
                &["Diganti"],
                Some(30_000),
                &first_entry_href
            ),
            listed(
                "Retur pemasok · Mangga",
                &pemilik,
                &["2 kg ke CV Segar", "Memar"],
                Some(30_000),
                &first_entry_href
            ),
            listed(
                "Batal packing · Parsel",
                &pemilik,
                &["Salah isi"],
                value_of(&packing),
                &packing_href
            ),
            listed(
                "Packing · Parsel",
                &pemilik,
                &["2 paket"],
                value_of(&packing),
                &packing_href
            ),
            listed(
                "Batal buah terbuang · Mangga",
                &pemilik,
                &["Masih bagus"],
                value_of(&loss),
                &loss_href
            ),
            listed(
                "Buah terbuang · Mangga",
                &rina,
                &["1,5 kg", "Busuk"],
                value_of(&loss),
                &loss_href
            ),
            listed(
                "Batal stok masuk · Mangga",
                &pemilik,
                &["Salah berat"],
                Some(45_000),
                &second_entry_href
            ),
            listed(
                "Stok masuk · Mangga",
                &rina,
                &["3 kg dari CV Segar"],
                Some(45_000),
                &second_entry_href
            ),
            listed(
                "Stok masuk · Mangga",
                &rina,
                &["12 kg dari CV Segar, ongkos Rp12.000"],
                Some(180_000),
                &first_entry_href
            ),
        ]
    );

    Ok(())
}

#[laravel::test]
async fn sales_undone_and_orders_are_listed_but_not_ordinary_sales(app: Application) -> laravel::Result<()> {
    let pemilik = create!(User::factory().pemilik() { name: "Iqbal" }).await?;
    let rina = create!(User::factory() { name: "Rina" }).await?;
    let mangga = fruit("Mangga").await?;
    // Taken yesterday with a transfer, so outside any drawer, and picked up today.
    app.travel_to(store_time(28, 18, 0));
    let mut delivered = order_of(&mangga, "Bu Ani", 50_000);
    delivered.delivery = Some(Delivery {
        address: "Jl. Melati 5".to_owned(),
        time: None,
        shipping_fee: 10_000,
    });
    let ani = actions::orders::record(&rina, None, &delivered).await?;
    app.travel_to(store_time(29, 7, 0));
    let shift = actions::shifts::open(&rina, ShiftKind::Shift2, 0).await?;
    let mistake = sell(&rina, &shift, &mangga, 1_000, PaymentMethod::Cash, None).await?;
    app.travel_to(store_time(29, 8, 0));
    actions::sales::void(&pemilik, &mistake, "Salah input").await?;
    app.travel_to(store_time(29, 9, 0));
    let returned = sell(&rina, &shift, &mangga, 2_000, PaymentMethod::Cash, None).await?;
    let line = ReturnedLine {
        sale_item_id: returned.items().await?[0].id,
        quantity: 500,
        discarded: false,
    };
    let sale_return = actions::sale_returns::record(&rina, &returned, &[line], "Busuk", Some(false)).await?;
    app.travel_to(store_time(29, 11, 0));
    let pickup = actions::orders::pick_up(
        &rina,
        Some(&shift),
        &ani,
        Some(PaymentMethod::Cash),
        Some(PLENTY_OF_CASH),
    )
    .await?;
    app.travel_to(store_time(29, 12, 0));
    let budi = actions::orders::record(&rina, Some(&shift), &order_of(&mangga, "Pak Budi", 0)).await?;
    app.travel_to(store_time(29, 13, 0));
    actions::orders::cancel(&pemilik, &budi, "Tidak jadi", None::<DepositOutcome>, None).await?;

    assert_eq!(
        activities(&app, &pemilik, "?date=2026-12-29").await,
        [
            listed(
                "Batal pesanan · Pak Budi",
                &pemilik,
                &["Tidak jadi"],
                Some(u64::from(budi.total)),
                &format!("/orders/{}", budi.id)
            ),
            listed(
                "Pesanan · Pak Budi",
                &rina,
                &[],
                Some(u64::from(budi.total)),
                &format!("/orders/{}", budi.id)
            ),
            listed(
                "Pesanan diantar · Bu Ani",
                &rina,
                &[],
                Some(u64::from(pickup.total)),
                &format!("/orders/{}", ani.id)
            ),
            listed(
                &format!("Retur · {}", returned.number),
                &rina,
                &["Busuk"],
                Some(u64::from(sale_return.refund)),
                &format!("/sale-returns/{}", sale_return.id)
            ),
            listed(
                &format!("Batal struk · {}", mistake.number),
                &pemilik,
                &["Salah input"],
                Some(u64::from(mistake.total)),
                &format!("/sales/{}", mistake.id)
            ),
            listed(
                "Buka shift · Shift 2",
                &rina,
                &[],
                Some(0),
                &format!("/shifts/{}", shift.id)
            ),
        ]
    );
    assert_eq!(
        activities(&app, &pemilik, "?date=2026-12-28").await,
        [listed(
            "Pesanan · Bu Ani",
            &rina,
            &["DP Rp50.000", "Diantar, ongkir Rp10.000"],
            Some(u64::from(ani.total)),
            &format!("/orders/{}", ani.id)
        )]
    );

    Ok(())
}

#[laravel::test]
async fn wages_note_who_paid_them(app: Application) -> laravel::Result<()> {
    let pemilik = create!(User::factory().pemilik() { name: "Iqbal" }).await?;
    let rina = create!(User::factory() { name: "Rina", shift_wage: 80_000_u32 }).await?;
    app.travel_to(store_time(29, 7, 0));
    let mut shift = actions::shifts::open(&rina, ShiftKind::Shift1, 0).await?;
    app.travel_to(store_time(29, 14, 0));
    actions::shifts::close(&mut shift, Some(0)).await?;
    app.travel_to(store_time(29, 15, 0));
    app.post(format!("/users/{}/payrolls", rina.id))
        .acting_as(&pemilik)
        .json(json!({ "last_day": "2026-12-29", "total": 80_000 }))
        .await
        .assert_redirect_to("/payrolls");
    let payroll = Payroll::query().first_or_fail().await?;
    assert_eq!(payroll.paid_by, Some(pemilik.id));
    app.travel_to(store_time(29, 16, 0));
    actions::payrolls::cancel(&pemilik, &payroll, "Salah hitung").await?;

    // Wages paid before the payer was noted list no one.
    let mut older = payroll.clone();
    update!(older { paid_by: None::<u64> }).await?;
    app.travel_to(store_time(29, 17, 0));

    let href = format!("/payrolls/{}", payroll.id);
    let listed_wages = activities(&app, &pemilik, "?date=2026-12-29").await;
    assert_eq!(
        listed_wages[..2],
        [
            listed(
                "Batal bayar gaji · Rina",
                &pemilik,
                &["Salah hitung"],
                Some(80_000),
                &href
            ),
            Listed {
                title: "Bayar gaji · Rina".to_owned(),
                user: None,
                details: Vec::new(),
                amount: Some(80_000),
                href: href.clone(),
            },
        ]
    );

    Ok(())
}

#[laravel::test]
async fn kasbon_note_who_gave_and_cancelled_it(app: Application) -> laravel::Result<()> {
    let pemilik = create!(User::factory().pemilik() { name: "Iqbal" }).await?;
    let rina = create!(User::factory() { name: "Rina" }).await?;
    app.travel_to(store_time(29, 9, 0));
    let advance = actions::advances::record(&pemilik, &rina, 50_000, Some("Beli obat"), false).await?;
    app.travel_to(store_time(29, 10, 0));
    actions::advances::cancel(&pemilik, &advance, "Salah orang").await?;
    app.travel_to(store_time(29, 11, 0));

    let href = format!("/users/{}/advances", rina.id);
    assert_eq!(
        activities(&app, &pemilik, "?date=2026-12-29").await,
        [
            listed("Batal kasbon · Rina", &pemilik, &["Salah orang"], Some(50_000), &href),
            listed("Kasbon · Rina", &pemilik, &["Beli obat"], Some(50_000), &href),
        ]
    );

    Ok(())
}

#[laravel::test]
async fn obral_notes_who_started_and_ended_it(app: Application) -> laravel::Result<()> {
    let pemilik = create!(User::factory().pemilik() { name: "Iqbal" }).await?;
    let mangga = fruit("Mangga").await?;
    app.travel_to(store_time(29, 9, 0));
    let markdown = actions::markdowns::start(&pemilik, &mangga, 16_000).await?;
    app.travel_to(store_time(29, 10, 0));
    actions::markdowns::end(&pemilik, &markdown).await?;
    app.travel_to(store_time(29, 11, 0));

    assert_eq!(
        activities(&app, &pemilik, "?date=2026-12-29").await,
        [
            listed("Obral selesai · Mangga", &pemilik, &[], None, "/prices/edit"),
            listed(
                "Obral · Mangga",
                &pemilik,
                &["Harga obral Rp16.000"],
                None,
                "/prices/edit"
            ),
        ]
    );

    Ok(())
}

#[laravel::test]
async fn payment_checks_note_who_ticked_and_took_them_back(app: Application) -> laravel::Result<()> {
    let pemilik = create!(User::factory().pemilik() { name: "Iqbal" }).await?;
    let rina = create!(User::factory() { name: "Rina" }).await?;
    let mangga = fruit("Mangga").await?;
    app.travel_to(store_time(28, 8, 0));
    let shift = actions::shifts::open(&rina, ShiftKind::Shift1, 0).await?;
    let sale = sell(&rina, &shift, &mangga, 1_000, PaymentMethod::Qris, None).await?;
    let order = actions::orders::record(&rina, Some(&shift), &order_of(&mangga, "Pak Darto", 10_000)).await?;
    // Ticked one day and taken back the next, so the next day lists only taking it back.
    app.travel_to(store_time(28, 20, 0));
    let mark = actions::payment_checks::check(&pemilik, PaymentKind::Sale, sale.id).await?;
    app.travel_to(store_time(29, 9, 30));
    actions::payment_checks::check(&pemilik, PaymentKind::Deposit, order.id).await?;
    app.travel_to(store_time(29, 10, 0));
    actions::payment_checks::uncheck(&pemilik, &mark).await?;
    // Voided later, but what pemilik did stays on record.
    app.travel_to(store_time(30, 8, 0));
    actions::sales::void(&rina, &sale, "Salah barang").await?;

    let receipt = format!("Struk {}", sale.number);
    let sale_href = format!("/sales/{}", sale.id);
    assert_eq!(
        activities(&app, &pemilik, "?date=2026-12-29").await,
        [
            listed(
                &format!("Batal cek uang masuk · {receipt}"),
                &pemilik,
                &[],
                Some(20_000),
                &sale_href
            ),
            listed(
                "Cek uang masuk · DP pesanan Pak Darto",
                &pemilik,
                &[],
                Some(10_000),
                &format!("/orders/{}", order.id)
            ),
        ]
    );

    Ok(())
}

#[laravel::test]
async fn changed_settings_are_listed_before_and_after(app: Application) -> laravel::Result<()> {
    app.travel_to(store_time(29, 9, 0));
    let pemilik = create!(User::factory().pemilik() { name: "Iqbal" }).await?;
    let mut settings = Settings::current().await?;
    update!(settings {
        business_name: "Buah Segar",
        address: None::<String>,
        phone: None::<String>,
        social_media: None::<String>,
        receipt_footer: None::<String>,
        receipt_paper_width: PaperWidth::Mm58,
        tax_percent: 10_u32,
        max_discount_percent: 10_u32,
        debt_reminder_days: Some(7_u32),
        stock_reminder_days: Some(3_u32),
    })
    .await?;
    let saved = json!({
        "business_name": "Buah Segar",
        "address": "",
        "receipt_paper_width": "58",
        "tax_percent": 10,
        "max_discount_percent": 10,
        "debt_reminder_days": 7,
        "stock_reminder_days": 3,
    });

    // Saving without a change notes nothing.
    save_settings(&app, &pemilik, saved.clone()).await;
    assert_eq!(ChangeLog::query().count().await?, 0);

    let mut changed = saved;
    changed["business_name"] = json!("Buah Bang Iqbal");
    changed["address"] = json!("Jl. Mawar 3");
    changed["phone"] = json!("0812-1111-2222");
    changed["social_media"] = json!("@buahbangiqbal");
    changed["receipt_footer"] = json!("Terima kasih");
    changed["receipt_paper_width"] = json!("80");
    changed["tax_percent"] = json!(11);
    changed["max_discount_percent"] = json!(15);
    changed["debt_reminder_days"] = json!(14);
    changed["stock_reminder_days"] = json!(null);
    save_settings(&app, &pemilik, changed).await;

    assert_eq!(
        activities(&app, &pemilik, "?date=2026-12-29").await,
        [listed(
            "Ubah pengaturan",
            &pemilik,
            &[
                "Nama usaha: Buah Segar → Buah Bang Iqbal",
                "Alamat: kosong → Jl. Mawar 3",
                "Telepon: kosong → 0812-1111-2222",
                "Media sosial: kosong → @buahbangiqbal",
                "Kalimat di bawah struk: kosong → Terima kasih",
                "Kertas struk: 58 mm → 80 mm",
                "Pajak: 10% → 11%",
                "Diskon karyawan paling banyak: 10% → 15%",
                "Ingatkan bon: 7 hari → 14 hari",
                "Ingatkan stok: 3 hari → kosong",
            ],
            None,
            "/settings/edit"
        )]
    );

    Ok(())
}

#[laravel::test]
async fn accounts_list_what_changed_without_passwords_or_pins(app: Application) -> laravel::Result<()> {
    app.travel_to(store_time(29, 9, 0));
    let pemilik = create!(User::factory().pemilik() { name: "Iqbal" }).await?;
    app.post("/users")
        .acting_as(&pemilik)
        .json(json!({
            "name": "Rina",
            "username": "rina",
            "password": "rahasia123",
            "pin": "482915",
            "shift_wage": 80_000,
        }))
        .await
        .assert_redirect_to("/users");
    let rina = User::query().filter(User::username.eq("rina")).first_or_fail().await?;
    let edit_rina = format!("/users/{}/edit", rina.id);

    app.travel_to(store_time(29, 10, 0));
    app.put(format!("/users/{}", rina.id))
        .acting_as(&pemilik)
        .json(json!({
            "name": "Rina Wati",
            "username": "rinawati",
            "password": "rahasia456",
            "pin": "582916",
            "shift_wage": 100_000,
            "overtime_wage": 10_000,
            "is_active": false,
        }))
        .await
        .assert_redirect_to("/users");

    // Pemilik's own new password is saved another way, and still noted.
    app.travel_to(store_time(29, 10, 30));
    app.put(format!("/users/{}", pemilik.id))
        .acting_as(&pemilik)
        .json(json!({
            "name": "Iqbal",
            "username": pemilik.username,
            "current_password": "password",
            "password": "rahasia789",
            "password_confirmation": "rahasia789",
            "is_active": true,
        }))
        .await
        .assert_redirect_to("/users");

    // Saving without a change notes nothing.
    app.travel_to(store_time(29, 11, 0));
    app.put(format!("/users/{}", rina.id))
        .acting_as(&pemilik)
        .json(json!({ "name": "Rina Wati", "username": "rinawati", "is_active": false }))
        .await
        .assert_redirect_to("/users");

    // Karyawan changing their own profile are noted too.
    let budi = create!(User::factory().on_shift() { name: "Budi" }).await?;
    app.travel_to(store_time(29, 12, 0));
    app.put("/profile")
        .acting_as(&budi)
        .json(json!({
            "name": "Budi Santoso",
            "current_password": "password",
            "password": "rahasia789",
            "password_confirmation": "rahasia789",
            "pin": "135790",
            "pin_confirmation": "135790",
        }))
        .await
        .assert_redirect_to("/profile/edit");
    let budi = User::find_or_fail(budi.id).await?;
    let budi_shift = Shift::query()
        .filter(Shift::user_id.eq(budi.id))
        .first_or_fail()
        .await?;

    assert_eq!(
        activities(&app, &pemilik, "?date=2026-12-29").await,
        [
            listed(
                "Ubah akun · Budi Santoso",
                &budi,
                &["Nama: Budi → Budi Santoso", "Password diganti", "PIN diganti"],
                None,
                &format!("/users/{}/edit", budi.id)
            ),
            listed(
                "Buka shift · Shift 2",
                &budi,
                &[],
                Some(0),
                &format!("/shifts/{}", budi_shift.id)
            ),
            listed(
                "Ubah akun · Iqbal",
                &pemilik,
                &["Password diganti"],
                None,
                &format!("/users/{}/edit", pemilik.id)
            ),
            listed(
                "Ubah akun · Rina Wati",
                &pemilik,
                &[
                    "Nama: Rina → Rina Wati",
                    "Username: rina → rinawati",
                    "Upah per shift: Rp80.000 → Rp100.000",
                    "Upah lembur per jam: Rp0 → Rp10.000",
                    "Akun aktif: ya → tidak",
                    "Password diganti",
                    "PIN diganti",
                ],
                None,
                &edit_rina
            ),
            listed("Akun baru · Rina", &pemilik, &[], None, &edit_rina),
        ]
    );
    let stored: Vec<String> = ChangeLog::query()
        .get()
        .await?
        .into_iter()
        .flat_map(|log| log.changes.0)
        .collect();
    assert!(
        stored
            .iter()
            .all(|line| !line.contains("rahasia") && !line.contains("582916"))
    );

    Ok(())
}

#[laravel::test]
async fn products_list_what_changed_and_new_prices(app: Application) -> laravel::Result<()> {
    app.travel_to(store_time(29, 9, 0));
    let pemilik = create!(User::factory().pemilik() { name: "Iqbal" }).await?;
    app.post("/products")
        .acting_as(&pemilik)
        .json(json!({ "name": "Mangga", "sell_by": "berat", "price": 25_000, "shelf_life_days": 5 }))
        .await
        .assert_redirect_to("/products");
    let mangga = Product::query()
        .filter(Product::name.eq("Mangga"))
        .first_or_fail()
        .await?;

    app.travel_to(store_time(29, 10, 0));
    app.put(format!("/products/{}", mangga.id))
        .acting_as(&pemilik)
        .json(json!({ "name": "Mangga Harum", "is_active": false, "code": 5 }))
        .await
        .assert_redirect_to("/products");

    app.travel_to(store_time(29, 11, 0));
    app.put("/prices")
        .acting_as(&pemilik)
        .json(json!({ "products": [
            { "id": mangga.id.to_string(), "price": "27000", "wholesale_price": "24000", "wholesale_min_gram": "5000" },
        ]}))
        .await
        .assert_redirect_to("/prices/edit");

    let edit_mangga = format!("/products/{}/edit", mangga.id);
    // The price a product was added with is no change of price.
    assert_eq!(
        activities(&app, &pemilik, "?date=2026-12-29").await,
        [
            listed(
                "Ubah harga · Mangga Harum",
                &pemilik,
                &[
                    "Harga eceran: Rp25.000 → Rp27.000",
                    "Harga grosir: kosong → Rp24.000",
                    "Grosir mulai: kosong → 5 kg",
                ],
                None,
                &format!("/products/{}/prices", mangga.id)
            ),
            listed(
                "Ubah produk · Mangga Harum",
                &pemilik,
                &[
                    "Nama: Mangga → Mangga Harum",
                    "Kode: kosong → 5",
                    "Tahan: 5 hari → kosong",
                    "Aktif dijual: ya → tidak"
                ],
                None,
                &edit_mangga
            ),
            listed("Produk baru · Mangga", &pemilik, &[], None, &edit_mangga),
        ]
    );

    Ok(())
}

#[laravel::test]
async fn pemilik_see_one_day_of_one_person_or_everyone(app: Application) -> laravel::Result<()> {
    app.travel_to(store_time(29, 9, 0));
    let pemilik = create!(User::factory().pemilik() { name: "Iqbal" }).await?;
    let rina = create!(User::factory() { name: "Rina" }).await?;
    let budi = create!(User::factory().inactive() { name: "Budi" }).await?;
    let shift = actions::shifts::open(&rina, ShiftKind::Shift2, 100_000).await?;
    app.travel_to(store_time(29, 10, 0));
    actions::cash_outs::record(&pemilik, &shift, CashOutKind::DiambilPemilik, 10_000, "Makan siang").await?;

    // Without a date, today.
    app.get("/activities")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .component("Activities/Index")
        .equals("date", "2026-12-29")
        .equals("user_id", None::<u64>)
        .equals(
            "people",
            json!([
                { "id": budi.id, "name": "Budi" },
                { "id": pemilik.id, "name": "Iqbal" },
                { "id": rina.id, "name": "Rina" },
            ]),
        )
        .has_count("activities", 2);
    app.get(format!("/activities?date=2026-12-29&user_id={}", rina.id))
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("user_id", rina.id)
        .has_count("activities", 1)
        .equals("activities.0.title", "Buka shift · Shift 2");
    app.get(format!("/activities?user_id={}", pemilik.id))
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .has_count("activities", 1)
        .equals("activities.0.title", "Kas keluar · Diambil pemilik");
    // The filter form sends an empty person for everyone.
    app.get("/activities?date=2026-12-29&user_id=")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .equals("user_id", None::<u64>)
        .has_count("activities", 2);
    app.get("/activities?date=2026-12-28")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .has_count("activities", 0);
    // A day yet to come shows today, even one with no day after it.
    for date in ["2026-12-30", "9999-12-31"] {
        app.get(format!("/activities?date={date}"))
            .acting_as(&pemilik)
            .await
            .assert_inertia()
            .equals("date", "2026-12-29")
            .has_count("activities", 2);
    }

    app.get("/activities").acting_as(&rina).await.assert_forbidden();

    Ok(())
}

/// Lists the activities pemilik see at `/activities` followed by `query`.
async fn activities(app: &Application, pemilik: &User, query: &str) -> Vec<Listed> {
    let mut activities = Vec::new();
    app.get(format!("/activities{query}"))
        .acting_as(pemilik)
        .await
        .assert_inertia()
        .component("Activities/Index")
        .satisfies("activities", |listed: Vec<Listed>| {
            activities = listed;
            true
        });

    activities
}

fn listed(title: &str, user: &User, details: &[&str], amount: Option<u64>, href: &str) -> Listed {
    Listed {
        title: title.to_owned(),
        user: Some(user.name.clone()),
        details: details.iter().map(|detail| (*detail).to_owned()).collect(),
        amount,
        href: href.to_owned(),
    }
}

async fn save_settings(app: &Application, pemilik: &User, settings: Value) {
    app.put("/settings")
        .acting_as(pemilik)
        .json(settings)
        .await
        .assert_redirect_to("/settings/edit");
}

async fn fruit(name: &str) -> laravel::Result<Product> {
    create!(Product::factory() {
        name,
        price: 20_000_u32,
        stock: 10_000,
        avg_cost: 15_000_u32,
    })
    .await
}

async fn sell(
    cashier: &User,
    shift: &Shift,
    product: &Product,
    quantity: u32,
    payment_method: PaymentMethod,
    customer: Option<&Customer>,
) -> laravel::Result<Sale> {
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

fn order_of(product: &Product, customer_name: &str, deposit: u32) -> NewOrder {
    NewOrder {
        customer_name: customer_name.to_owned(),
        phone: None,
        pickup_on: civil::date(2026, 12, 30),
        note: None,
        lines: vec![SaleLine {
            product_id: product.id,
            quantity: 3_000,
            discount: 0,
        }],
        deposit,
        deposit_method: (deposit > 0).then_some(PaymentMethod::Transfer),
        delivery: None,
    }
}

async fn latest(kind: MovementKind) -> laravel::Result<StockMovement> {
    StockMovement::query()
        .filter(StockMovement::kind.eq(kind))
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
