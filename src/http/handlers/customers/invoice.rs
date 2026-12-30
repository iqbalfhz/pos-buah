use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::{Customer, CustomerPolicy, Settings, User};

/// The customer's unpaid bon on A4, item by item, to hand over on paper or send as a PDF.
pub async fn show(user: Authenticated<User>, customer: Customer) -> laravel::Result<Page> {
    user.authorize(CustomerPolicy::manage, ()).await?;

    let bon = customer.invoice().await?;
    let debt = customer.debt().await?;

    Ok(inertia::render(
        "Customers/Invoice/Show",
        props! {
            customer,
            bon,
            debt,
            printed_at => laravel::now().timestamp(),
            settings => Settings::current().await?,
        },
    ))
}
