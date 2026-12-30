use std::io::{Cursor, Read};

use app::actions;
use app::actions::orders::{Delivery, NewOrder};
use app::actions::payrolls::Adjustment;
use app::actions::sale_returns::ReturnedLine;
use app::actions::sales::{Payment, SaleLine};
use app::models::{
    CashOutKind, Customer, PaymentMethod, Payroll, Product, STORE_TIMEZONE, Sale, Settings, Shift, ShiftKind,
    StockMovement, StockPayment, Supplier, User, store_now,
};
use laravel::model::{create, update};
use laravel::str;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::{ZonedDateTime, civil};
use zip::ZipArchive;

const BOM: &str = "\u{feff}";
const DAY_HEADER: &str = "Tanggal;Transaksi;Penjualan;Retur;Pajak;Modal;Terbuang;Selisih stok opname;Biaya toko;DP hangus;Ongkir;Laba;Gaji dibayar;Biaya di luar laci;Laba bersih";
const SALE_HEADER: &str =
    "Nomor struk;Waktu;Kasir;Cara bayar;Pelanggan;Barang;Diskon;Pajak;DP;Ongkir;Total;Retur;Status";

#[laravel::test]
async fn every_day_of_a_report_downloads_as_a_csv_row_for_excel(app: Application) -> laravel::Result<()> {
    app.travel_to(store_time(21, 8, 0));
    let pemilik = User::factory().pemilik().create().await?;
    let rina = create!(User::factory() { shift_wage: 80_000_u32 }).await?;
    let mut rina_shift = actions::shifts::open(&rina, ShiftKind::Shift1, 0).await?;
    let shift = actions::shifts::open(&pemilik, ShiftKind::Reguler, 0).await?;
    let jeruk = fruit("Jeruk Medan").await?;
    let sale = sell(&pemilik, &shift, PaymentMethod::Cash, &[(&jeruk, 2_000, 0)], None).await?;
    actions::cash_outs::record(&pemilik, &shift, CashOutKind::BiayaToko, 2_000, "Plastik").await?;
    app.travel_to(store_time(21, 14, 50));
    actions::shifts::close(&mut rina_shift, Some(0)).await?;
    // Cancelled wages and costs stay out. Kasbon that wages took back counts, since karyawan had it already.
    pay_wages(&pemilik, &rina, 21, 0, 80_000).await?;
    let mistake = Payroll::query().first_or_fail().await?;
    actions::payrolls::cancel(&pemilik, &mistake, "Salah orang").await?;
    actions::advances::record(&pemilik, &rina, 30_000, None, false).await?;
    pay_wages(&pemilik, &rina, 21, 30_000, 50_000).await?;

    // Half the fruit comes back the next day, when the electricity is paid too.
    app.travel_to(store_time(22, 10, 0));
    give_back(&pemilik, &sale, 1_000).await?;
    actions::expenses::record(&pemilik, civil::date(2026, 12, 22), 100_000, "Listrik").await?;
    let typo = actions::expenses::record(&pemilik, civil::date(2026, 12, 22), 10_000, "Listrik").await?;
    actions::expenses::cancel(&pemilik, &typo, "Salah ketik").await?;

    // 10% of Rp19.500 is Rp1.950, and Rp21.450 rounds to Rp21.500.
    app.travel_to(store_time(23, 9, 0));
    let mut settings = Settings::current().await?;
    update!(settings { tax_percent: 10_u32 }).await?;
    sell(&pemilik, &shift, PaymentMethod::Cash, &[(&jeruk, 1_000, 0)], None).await?;

    // A delivered order's ongkir is no fruit sold, but it is profit.
    app.travel_to(store_time(25, 9, 0));
    let parsel = create!(Product::factory().paket() {
        price: 50_000_u32,
        stock: 2,
        avg_cost: 30_000_u32,
    })
    .await?;
    pick_up_order(&pemilik, &shift, &parsel, "Bu Ani", 0, Some(delivery(5_000))).await?;

    let response = app
        .get("/report-days?period=minggu&date=2026-12-21")
        .acting_as(&pemilik)
        .await;

    response
        .assert_ok()
        .assert_download("laporan-per-hari-2026-12-21-2026-12-27.csv");
    let lines = csv_lines(&response);
    assert_eq!(lines[0], DAY_HEADER);
    // Like the profit's breakdown: the return comes off the sales, and its fruit off the cost.
    assert_eq!(
        lines[1],
        "2026-12-21;1;39000;0;0;30000;0;0;2000;0;0;7000;80000;0;-73000"
    );
    assert_eq!(
        lines[2],
        "2026-12-22;0;0;19500;0;-15000;0;0;0;0;0;-4500;0;100000;-104500"
    );
    assert_eq!(lines[3], "2026-12-23;1;21500;0;1950;15000;0;0;0;0;0;4550;0;0;4550");
    // Days without anything stay, so a missing day shows.
    assert_eq!(lines[4], "2026-12-24;0;0;0;0;0;0;0;0;0;0;0;0;0;0");
    // Rp50.000 and 10% tax less its Rp30.000 cost, and the Rp5.000 ongkir.
    assert_eq!(lines[5], "2026-12-25;1;55000;0;5000;30000;0;0;0;0;5000;25000;0;0;25000");
    assert_eq!(lines.len(), 1 + 7);

    let response = app
        .get("/report-days?period=hari&date=2026-12-22")
        .acting_as(&pemilik)
        .await;
    response.assert_download("laporan-per-hari-2026-12-22.csv");
    assert_eq!(csv_lines(&response).len(), 1 + 1);

    Ok(())
}

