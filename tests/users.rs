use app::models::{Role, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_create_command_makes_an_account_that_can_log_in(app: Application) -> laravel::Result<()> {
    app.command("user:create")
        .expects_question("Nama lengkap", "Bang Iqbal")
        .expects_question("Username", "Iqbal")
        .expects_choice("Peran", Role::Pemilik)
        .expects_password("Password", "rahasia123")
        .await
        .assert_successful();

    let user = User::first_where(User::username.eq("iqbal"))
        .await?
        .expect("the command should create the account");

    assert_eq!(user.role, Role::Pemilik);

    app.post("/login")
        .form([("username", "iqbal"), ("password", "rahasia123")])
        .await
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn the_create_command_rejects_a_taken_username(app: Application) -> laravel::Result<()> {
    create!(User::factory() { username: "rina" }).await?;

    app.command("user:create")
        .expects_question("Nama lengkap", "Rina Lain")
        .expects_question("Username", "rina")
        .await
        .assert_failed()
        .assert_error_output_contains("sudah dipakai");

    Ok(())
}

#[laravel::test]
async fn only_pemilik_accounts_are_pemilik(_app: Application) -> laravel::Result<()> {
    let pemilik = User::factory().pemilik().create().await?;
    let karyawan = User::factory().create().await?;

    assert!(pemilik.is_pemilik());
    assert!(!karyawan.is_pemilik());

    Ok(())
}
