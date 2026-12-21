use laravel::console::{Choice, Console, command};

use crate::actions::backups;

/// Simpan salinan database yang dienkripsi, lalu hapus salinan yang lebih tua dari 30 hari.
#[command("backup:run")]
async fn run_backup(console: &mut Console) -> laravel::Result<()> {
    let path = backups::create().await?;
    backups::delete_old().await?;

    console.success(format!("Backup disimpan: {path}"));

    Ok(())
}

/// Ganti seluruh isi database dengan isi salah satu backup.
#[command("backup:restore")]
async fn restore_backup(console: &mut Console) -> laravel::Result<u8> {
    let paths = backups::all().await?;
    if paths.is_empty() {
        console.error("Belum ada backup.");

        return Ok(1);
    }

    let choices = paths.into_iter().map(|path| Choice::new(path.clone(), path));
    let path = console.choice("Backup mana yang dipulihkan?", choices).await?;
    let is_sure = console
        .confirm("Seluruh isi database sekarang diganti dengan backup ini. Lanjutkan?")
        .default(false)
        .await?;
    if !is_sure {
        console.info("Dibatalkan. Database tidak berubah.");

        return Ok(1);
    }

    let replaced = backups::restore(&path).await?;
    console.success(format!("Database dipulihkan dari {path}."));
    console.info(format!("Isi database sebelumnya disimpan di {replaced}."));

    Ok(0)
}
