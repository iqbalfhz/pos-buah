use app::models::{Role, Settings, User};
use laravel::model::{create, update};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

const LOGIN_ATTEMPTS_PER_MINUTE: usize = 5;
const WRONG_LOGIN: &str = "Username atau password salah.";

#[laravel::test]
async fn guests_see_where_the_store_is_on_the_login_page(app: Application) -> laravel::Result<()> {
    let mut settings = Settings::current().await?;
    update!(settings {
        address: "Jl. Pasar Minggu No. 8",
        phone: "0812-0000-0000",
        tax_percent: 11_u32,
    })
    .await?;

    app.get("/login")
        .await
        .assert_inertia()
        .component("auth/Login")
        .equals("store.address", "Jl. Pasar Minggu No. 8")
        .equals("store.phone", "0812-0000-0000")
        .missing("store.tax_percent");

    Ok(())
}

#[laravel::test]
async fn guests_are_sent_to_the_login_page(app: Application) {
    app.get("/").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn users_log_in_with_their_username(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() {
        username: "rina",
        password: "rahasia123",
    })
    .await?;

    app.post("/login")
        .form([("username", "Rina"), ("password", "rahasia123")])
        .await
        .assert_redirect_to("/")
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn a_wrong_password_is_rejected(app: Application) -> laravel::Result<()> {
    create!(User::factory() {
        username: "rina",
        password: "rahasia123",
    })
    .await?;

    app.post("/login")
        .from("/login")
        .form([("username", "rina"), ("password", "salah")])
        .await
        .assert_redirect_back_with_errors(&["username"])
        .assert_guest();
    log_in(&app, "salah")
        .await
        .assert_invalid_messages(&[("username", WRONG_LOGIN)]);

    Ok(())
}

#[laravel::test]
async fn guessing_a_password_is_limited(app: Application) -> laravel::Result<()> {
    create!(User::factory() {
        username: "rina",
        password: "rahasia123",
    })
    .await?;

    for _ in 0..LOGIN_ATTEMPTS_PER_MINUTE {
        log_in(&app, "salah")
            .await
            .assert_invalid_messages(&[("username", WRONG_LOGIN)]);
    }
    log_in(&app, "rahasia123")
        .await
        .assert_invalid_messages(&[("username", "Terlalu banyak percobaan. Coba lagi satu menit lagi.")])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn logging_in_forgets_the_wrong_guesses(app: Application) -> laravel::Result<()> {
    create!(User::factory() {
        username: "rina",
        password: "rahasia123",
    })
    .await?;

    for _ in 0..2 {
        for _ in 1..LOGIN_ATTEMPTS_PER_MINUTE {
            log_in(&app, "salah").await.assert_invalid(&["username"]);
        }
        log_in(&app, "rahasia123").await.assert_redirect_to("/");
    }

    Ok(())
}

#[laravel::test]
async fn logged_in_users_skip_the_login_page(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/login").acting_as(&user).await.assert_redirect_to("/");

    Ok(())
}

#[laravel::test]
async fn public_registration_is_closed(app: Application) {
    app.get("/register").await.assert_not_found();

    app.post("/register")
        .form([("name", "Tamu"), ("username", "tamu"), ("password", "rahasia123")])
        .await
        .assert_not_found();
}

#[laravel::test]
async fn users_can_log_out(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/logout")
        .acting_as(&user)
        .await
        .assert_redirect_to("/login")
        .assert_guest();

    Ok(())
}

async fn log_in(app: &Application, password: &str) -> TestResponse {
    app.post("/login")
        .json(json!({ "username": "rina", "password": password }))
        .await
}

#[laravel::test]
async fn the_dashboard_shows_the_users_role(app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let karyawan = User::factory().on_shift().create().await?;

    app.get("/")
        .acting_as(&pemilik)
        .await
        .assert_inertia()
        .component("Dashboard")
        .equals("user.role", Role::Pemilik)
        .missing("user.password");

    app.get("/")
        .acting_as(&karyawan)
        .await
        .assert_inertia()
        .equals("user.role", Role::Karyawan);

    Ok(())
}
