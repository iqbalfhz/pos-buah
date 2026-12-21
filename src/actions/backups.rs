use laravel::config::database::Source;
use laravel::prelude::*;
use laravel::process::Process;
use laravel::stream::TryStreamExt;
use laravel::time::ZonedDateTime;
use laravel::{crypt, db, storage};
use percent_encoding::percent_decode_str;
use url::Url;

use crate::models::store_now;

const FOLDER: &str = "backups";
const DAYS_KEPT: i64 = 30;
/// Sorts by time, so the names alone tell which backup is older.
const NAME_FORMAT: &str = "%Y-%m-%d-%H%M%S";
const MAX_BYTES: u64 = 1024 * 1024 * 1024;
const DEFAULT_MYSQL_PORT: u16 = 3306;

/// Saves an encrypted copy of the whole database on the default disk, and returns its path.
pub async fn create() -> laravel::Result<String> {
    let dump = mysql_program(
        "mysqldump",
        &[
            "--single-transaction",
            "--no-tablespaces",
            "--set-gtid-purged=OFF",
            "--hex-blob",
        ],
    )
    .await?
    .run()
    .await?
    .ensure_successful()?;
    let encrypted = crypt::encrypt_string(std::str::from_utf8(dump.output_bytes())?)?;

    let path = path_at(&store_now()?);
    storage::put(&path, encrypted).await?;

    Ok(path)
}

/// Every backup's path, newest first.
pub async fn all() -> laravel::Result<Vec<String>> {
    let mut paths: Vec<String> = storage::files(FOLDER)?.try_collect().await?;
    paths.sort_unstable_by(|left, right| right.cmp(left));

    Ok(paths)
}

pub async fn delete_old() -> laravel::Result<()> {
    let oldest_kept = path_at(&store_now()?.checked_sub(DAYS_KEPT.days())?);

    for path in all().await? {
        if path < oldest_kept {
            storage::delete(&path).await?;
        }
    }

    Ok(())
}

/// Replaces every table with the backup's. Returns the path of a last copy of what it replaced.
pub async fn restore(path: &str) -> laravel::Result<String> {
    // Read first, so a backup that can't be opened leaves the database alone.
    let encrypted = storage::get_with_limit(path, MAX_BYTES).await?;
    let Ok(dump) = crypt::decrypt_string(std::str::from_utf8(&encrypted)?) else {
        return Err(laravel::Error::msg(
            "Backup ini tidak bisa dibuka. APP_KEY harus sama dengan saat backup dibuat.",
        ));
    };
    let replaced = create().await?;

    // Binary mode keeps the program from running commands of its own that a dump might hold.
    mysql_program("mysql", &["--binary-mode"])
        .await?
        .input(dump)
        .run()
        .await?
        .ensure_successful()?;

    Ok(replaced)
}

/// One of MySQL's own programs, logged in to the database this app is using.
async fn mysql_program(program: &str, options: &[&str]) -> laravel::Result<Process> {
    let connection = db::default_connection()?;
    let Source::Url(url) = &connection.configuration().source else {
        return Err(laravel::Error::msg("Backup butuh alamat database di DATABASE_URL."));
    };
    let url = Url::parse(url)?;
    let decode = |part: &str| percent_decode_str(part).decode_utf8_lossy().into_owned();
    // Tests run on a copy of the database that the URL names, so ask the connection.
    let database: Option<String> = db::query!("select database()").scalar().await?;

    let login = [
        format!("--host={}", url.host_str().unwrap_or("localhost")),
        format!("--port={}", url.port().unwrap_or(DEFAULT_MYSQL_PORT)),
        format!("--user={}", decode(url.username())),
        "--default-character-set=utf8mb4".to_owned(),
        database.unwrap_or_default(),
    ];
    let command = [program]
        .into_iter()
        .chain(login.iter().map(String::as_str))
        .chain(options.iter().copied());

    Ok(Process::new(command).env("MYSQL_PWD", decode(url.password().unwrap_or_default())))
}

fn path_at(time: &ZonedDateTime) -> String {
    format!("{FOLDER}/{}.sql.encrypted", time.format(NAME_FORMAT))
}
