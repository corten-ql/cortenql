//! Opens the database. What is in it belongs to the modules.
use std::str::FromStr;

use blog_contract::database::Database;
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};

/// Connects, creates the file if there is none, and runs the migrations that it does not have yet.
pub async fn open(url: &str) -> Result<Database, sqlx::Error> {
    let options = SqliteConnectOptions::from_str(url)?.create_if_missing(true);
    let mut pool = SqlitePoolOptions::new();
    if url.contains(":memory:") {
        // The data lives as long as its connection.
        pool = pool.max_connections(1).idle_timeout(None).max_lifetime(None);
    }
    let pool = pool.connect_with(options).await?;
    sqlx::migrate!().run(&pool).await?;
    Ok(Database::new(pool))
}
