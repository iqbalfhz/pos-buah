use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::civil::Date;
use serde::Serialize;

use crate::activities::{Activity, ActivityPolicy};
use crate::models::{User, store_now};

/// Without a date, the page shows today. Without a person, everyone. Nothing is done on a day yet to
/// come, so such a date also shows today.
#[laravel::query]
pub struct ActivityFilters {
    #[validate(today_or_before)]
    date: Option<Date>,
    user_id: Option<u64>,
}

/// Someone pemilik may pick to see only what they did.
#[derive(Serialize)]
struct Person {
    id: u64,
    name: String,
}

pub async fn index(user: Authenticated<User>, Query(filters): Query<ActivityFilters>) -> laravel::Result<Page> {
    user.authorize(ActivityPolicy::view_any, ()).await?;

    let date = filters.date.unwrap_or(store_now()?.date());
    let people: Vec<Person> = User::query()
        .order_by(User::name)
        .get()
        .await?
        .into_iter()
        .map(|person| Person {
            id: person.id,
            name: person.name,
        })
        .collect();

    Ok(inertia::render(
        "Activities/Index",
        props! {
            date,
            user_id => filters.user_id,
            people,
            activities => Activity::on(date, filters.user_id).await?,
        },
    ))
}
