use laravel::inertia::{self, Page, props};

use crate::models::Settings;

/// A second window turned to the customer, showing what they buy. The cashier screen sends it the cart
/// inside the browser, so the page holds only what receipts print anyway.
pub async fn show() -> laravel::Result<Page> {
    Ok(inertia::render(
        "CustomerDisplay/Show",
        props! { footer => Settings::current().await?.receipt_footer },
    ))
}
