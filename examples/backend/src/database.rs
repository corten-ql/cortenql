//! The connection to SQLite. The tenant modules have the SQL for their own tables.
use std::str::FromStr;
use std::sync::atomic::{AtomicUsize, Ordering};

use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use sqlx::{QueryBuilder, Sqlite, SqlitePool};

pub struct Database {
    pool: SqlitePool,
    statements: AtomicUsize,
}
impl Database {
    /// Connects, creates the file if there is none, and runs the migrations that it does not have yet.
    pub async fn open(url: &str) -> Result<Self, sqlx::Error> {
        let options = SqliteConnectOptions::from_str(url)?.create_if_missing(true);
        let mut pool = SqlitePoolOptions::new();
        if url.contains(":memory:") {
            // The data lives as long as its connection.
            pool = pool.max_connections(1).idle_timeout(None).max_lifetime(None);
        }
        let pool = pool.connect_with(options).await?;
        sqlx::migrate!().run(&pool).await?;
        Ok(Self { pool, statements: AtomicUsize::new(0) })
    }
    /// The pool, to run one statement. Every statement of the tenant modules goes through here and is counted.
    pub fn statement(&self) -> &SqlitePool {
        self.statements.fetch_add(1, Ordering::Relaxed);
        &self.pool
    }
    /// How many statements have run. The tests use it to show what batching does.
    #[cfg(test)]
    pub fn statements(&self) -> usize {
        self.statements.load(Ordering::Relaxed)
    }
    pub async fn close(&self) {
        self.pool.close().await;
    }
}

/// `sql` followed by a list of keys, for a statement with `IN`.
pub fn with_keys(sql: &str, keys: &[i64]) -> QueryBuilder<'static, Sqlite> {
    let mut query = QueryBuilder::new(sql);
    query.push(" (");
    let mut list = query.separated(", ");
    for key in keys {
        list.push_bind(*key);
    }
    query.push(")");
    query
}