#[laravel::test]
async fn every_receipt_of_a_report_downloads_as_a_csv_row(app: Application) -> laravel::Result<()> {
    app.travel_to(store_time(21, 9, 0));
    let iqbal = create!(User::factory().pemilik() { name: "Iqbal" }).await?;
    let shift = actions::shifts::open(&iqbal, ShiftKind::Reguler, 0).await?;
    let jeruk = fruit("Jeruk Medan").await?;
    let parsel = create!(Product::factory().paket() {
        name: "Parsel Besar",
        price: 250_000_u32,
        stock: 5,
        avg_cost: 200_000_u32,
    })
    .await?;
    let siti = create!(Customer::factory() { name: "Bu Siti" }).await?;

    let cash = sell(
        &iqbal,
        &shift,
        PaymentMethod::Cash,
        &[(&jeruk, 1_200, 400), (&parsel, 1, 0)],
        None,
    )
    .await?;
    app.travel_to(store_time(21, 10, 30));
    let bon = sell(&iqbal, &shift, PaymentMethod::Bon, &[(&jeruk, 1_000, 0)], Some(&siti)).await?;
    app.travel_to(store_time(21, 10, 45));
    let split_line = SaleLine {
        product_id: jeruk.id,
        quantity: 1_000,
        discount: 0,
    };
    let split_payment = Payment {
        method: PaymentMethod::Transfer,
        paid_amount: None,
        cash_part: Some(5_000),
        customer_id: None,
    };
    // A Rp500 potongan counts in the discount column.
    let split = actions::sales::record(&iqbal, &shift, str::uuid(), &[split_line], 500, &split_payment).await?;
    app.travel_to(store_time(21, 11, 0));
    let voided = sell(&iqbal, &shift, PaymentMethod::Qris, &[(&jeruk, 1_050, 0)], None).await?;
    actions::sales::void(&iqbal, &voided, "Salah input").await?;
    app.travel_to(store_time(21, 12, 15));
    let returned = sell(&iqbal, &shift, PaymentMethod::Cash, &[(&jeruk, 2_000, 0)], None).await?;
    give_back(&iqbal, &returned, 1_000).await?;
    app.travel_to(store_time(21, 13, 0));
    let picked_up = pick_up_order(&iqbal, &shift, &parsel, "Pak Budi", 100_000, Some(delivery(10_000))).await?;
    // Sent later from a phone that was offline, it keeps the time it was sold.
    app.travel_to(store_time(21, 13, 30));
    let mut settings = Settings::current().await?;
    update!(settings { tax_percent: 10_u32 }).await?;
    let mut offline = sell(&iqbal, &shift, PaymentMethod::Cash, &[(&jeruk, 1_000, 0)], None).await?;
    update!(offline {
        created_at: store_time(21, 8, 30).timestamp()
    })
    .await?;
    // Another day's receipt stays out.
    app.travel_to(store_time(22, 9, 0));
    sell(&iqbal, &shift, PaymentMethod::Cash, &[(&jeruk, 1_000, 0)], None).await?;

    let response = app
        .get("/report-sales?period=hari&date=2026-12-21")
        .acting_as(&iqbal)
        .await;

    response
        .assert_ok()
        .assert_download("laporan-per-transaksi-2026-12-21.csv");
    let lines = csv_lines(&response);
    assert_eq!(lines[0], SALE_HEADER);
    assert_eq!(
        lines[1..],
        [
            format!(
                "{};2026-12-21 08:30;Iqbal;Tunai;;Jeruk Medan 1 kg;0;1950;0;0;21500;0;Sah",
                offline.number
            ),
            format!(
                "{};2026-12-21 09:00;Iqbal;Tunai;;\"Jeruk Medan 1,2 kg; Parsel Besar 1 paket\";400;0;0;0;273000;0;Sah",
                cash.number
            ),
            format!(
                "{};2026-12-21 10:30;Iqbal;Bon;Bu Siti;Jeruk Medan 1 kg;0;0;0;0;19500;0;Sah",
                bon.number
            ),
            format!(
                "{};2026-12-21 10:45;Iqbal;Tunai 5000 + Transfer 14000;;Jeruk Medan 1 kg;500;0;0;0;19000;0;Sah",
                split.number
            ),
            format!(
                "{};2026-12-21 11:00;Iqbal;QRIS;;Jeruk Medan 1,05 kg;0;0;0;0;20500;0;Dibatalkan",
                voided.number
            ),
            format!(
                "{};2026-12-21 12:15;Iqbal;Tunai;;Jeruk Medan 2 kg;0;0;0;0;39000;19500;Sah",
                returned.number
            ),
            format!(
                "{};2026-12-21 13:00;Iqbal;Tunai;Pak Budi;Parsel Besar 1 paket;0;0;100000;10000;260000;0;Sah",
                picked_up.number
            ),
        ]
    );

    Ok(())
}

