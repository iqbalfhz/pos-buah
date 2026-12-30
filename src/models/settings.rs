use laravel::Enum;
use laravel::auth::policy;
use laravel::model::model;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::User;

/// Receipt paper sizes in mm.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
pub enum PaperWidth {
    #[serde(rename = "58")]
    Mm58,
    #[serde(rename = "80")]
    Mm80,
}

/// The store's only row of settings, created by its migration.
#[model]
pub struct Settings {
    pub id: u64,
    pub business_name: String,
    pub address: Option<String>,
    pub phone: Option<String>,
    pub social_media: Option<String>,
    pub receipt_footer: Option<String>,
    pub receipt_paper_width: PaperWidth,
    /// Added on top of the prices. Zero while the store doesn't collect tax.
    pub tax_percent: u32,
    /// The most karyawan may take off a whole sale. Pemilik have no limit.
    pub max_discount_percent: u32,
    /// Bon unpaid for more days than this goes to Perlu dicek. `None` turns the reminder off.
    pub debt_reminder_days: Option<u32>,
    /// Stock that lasts fewer days than this goes to Perlu dicek. `None` turns the reminder off.
    pub stock_reminder_days: Option<u32>,
    /// QRIS and transfers taken before this were never ticked off. Empty when the store ticked them from the start.
    pub payment_checks_from: Option<Timestamp>,
    pub updated_at: Timestamp,
}

impl Settings {
    pub async fn current() -> laravel::Result<Settings> {
        Settings::query().first_or_fail().await
    }

    /// Holds the row until the transaction ends, so changes that take it run one at a time: no two sales
    /// get the same receipt number, and no two changes wait on each other's rows. Take it before any read,
    /// because MySQL keeps showing a transaction what its first read saw.
    pub async fn hold() -> laravel::Result<Settings> {
        Settings::query().lock_for_update().first_or_fail().await
    }
}

pub struct SettingsPolicy;

#[policy]
impl SettingsPolicy {
    pub fn manage(user: &User) -> bool {
        user.is_pemilik()
    }
}
