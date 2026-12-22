//! Opens the database. What is in it belongs to the modules.
use std::str::FromStr;

use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use sqlx::SqlitePool;

/// Connects, creates the file if there is none, and runs the migrations that it does not have yet. `pool` has the
/// settings for the connections.
pub async fn open(url: &str, mut pool: SqlitePoolOptions) -> Result<SqlitePool, sqlx::Error> {
    let options = SqliteConnectOptions::from_str(url)?.create_if_missing(true);
    if url.contains(":memory:") {
        // The data lives as long as its connection.
        pool = pool.max_connections(1).idle_timeout(None).max_lifetime(None);
    }
    let pool = pool.connect_with(options).await?;
    sqlx::migrate!().run(&pool).await?;
    Ok(pool)
}