#[laravel::test]
async fn text_that_excel_would_run_as_a_formula_stays_text(app: Application) -> laravel::Result<()> {
    app.travel_to(store_time(21, 9, 0));
    let pemilik = create!(User::factory().pemilik() { name: "-Rina" }).await?;
    let shift = actions::shifts::open(&pemilik, ShiftKind::Reguler, 0).await?;
    let link = fruit("=HYPERLINK(\"http://contoh.test\")").await?;
    let apel = fruit("\tApel").await?;
    let siti = create!(Customer::factory() { name: "@Bu \"Siti\"" }).await?;
    let phone = create!(Customer::factory() { name: "+62 812" }).await?;
    let first = sell(&pemilik, &shift, PaymentMethod::Bon, &[(&link, 1_000, 0)], Some(&siti)).await?;
    let second = sell(&pemilik, &shift, PaymentMethod::Bon, &[(&apel, 1_000, 0)], Some(&phone)).await?;

    let response = app
        .get("/report-sales?period=hari&date=2026-12-21")
        .acting_as(&pemilik)
        .await;

    let lines = csv_lines(&response);
    assert_eq!(
        lines[1],
        format!(
            "{};2026-12-21 09:00;'-Rina;Bon;\"'@Bu \"\"Siti\"\"\";\"'=HYPERLINK(\"\"http://contoh.test\"\") 1 kg\";0;0;0;0;19500;0;Sah",
            first.number
        )
    );
    assert_eq!(
        lines[2],
        format!(
            "{};2026-12-21 09:00;'-Rina;Bon;'+62 812;'\tApel 1 kg;0;0;0;0;19500;0;Sah",
            second.number
        )
    );

    Ok(())
}

