use laravel::console::{Choice, Console, command};
use laravel::model::create;

use crate::models::{Role, User};

const MIN_PASSWORD_LENGTH: usize = 8;

/// Buat akun pemilik atau karyawan.
#[command("user:create")]
async fn create_user(console: &mut Console) -> laravel::Result<u8> {
    let name = console.ask("Nama lengkap").required(true).await?;
    let username = console
        .ask("Username")
        .required(true)
        .validate(|username: &String| {
            if username.contains(char::is_whitespace) {
                Err("Username tidak boleh berisi spasi.")
            } else {
                Ok(())
            }
        })
        .await?
        .to_lowercase();

    if User::query().filter(User::username.eq(&username)).exists().await? {
        console.error(format!("Username `{username}` sudah dipakai."));

        return Ok(1);
    }

    let role = console
        .choice(
            "Peran",
            [
                Choice::new(Role::Pemilik, "Pemilik"),
                Choice::new(Role::Karyawan, "Karyawan"),
            ],
        )
        .await?;
    let password = console
        .password("Password")
        .required(true)
        .validate(|password: &String| {
            if password.chars().count() >= MIN_PASSWORD_LENGTH {
                Ok(())
            } else {
                Err(format!("Password minimal {MIN_PASSWORD_LENGTH} karakter."))
            }
        })
        .await?;

    create!(User {
        name: &name,
        username: &username,
        role,
        password: &password,
    })
    .await?;

    console.success(format!("Akun `{username}` dibuat."));

    Ok(0)
}
