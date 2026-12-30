use laravel::Enum;
use laravel::db::Json;
use laravel::model::{create, model};
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{PaperWidth, Product, SellBy, Settings, User};

/// Written for an empty value, as the forms say a field may be left empty.
const EMPTY: &str = "kosong";

/// Rupiah are grouped by thousands, like "Rp80.000".
const DIGITS_PER_GROUP: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ChangeSubject {
    Pengaturan,
    Akun,
    Produk,
}

/// Who added or changed the store's settings, an account, or a product, and what they changed. A
/// password or PIN is noted only as changed, never its value.
#[model]
pub struct ChangeLog {
    pub id: u64,
    pub user_id: u64,
    pub subject: ChangeSubject,
    /// The settings, account, or product changed.
    pub subject_id: u64,
    /// Its name right after the change. The store's name for its settings.
    pub subject_name: String,
    /// Added rather than changed.
    pub is_new: bool,
    /// Like "Pajak: 10% → 11%". Empty for something added.
    pub changes: Json<Vec<String>>,
    pub created_at: Timestamp,
}

impl ChangeLog {
    /// Notes the account or product `user` just added.
    pub async fn added(user: &User, subject: ChangeSubject, id: u64, name: &str) -> laravel::Result<()> {
        create!(ChangeLog {
            user_id: user.id,
            subject,
            subject_id: id,
            subject_name: name,
            is_new: true,
            changes: Vec::<String>::new(),
        })
        .await?;

        Ok(())
    }

    pub async fn settings(user: &User, before: &Settings, after: &Settings) -> laravel::Result<()> {
        let mut changes = Changes::default();
        changes.field("Nama usaha", before.business_name.clone(), after.business_name.clone());
        changes.field("Alamat", text(&before.address), text(&after.address));
        changes.field("Telepon", text(&before.phone), text(&after.phone));
        changes.field("Media sosial", text(&before.social_media), text(&after.social_media));
        changes.field(
            "Kalimat di bawah struk",
            text(&before.receipt_footer),
            text(&after.receipt_footer),
        );
        changes.field(
            "Kertas struk",
            paper(before.receipt_paper_width),
            paper(after.receipt_paper_width),
        );
        changes.field("Pajak", percent(before.tax_percent), percent(after.tax_percent));
        changes.field(
            "Diskon karyawan paling banyak",
            percent(before.max_discount_percent),
            percent(after.max_discount_percent),
        );
        changes.field(
            "Ingatkan bon",
            or_empty(before.debt_reminder_days, days),
            or_empty(after.debt_reminder_days, days),
        );
        changes.field(
            "Ingatkan stok",
            or_empty(before.stock_reminder_days, days),
            or_empty(after.stock_reminder_days, days),
        );

        changes
            .save(user, ChangeSubject::Pengaturan, after.id, &after.business_name)
            .await
    }

    /// A new password or PIN always gets a new hash, so comparing them tells which were replaced.
    pub async fn account(user: &User, before: &User, after: &User) -> laravel::Result<()> {
        let mut changes = Changes::default();
        changes.field("Nama", before.name.clone(), after.name.clone());
        changes.field("Username", before.username.clone(), after.username.clone());
        changes.field("Upah per shift", rupiah(before.shift_wage), rupiah(after.shift_wage));
        changes.field(
            "Upah lembur per jam",
            rupiah(before.overtime_wage),
            rupiah(after.overtime_wage),
        );
        changes.field("Akun aktif", yes_or_no(before.is_active), yes_or_no(after.is_active));
        changes.replaced("Password", before.password != after.password);
        changes.replaced("PIN", before.pin_hash != after.pin_hash);

        changes.save(user, ChangeSubject::Akun, after.id, &after.name).await
    }

    /// Prices change on their own page, which notes them as price changes.
    pub async fn product(user: &User, before: &Product, after: &Product) -> laravel::Result<()> {
        let mut changes = Changes::default();
        changes.field("Nama", before.name.clone(), after.name.clone());
        changes.field(
            "Kode",
            or_empty(before.code, |code| code.to_string()),
            or_empty(after.code, |code| code.to_string()),
        );
        changes.field(
            "Tahan",
            or_empty(before.shelf_life_days, days),
            or_empty(after.shelf_life_days, days),
        );
        changes.field("Aktif dijual", yes_or_no(before.is_active), yes_or_no(after.is_active));

        changes.save(user, ChangeSubject::Produk, after.id, &after.name).await
    }
}

/// Lines like "Pajak: 10% → 11%", one for each field whose value changed.
#[derive(Default)]
pub struct Changes(Vec<String>);

impl Changes {
    pub fn field(&mut self, label: &str, before: String, after: String) {
        if before != after {
            self.0.push(format!("{label}: {before} → {after}"));
        }
    }

    /// For a secret, whose value is never written down.
    fn replaced(&mut self, label: &str, is_replaced: bool) {
        if is_replaced {
            self.0.push(format!("{label} diganti"));
        }
    }

    pub fn into_lines(self) -> Vec<String> {
        self.0
    }

    /// Saving a form without changing anything notes nothing.
    async fn save(self, user: &User, subject: ChangeSubject, id: u64, name: &str) -> laravel::Result<()> {
        if self.0.is_empty() {
            return Ok(());
        }

        create!(ChangeLog {
            user_id: user.id,
            subject,
            subject_id: id,
            subject_name: name,
            is_new: false,
            changes: self.0,
        })
        .await?;

        Ok(())
    }
}

/// Like "Rp80.000".
pub fn rupiah(amount: u32) -> String {
    let digits = amount.to_string();
    let mut grouped = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(DIGITS_PER_GROUP) {
            grouped.push('.');
        }
        grouped.push(digit);
    }

    format!("Rp{grouped}")
}

/// `format` of the value, or "kosong" without one.
pub fn or_empty<T>(value: Option<T>, format: impl Fn(T) -> String) -> String {
    value.map_or_else(|| EMPTY.to_owned(), format)
}

pub fn weight(grams: u32) -> String {
    SellBy::Berat.describe(i64::from(grams))
}

fn text(value: &Option<String>) -> String {
    or_empty(value.clone(), |text| text)
}

fn days(days: u32) -> String {
    format!("{days} hari")
}

fn percent(percent: u32) -> String {
    format!("{percent}%")
}

fn yes_or_no(value: bool) -> String {
    if value { "ya" } else { "tidak" }.to_owned()
}

fn paper(width: PaperWidth) -> String {
    match width {
        PaperWidth::Mm58 => "58 mm",
        PaperWidth::Mm80 => "80 mm",
    }
    .to_owned()
}