#[laravel::test]
async fn a_report_downloads_as_an_excel_workbook(app: Application) -> laravel::Result<()> {
    app.travel_to(store_time(21, 9, 0));
    let pemilik = User::factory().pemilik().create().await?;
    let shift = actions::shifts::open(&pemilik, ShiftKind::Reguler, 0).await?;
    let sale = sell(
        &pemilik,
        &shift,
        PaymentMethod::Cash,
        &[(&fruit("Jeruk Medan").await?, 1_000, 0)],
        None,
    )
    .await?;
    let budi = create!(Supplier::factory() { name: "Pak Budi" }).await?;
    let jeruk_id = sale.items().await?[0].product_id;
    actions::stock::receive(&pemilik, jeruk_id, 10_000, 150_000, 0, &budi, StockPayment::Tempo).await?;
    let latest_entry = || {
        StockMovement::query()
            .order_by(StockMovement::id.desc())
            .first_or_fail()
    };
    actions::stock::return_to_supplier(&pemilik, &latest_entry().await?, 2_000, "Busuk", Some(false)).await?;
    actions::supplier_payments::record(&pemilik, None, &budi, 20_000).await?;
    actions::stock::receive(&pemilik, jeruk_id, 1_000, 15_000, 0, &budi, StockPayment::Lunas).await?;
    let mut nameless = latest_entry().await?;
    update!(nameless {
        supplier_id: None::<u64>,
        supplier_name: None::<String>,
    })
    .await?;

    let response = app
        .get("/report-workbook?period=bulan&date=2026-12-21")
        .acting_as(&pemilik)
        .await;

    response
        .assert_ok()
        .assert_download("laporan-2026-12-01-2026-12-31.xlsx")
        .assert_header_contains("content-type", "spreadsheetml");
    let workbook = response.bytes();
    let sheets = workbook_part(workbook, "xl/workbook.xml");
    assert!(sheets.contains(r#"<sheet name="Per hari" sheetId="1""#));
    assert!(sheets.contains(r#"<sheet name="Per transaksi" sheetId="2""#));
    assert!(sheets.contains(r#"<sheet name="Pemasok" sheetId="3""#));
    assert!(!sheets.contains("Per bulan"));
    let styles = workbook_part(workbook, "xl/styles.xml");
    assert!(styles.contains(r##"formatCode="#,##0""##));
    assert!(styles.contains(r#"<xf numFmtId="0" fontId="1""#));

    let days = workbook_part(workbook, "xl/worksheets/sheet1.xml");
    assert!(days.contains(r#"<pane ySplit="1" topLeftCell="A2" activePane="bottomLeft" state="frozen"/>"#));
    // Columns as wide as what they hold, and the header and the total in bold.
    assert!(days.contains(r#"bestFit="1""#));
    assert!(days.contains(r#"<c r="A1" s="1" t="s">"#));
    assert!(days.contains(r#"<c r="A33" s="1" t="s">"#));
    // December 21 is the 22nd row, under the header.
    assert!(days.contains(r#"<c r="C22" s="2"><v>19500</v></c>"#));
    // Under the 31 days, Excel adds up each column itself.
    assert!(days.contains(r#"<c r="C33" s="3"><f>SUM(C2:C32)</f><v>19500</v></c>"#));
    assert!(days.contains(r#"<c r="O33" s="3"><f>SUM(O2:O32)</f><v>4500</v></c>"#));

    let receipts = workbook_part(workbook, "xl/worksheets/sheet2.xml");
    assert!(receipts.contains(r#"<c r="K2" s="2"><v>19500</v></c>"#));
    assert!(!receipts.contains(r#"<row r="3""#));
    let texts = workbook_part(workbook, "xl/sharedStrings.xml");
    assert!(texts.contains(&format!("<t>{}</t>", sale.number)));
    assert!(texts.contains("<t>Jeruk Medan 1 kg</t>"));

    // What was bought from each supplier and what is still owed, entries without one last, with Excel's
    // total under them.
    let suppliers = workbook_part(workbook, "xl/worksheets/sheet3.xml");
    assert!(texts.contains("<t>Pak Budi</t>"));
    assert!(texts.contains("<t>Tanpa pemasok</t>"));
    assert!(texts.contains("<t>Belum lunas</t>"));
    assert!(suppliers.contains(r#"<c r="B2" s="2"><v>1</v></c>"#));
    assert!(suppliers.contains(r#"<c r="C2" s="2"><v>150000</v></c>"#));
    assert!(suppliers.contains(r#"<c r="D2" s="2"><v>30000</v></c>"#));
    assert!(suppliers.contains(r#"<c r="E2" s="2"><v>120000</v></c>"#));
    assert!(suppliers.contains(r#"<c r="F2" s="2"><v>100000</v></c>"#));
    assert!(suppliers.contains(r#"<c r="C3" s="2"><v>15000</v></c>"#));
    assert!(suppliers.contains(r#"<c r="F4" s="3"><f>SUM(F2:F3)</f><v>100000</v></c>"#));

    Ok(())
}

#[laravel::test]
async fn a_year_downloads_with_a_sheet_per_month(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    app.travel_to(civil::date(2026, 2, 10).at(9, 0, 0, 0).in_tz(STORE_TIMEZONE)?);
    actions::expenses::record(&pemilik, civil::date(2026, 2, 10), 100_000, "Sewa").await?;
    app.travel_to(store_time(21, 8, 0));
    let rina = create!(User::factory() { shift_wage: 80_000_u32 }).await?;
    let mut rina_shift = actions::shifts::open(&rina, ShiftKind::Shift1, 0).await?;
    app.travel_to(store_time(21, 9, 0));
    let shift = actions::shifts::open(&pemilik, ShiftKind::Reguler, 0).await?;
    sell(
        &pemilik,
        &shift,
        PaymentMethod::Cash,
        &[(&fruit("Jeruk Medan").await?, 1_000, 0)],
        None,
    )
    .await?;
    app.travel_to(store_time(21, 14, 50));
    actions::shifts::close(&mut rina_shift, Some(0)).await?;
    pay_wages(&pemilik, &rina, 21, 0, 80_000).await?;

    let response = app
        .get("/report-workbook?period=tahun&date=2026-12-21")
        .acting_as(&pemilik)
        .await;

    response
        .assert_ok()
        .assert_download("laporan-2026-01-01-2026-12-31.xlsx");
    let workbook = response.bytes();
    let sheets = workbook_part(workbook, "xl/workbook.xml");
    assert!(sheets.contains(r#"<sheet name="Per hari" sheetId="1""#));
    assert!(sheets.contains(r#"<sheet name="Per bulan" sheetId="2""#));
    assert!(sheets.contains(r#"<sheet name="Per transaksi" sheetId="3""#));
    assert!(sheets.contains(r#"<sheet name="Pemasok" sheetId="4""#));

    // Every day of the year, then their total.
    let days = workbook_part(workbook, "xl/worksheets/sheet1.xml");
    assert!(days.contains(r#"<c r="C367" s="3"><f>SUM(C2:C366)</f><v>19500</v></c>"#));
    // Every month, quiet ones too: February paid the rent, December sold and paid a wage.
    let months = workbook_part(workbook, "xl/worksheets/sheet2.xml");
    let texts = workbook_part(workbook, "xl/sharedStrings.xml");
    assert!(texts.contains("<t>Bulan</t>"));
    assert!(texts.contains("<t>2026-01</t>"));
    assert!(texts.contains("<t>2026-12</t>"));
    assert!(months.contains(r#"<c r="N3" s="2"><v>100000</v></c>"#));
    assert!(months.contains(r#"<c r="O3" s="2"><v>-100000</v></c>"#));
    assert!(months.contains(r#"<c r="C13" s="2"><v>19500</v></c>"#));
    assert!(months.contains(r#"<c r="M13" s="2"><v>80000</v></c>"#));
    assert!(months.contains(r#"<c r="C14" s="3"><f>SUM(C2:C13)</f><v>19500</v></c>"#));
    assert!(!months.contains(r#"<row r="15""#));
    // Nothing was bought, so the suppliers sheet holds only its header, without a total.
    let suppliers = workbook_part(workbook, "xl/worksheets/sheet4.xml");
    assert!(suppliers.contains(r#"<row r="1""#));
    assert!(!suppliers.contains(r#"<row r="2""#));

    Ok(())
}

#[laravel::test]
async fn only_pemilik_download_reports(app: Application) -> laravel::Result<()> {
    let kasir = User::factory().on_shift().create().await?;

    for url in [
        "/report-days?period=hari&date=2026-12-21",
        "/report-sales?period=hari&date=2026-12-21",
        "/report-workbook?period=hari&date=2026-12-21",
    ] {
        app.get(url).acting_as(&kasir).await.assert_forbidden();
    }

    Ok(())
}

/// The file's rows, after the mark that tells Excel it's UTF-8.
fn csv_lines(response: &TestResponse) -> Vec<String> {
    let body = String::from_utf8(response.bytes().to_vec()).expect("a CSV file is UTF-8");
    let rows = body.strip_prefix(BOM).expect("the file starts with a byte order mark");

    rows.strip_suffix("\r\n")
        .expect("the last row ends its line")
        .split("\r\n")
        .map(str::to_owned)
        .collect()
}

/// A file inside the xlsx zip, like a sheet's XML.
fn workbook_part(workbook: &[u8], name: &str) -> String {
    let mut archive = ZipArchive::new(Cursor::new(workbook)).expect("an xlsx file is a zip");
    let mut part = String::new();
    archive
        .by_name(name)
        .expect("the workbook holds the part")
        .read_to_string(&mut part)
        .expect("the part is UTF-8 XML");

    part
}

async fn fruit(name: &str) -> laravel::Result<Product> {
    create!(Product::factory() {
        name,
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
    items: &[(&Product, u32, u32)],
    customer: Option<&Customer>,
) -> laravel::Result<Sale> {
    const PLENTY_OF_CASH: u32 = 1_000_000;
    let lines: Vec<SaleLine> = items
        .iter()
        .map(|(product, quantity, discount)| SaleLine {
            product_id: product.id,
            quantity: *quantity,
            discount: *discount,
        })
        .collect();
    let paid_amount = (payment_method != PaymentMethod::Bon).then_some(PLENTY_OF_CASH);

    actions::sales::record(
        cashier,
        shift,
        str::uuid(),
        &lines,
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

/// Takes `quantity` of the sale's first line back into stock, with the money from outside the drawer.
async fn give_back(user: &User, sale: &Sale, quantity: u32) -> laravel::Result<()> {
    let item = &sale.items().await?[0];
    let line = ReturnedLine {
        sale_item_id: item.id,
        quantity,
        discarded: false,
    };
    actions::sale_returns::record(user, sale, &[line], "Busuk", Some(false)).await?;

    Ok(())
}

async fn pick_up_order(
    user: &User,
    shift: &Shift,
    product: &Product,
    customer_name: &str,
    deposit: u32,
    delivery: Option<Delivery>,
) -> laravel::Result<Sale> {
    const PLENTY_OF_CASH: u32 = 1_000_000;
    let new_order = NewOrder {
        customer_name: customer_name.to_owned(),
        phone: Some("0812-1111-2222".to_owned()),
        pickup_on: store_now()?.date(),
        note: Some("Pita merah".to_owned()),
        lines: vec![SaleLine {
            product_id: product.id,
            quantity: 1,
            discount: 0,
        }],
        deposit,
        deposit_method: Some(PaymentMethod::Transfer),
        delivery,
    };
    let order = actions::orders::record(user, Some(shift), &new_order).await?;

    actions::orders::pick_up(
        user,
        Some(shift),
        &order,
        Some(PaymentMethod::Cash),
        Some(PLENTY_OF_CASH),
    )
    .await
}

fn delivery(shipping_fee: u32) -> Delivery {
    Delivery {
        address: "Jl. Melati 5".to_owned(),
        time: None,
        shipping_fee,
    }
}

async fn pay_wages(
    pemilik: &User,
    karyawan: &User,
    last_day: i8,
    advance_deduction: u32,
    total: u32,
) -> laravel::Result<()> {
    let adjustment = Adjustment {
        bonus: 0,
        deduction: 0,
        advance_deduction,
        note: None,
    };
    actions::payrolls::pay(pemilik, karyawan, civil::date(2026, 12, last_day), adjustment, total).await?;

    Ok(())
}

fn store_time(day: i8, hour: i8, minute: i8) -> ZonedDateTime {
    civil::date(2026, 12, day)
        .at(hour, minute, 0, 0)
        .in_tz(STORE_TIMEZONE)
        .expect("the store's timezone should exist")
}
