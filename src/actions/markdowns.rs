use laravel::db;
use laravel::model::{create, update};
use laravel::validation::invalid;

use crate::models::{Markdown, Product, Settings, User};

/// Sells `product` at `price` for the rest of the store day, in place of the obral it may have
/// already. Sales wait for it, so none is priced halfway.
pub async fn start(user: &User, product: &Product, price: u32) -> laravel::Result<Markdown> {
    db::transaction(async |_| {
        Settings::hold().await?;
        let product = Product::query().lock_for_update().find_or_fail(product.id).await?;
        if !product.is_active {
            invalid!(product_id => "Produk ini sudah nonaktif.");
        }
        if price >= product.price {
            invalid!(price => "Harga obral harus lebih murah dari harga eceran.");
        }

        let replaced = Markdown::running().await?;
        for markdown in replaced
            .into_iter()
            .filter(|markdown| markdown.product_id == product.id)
        {
            stop(user, markdown).await?;
        }

        create!(Markdown {
            product_id: product.id,
            price,
            created_by: user.id,
        })
        .await
    })
    .await
}

/// Goes back to the usual price before the store day ends.
pub async fn end(user: &User, markdown: &Markdown) -> laravel::Result<()> {
    db::transaction(async |_| {
        Settings::hold().await?;
        let markdown = Markdown::query().lock_for_update().find_or_fail(markdown.id).await?;
        if !markdown.is_running()? {
            invalid!(markdown => "Obral ini sudah selesai.");
        }

        stop(user, markdown).await
    })
    .await
}

async fn stop(user: &User, mut markdown: Markdown) -> laravel::Result<()> {
    update!(markdown {
        ended_at: laravel::now(),
        ended_by: user.id,
    })
    .await?;

    Ok(())
}
