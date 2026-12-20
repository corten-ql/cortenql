//! How the modules reach SQLite. Each has the SQL for its own tables.
use std::sync::atomic::{AtomicUsize, Ordering};

use sqlx::{QueryBuilder, Sqlite, SqlitePool};

/// The database of the service, which the host opens.
pub struct Database {
    pool: SqlitePool,
    statements: AtomicUsize,
}
impl Database {
    /// Uses the connections of this pool.
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool, statements: AtomicUsize::new(0) }
    }
    /// The pool, to run one statement. Every statement of the modules goes through here and is counted.
    pub fn statement(&self) -> &SqlitePool {
        self.statements.fetch_add(1, Ordering::Relaxed);
        &self.pool
    }
    /// How many statements have run. The tests use it to show what batching does.
    pub fn statements(&self) -> usize {
        self.statements.load(Ordering::Relaxed)
    }
    /// Waits for the running statements and closes the connections.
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
