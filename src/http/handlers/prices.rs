use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::{PriceChange, Product, ProductPolicy, SellBy, Settings, User, store_now};
use crate::reports::PricedProduct;

#[laravel::input]
#[validate(authorize(ProductPolicy::manage))]
pub struct NewPrices {
    #[validate(required)]
    products: Vec<NewPrice>,
}

#[laravel::input]
pub struct NewPrice {
    #[validate(required)]
    id: u64,
    #[validate(required, min_value(1))]
    price: u32,
    #[validate(
        required_with(wholesale_min_gram).message("Isi harga grosir, atau kosongkan berat minimal."),
        min_value(1),
        lt(price).message("Harga grosir harus lebih murah dari harga eceran.")
    )]
    wholesale_price: Option<u32>,
    #[validate(
        required_with(wholesale_price).message("Isi berat minimal, atau kosongkan harga grosir."),
        min_value(1)
    )]
    wholesale_min_gram: Option<u32>,
}

pub async fn edit(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(ProductPolicy::manage, ()).await?;

    let products = PricedProduct::of(Product::active().await?, store_now()?.date()).await?;

    Ok(inertia::render("Prices/Edit", props! { products }))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewPrices>,
) -> laravel::Result<Redirect> {
    db::transaction(async |_| {
        Settings::hold().await?;
        save(&user, &input.products).await
    })
    .await?;

    Ok(redirect!(edit).with("status", "Harga disimpan."))
}

async fn save(user: &User, prices: &[NewPrice]) -> laravel::Result<()> {
    for (index, new_price) in prices.iter().enumerate() {
        let mut product = Product::find_or_fail(new_price.id).await?;

        if product.sell_by == SellBy::Paket && new_price.wholesale_price.is_some() {
            invalid!(format!("products.{index}.wholesale_price") => "Paket tidak punya harga grosir.");
        }

        let previous = product.clone();
        update!(product {
            price: new_price.price,
            wholesale_price: new_price.wholesale_price,
            wholesale_min_gram: new_price.wholesale_min_gram,
        })
        .await?;
        PriceChange::record(user, &product, Some(&previous)).await?;
    }

    Ok(())
}
