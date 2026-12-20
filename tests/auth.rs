use app::models::{Role, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_see_the_login_page(app: Application) {
    app.get("/login").await.assert_inertia().component("auth/Login");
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
