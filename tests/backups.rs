use std::ffi::OsStr;

use laravel::process::{self, Invocation};
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::{crypt, storage};

const DUMP: &str = "INSERT INTO `products` VALUES (1,'Jeruk');\n";
const TONIGHT: &str = "backups/2026-12-21-233000.sql.encrypted";
const QUESTION: &str = "Backup mana yang dipulihkan?";
const WARNING: &str = "Seluruh isi database sekarang diganti dengan backup ini. Lanjutkan?";

#[laravel::test]
async fn a_backup_holds_the_whole_database_encrypted(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let programs = process::fake().with("mysqldump *", DUMP);
    app.travel_to(half_past_eleven_at_night());

    app.command("backup:run").await.assert_successful();

    disk.assert_exists(TONIGHT).await;
    let saved = String::from_utf8(storage::get(TONIGHT).await?.to_vec())?;
    assert!(!saved.contains("Jeruk"));
    assert_eq!(crypt::decrypt_string(&saved)?, DUMP);
    // Anyone on the server can read a running program's arguments, so the password stays out of them...
    programs.assert_ran_where(hides_the_password);

    Ok(())
}

#[laravel::test]
async fn backups_are_kept_for_thirty_days(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let _programs = process::fake().with("mysqldump *", DUMP);
    app.travel_to(half_past_eleven_at_night());
    let last_day = "backups/2026-11-21-233000.sql.encrypted";
    let too_old = "backups/2026-11-20-233000.sql.encrypted";
    storage::put(last_day, "").await?;
    storage::put(too_old, "").await?;

    app.command("backup:run").await.assert_successful();

    disk.assert_exists(TONIGHT).await;
    disk.assert_exists(last_day).await;
    disk.assert_missing(too_old).await;

    Ok(())
}

#[laravel::test]
async fn a_failed_backup_is_reported_and_deletes_nothing(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let _programs = process::fake().with("mysqldump *", process::result().output(DUMP).exit_code(2));
    app.travel_to(half_past_eleven_at_night());
    let old = "backups/2026-01-01-233000.sql.encrypted";
    storage::put(old, "").await?;

    app.command("backup:run").await.assert_failed();

    disk.assert_exists(old).await;
    disk.assert_missing(TONIGHT).await;

    Ok(())
}

#[laravel::test]
async fn restoring_loads_the_chosen_backup(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let programs = process::fake().with("mysqldump *", "-- sebelum dipulihkan");
    app.travel_to(half_past_eleven_at_night());
    let yesterday = "backups/2026-12-20-233000.sql.encrypted";
    storage::put(yesterday, crypt::encrypt_string(DUMP)?).await?;

    app.command("backup:restore")
        .expects_choice(QUESTION, yesterday.to_owned())
        .expects_confirmation(WARNING, true)
        .await
        .assert_successful();

    programs.assert_ran_where(|program| loads(program, DUMP));
    // What it replaced can still be brought back...
    disk.assert_exists(TONIGHT).await;

    Ok(())
}

#[laravel::test]
async fn the_database_is_left_alone_without_a_yes_or_a_readable_backup(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let programs = process::fake();
    app.command("backup:restore").await.assert_failed();

    storage::put(TONIGHT, "bukan backup").await?;
    for is_sure in [false, true] {
        app.command("backup:restore")
            .expects_choice(QUESTION, TONIGHT.to_owned())
            .expects_confirmation(WARNING, is_sure)
            .await
            .assert_failed();
    }

    programs.assert_nothing_ran();

    Ok(())
}

fn hides_the_password(program: &Invocation) -> bool {
    let password = program.env("MYSQL_PWD").and_then(OsStr::to_str);

    password.is_some_and(|password| password.is_empty() || !program.command().contains(password))
}

fn loads(program: &Invocation, dump: &str) -> bool {
    program.program() == "mysql" && program.input() == Some(dump.as_bytes())
}

/// 23.30 WIB on 21 December 2026.
fn half_past_eleven_at_night() -> Timestamp {
    "2026-12-21T16:30:00Z".parse().expect("the time should be valid")
}
