use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;

use crate::models::{ChangeLog, PaperWidth, Settings, SettingsPolicy, User};

#[laravel::input]
#[validate(authorize(SettingsPolicy::manage))]
pub struct NewSettings {
    #[validate(required, max_length(60))]
    business_name: String,
    #[validate(max_length(160))]
    address: Option<String>,
    #[validate(max_length(60))]
    phone: Option<String>,
    #[validate(max_length(100))]
    social_media: Option<String>,
    #[validate(max_length(255))]
    receipt_footer: Option<String>,
    #[validate(required)]
    receipt_paper_width: PaperWidth,
    #[validate(required, max_value(100))]
    tax_percent: u32,
    #[validate(required, max_value(100))]
    max_discount_percent: u32,
    #[validate(max_value(365))]
    debt_reminder_days: Option<u32>,
    #[validate(min_value(1), max_value(30))]
    stock_reminder_days: Option<u32>,
}

pub async fn edit(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(SettingsPolicy::manage, ()).await?;

    let settings = Settings::current().await?;

    Ok(inertia::render("Settings/Edit", props! { settings }))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewSettings>,
) -> laravel::Result<Redirect> {
    let mut settings = Settings::current().await?;
    let before = settings.clone();

    update!(settings {
        business_name: input.business_name,
        address: input.address,
        phone: input.phone,
        social_media: input.social_media,
        receipt_footer: input.receipt_footer,
        receipt_paper_width: input.receipt_paper_width,
        tax_percent: input.tax_percent,
        max_discount_percent: input.max_discount_percent,
        debt_reminder_days: input.debt_reminder_days,
        stock_reminder_days: input.stock_reminder_days,
    })
    .await?;
    ChangeLog::settings(&user, &before, &settings).await?;

    Ok(redirect!(edit).with("status", "Pengaturan disimpan."))
}
