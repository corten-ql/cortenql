//! What both tenant modules use.
use std::collections::BTreeMap;
use std::fmt;
use std::time::SystemTime;

use viaduct::errors::throwable::{IllegalArgumentException, Throwable, ViaductException};
use viaduct::tenant_api::context::Context;
use viaduct::tenant_api::Result;

/// Another system. Each tenant module has its own implementation.
pub trait ExternalDataClient: Send + Sync {
    fn fetch_data(&self, key: &str) -> String;
}

/// Unchanging data by ID.
pub struct Catalog<T>(BTreeMap<&'static str, T>);
impl<T, const N: usize> From<[(&'static str, T); N]> for Catalog<T> {
    fn from(items: [(&'static str, T); N]) -> Self {
        Self(items.into())
    }
}
impl<T> Catalog<T> {
    pub fn get(&self, id: &str) -> Option<&T> {
        self.0.get(id)
    }
    pub fn all(&self) -> Vec<(&'static str, &T)> {
        self.0.iter().map(|(id, item)| (*id, item)).collect()
    }
}

/// How many items a list has at most.
pub fn page_size(limit: Option<i32>) -> Result<usize> {
    let limit = limit.unwrap_or(10);
    usize::try_from(limit).map_err(|_| invalid(format!("The limit must not be negative: {limit}")))
}

pub fn invalid(message: String) -> Throwable {
    IllegalArgumentException(message).into()
}

pub fn strings(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| value.to_string()).collect()
}

/// For the fields `created` and `edited`.
pub fn now() -> String {
    chrono::DateTime::<chrono::Utc>::from(SystemTime::now()).to_rfc3339()
}

/// The `security-access` header of a request. The server puts it in the request context.
pub struct SecurityAccess(pub Option<String>);

#[derive(Debug)]
struct SecurityException;
impl fmt::Display for SecurityException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Insufficient permissions!")
    }
}
impl std::error::Error for SecurityException {}
impl ViaductException for SecurityException {}

/// Fails if the client is not an admin.
pub fn require_admin(ctx: &Context) -> Result<()> {
    match ctx.request_context() {
        Some(SecurityAccess(Some(access))) if access == "admin" => Ok(()),
        _ => Err(Throwable::new(SecurityException)),
    }
}
