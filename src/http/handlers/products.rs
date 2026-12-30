use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::models::{ChangeLog, ChangeSubject, PriceChange, Product, ProductPolicy, SellBy, User, store_now};
use crate::reports::ProductStock;

pub mod prices;
pub mod stock_movements;

#[laravel::query]
pub struct ProductFilters {
    #[default]
    search: String,
}

#[laravel::input(fills = Product)]
#[validate(authorize(ProductPolicy::manage))]
pub struct NewProduct {
    #[validate(
        required,
        max_length(255),
        unique(Product::name).message("Nama produk sudah dipakai.")
    )]
    name: String,
    #[validate(required)]
    sell_by: SellBy,
    #[validate(required, min_value(1))]
    price: u32,
    #[validate(
        min_value(1).message("Kode 1 sampai 9999."),
        max_value(9999).message("Kode 1 sampai 9999."),
        unique(Product::code).message("Kode sudah dipakai produk lain.")
    )]
    code: Option<u16>,
    #[validate(min_value(1), max_value(90))]
    shelf_life_days: Option<u32>,
}

#[laravel::input(fills = Product)]
#[validate(authorize(ProductPolicy::manage))]
pub struct EditProduct {
    #[validate(
        required,
        max_length(255),
        unique(Product::name, ignore = route).message("Nama produk sudah dipakai.")
    )]
    name: String,
    #[serde(default)]
    is_active: bool,
    #[validate(
        min_value(1).message("Kode 1 sampai 9999."),
        max_value(9999).message("Kode 1 sampai 9999."),
        unique(Product::code, ignore = route).message("Kode sudah dipakai produk lain.")
    )]
    code: Option<u16>,
    #[validate(min_value(1), max_value(90))]
    shelf_life_days: Option<u32>,
}

pub async fn index(user: Authenticated<User>, Query(filters): Query<ProductFilters>) -> laravel::Result<Page> {
    user.authorize(ProductPolicy::manage, ()).await?;

    let products = Product::query()
        .filter(Product::name.contains(&filters.search))
        .order_by(Product::is_active.desc())
        .order_by(Product::name)
        .get()
        .await?;

    Ok(inertia::render(
        "Products/Index",
        props! { products => ProductStock::of(products, store_now()?.date()).await?, search => filters.search },
    ))
}

pub async fn create(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(ProductPolicy::manage, ()).await?;

    Ok(inertia::render("Products/Create", props! {}))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewProduct>,
) -> laravel::Result<Redirect> {
    db::transaction(async |_| {
        let product = create!(Product { ..input }).await?;
        PriceChange::record(&user, &product, None).await?;
        ChangeLog::added(&user, ChangeSubject::Produk, product.id, &product.name).await
    })
    .await?;

    Ok(redirect!(index).with("status", "Produk ditambahkan."))
}

pub async fn edit(user: Authenticated<User>, product: Product) -> laravel::Result<Page> {
    user.authorize(ProductPolicy::manage, ()).await?;

    Ok(inertia::render("Products/Edit", props! { product }))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut product: Product,
    Valid(input): Valid<EditProduct>,
) -> laravel::Result<Redirect> {
    let before = product.clone();
    update!(product { ..input }).await?;
    ChangeLog::product(&user, &before, &product).await?;

    Ok(redirect!(index).with("status", "Produk disimpan."))
}
