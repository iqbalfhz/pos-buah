use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;

use crate::models::{PaperWidth, Settings, SettingsPolicy, User};

#[laravel::input]
#[validate(authorize(SettingsPolicy::manage))]
pub struct NewSettings {
    #[validate(required, max_length(60))]
    business_name: String,
    #[validate(required)]
    receipt_paper_width: PaperWidth,
}

pub async fn edit(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(SettingsPolicy::manage, ()).await?;

    let settings = Settings::current().await?;

    Ok(inertia::render("Settings/Edit", props! { settings }))
}

pub async fn update(Valid(input): Valid<NewSettings>) -> laravel::Result<Redirect> {
    let mut settings = Settings::current().await?;

    update!(settings {
        business_name: input.business_name,
        receipt_paper_width: input.receipt_paper_width,
    })
    .await?;

    Ok(redirect!(edit).with("status", "Pengaturan disimpan."))
}
