use app::models::User;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

const PIN: &str = "482915";

#[laravel::test]
async fn only_the_right_pin_unlocks_offline_login(app: Application) -> laravel::Result<()> {
    let kasir = User::factory().on_shift().with_pin(PIN).create().await?;
    let without_pin = User::factory().on_shift().create().await?;

    check_pin(&app, &kasir, "111111").await.assert_invalid(&["pin"]);
    check_pin(&app, &without_pin, PIN).await.assert_invalid(&["pin"]);
    check_pin(&app, &kasir, PIN).await.assert_redirect_to("/sales/create");

    Ok(())
}

#[laravel::test]
async fn guessing_the_pin_is_limited(app: Application) -> laravel::Result<()> {
    let kasir = User::factory().on_shift().with_pin(PIN).create().await?;

    for _ in 0..5 {
        check_pin(&app, &kasir, "111111").await.assert_invalid(&["pin"]);
    }

    check_pin(&app, &kasir, PIN).await.assert_invalid(&["pin"]);

    Ok(())
}

#[laravel::test]
async fn the_cashier_pc_learns_which_logins_still_count(app: Application) -> laravel::Result<()> {
    app.travel_to("2026-12-21T03:00:00Z".parse::<Timestamp>()?);
    let pemilik = User::factory().pemilik().create().await?;
    let kasir = User::factory().on_shift().with_pin(PIN).create().await?;
    User::factory().with_pin(PIN).inactive().create().await?;

    app.get("/sales/create")
        .acting_as(&kasir)
        .await
        .assert_inertia()
        .has_count("offline_accounts", 1)
        .equals("offline_accounts.0.id", kasir.id)
        .equals("offline_accounts.0.pin_set_at", "2026-12-21T03:00:00Z")
        .equals("user.pin_set_at", "2026-12-21T03:00:00Z")
        .missing("user.pin_hash");

    app.travel_to("2026-12-21T04:00:00Z".parse::<Timestamp>()?);
    app.put(format!("/users/{}", kasir.id))
        .acting_as(&pemilik)
        .json(json!({
            "name": kasir.name,
            "username": kasir.username,
            "pin": "730164",
            "is_active": true,
        }))
        .await
        .assert_redirect_to("/users");

    app.get("/sales/create")
        .acting_as(&kasir)
        .await
        .assert_inertia()
        .equals("offline_accounts.0.pin_set_at", "2026-12-21T04:00:00Z");

    Ok(())
}

async fn check_pin(app: &Application, user: &User, pin: &str) -> TestResponse {
    app.post("/offline-logins")
        .acting_as(user)
        .json(json!({ "pin": pin }))
        .await
}
