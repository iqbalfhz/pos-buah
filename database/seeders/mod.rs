use laravel::db::seeder;

use crate::models::User;

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    User::factory()
        .pemilik()
        .create()
        .name("Pemilik Contoh")
        .username("pemilik")
        .await?;

    User::factory()
        .create()
        .name("Karyawan Contoh")
        .username("karyawan")
        .await?;

    Ok(())
}
