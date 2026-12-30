use laravel::prelude::*;

use crate::actions;
use crate::http::handlers::prices;
use crate::models::{Markdown, Product, ProductPolicy, User};

#[laravel::input]
#[validate(authorize(ProductPolicy::manage))]
pub struct NewMarkdown {
    #[validate(required.message("Pilih produknya."), exists(Product::id))]
    product_id: u64,
    #[validate(required.message("Isi harga obral."), min_value(1).message("Isi harga obral."))]
    price: u32,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewMarkdown>,
) -> laravel::Result<Redirect> {
    let product = Product::find_or_fail(input.product_id).await?;
    actions::markdowns::start(&user, &product, input.price).await?;

    Ok(redirect!(prices::edit).with("status", format!("Obral {} dimulai.", product.name)))
}

/// Ends the obral early. It stays on record, for Aktivitas.
pub async fn destroy(Authenticated(user): Authenticated<User>, markdown: Markdown) -> laravel::Result<Redirect> {
    user.authorize(ProductPolicy::manage, ()).await?;
    actions::markdowns::end(&user, &markdown).await?;

    Ok(redirect!(prices::edit).with("status", "Obral diakhiri."))
}
