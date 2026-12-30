use std::collections::HashMap;

use laravel::model::model;
use laravel::time::Timestamp;

use crate::models::{STORE_TIMEZONE, store_now};

/// A cheaper price pemilik set for one product (obral), like for fruit that won't last another day.
/// It runs until the store day it was set on ends, or until pemilik end it. The cashier sells at it
/// whenever it is cheaper than the usual price, grosir included.
#[model]
pub struct Markdown {
    pub id: u64,
    pub product_id: u64,
    /// Per kg or paket.
    pub price: u32,
    pub created_by: u64,
    pub ended_at: Option<Timestamp>,
    pub ended_by: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Markdown {
    /// Obral set today that nobody ended, the oldest first.
    pub async fn running() -> laravel::Result<Vec<Markdown>> {
        Markdown::query()
            .filter(Markdown::created_at.ge(today_start()?))
            .filter(Markdown::ended_at.is_null())
            .order_by(Markdown::id)
            .get()
            .await
    }

    /// The obral price of each product that has one running.
    pub async fn prices() -> laravel::Result<HashMap<u64, u32>> {
        let running = Markdown::running().await?;

        Ok(running
            .into_iter()
            .map(|markdown| (markdown.product_id, markdown.price))
            .collect())
    }

    pub fn is_running(&self) -> laravel::Result<bool> {
        Ok(self.ended_at.is_none() && self.created_at >= today_start()?)
    }
}

fn today_start() -> laravel::Result<Timestamp> {
    Ok(store_now()?.date().in_tz(STORE_TIMEZONE)?.timestamp())
}
