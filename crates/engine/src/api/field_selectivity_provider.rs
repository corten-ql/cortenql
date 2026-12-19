//! Lets a deployment mark fields as selective when their resolvers do not say so themselves.
//!
//! A selective field gives a result that depends on what is selected below it. `runtime::mat` runs its
//! resolver again when more of its fields are needed.
use std::sync::Arc;

use crate::api::coordinate::Coordinate;

/// Tells which fields are selective when no resolver metadata does. Closures implement it.
pub trait FieldSelectivityProvider: Send + Sync {
    /// Whether the field at this coordinate is selective.
    fn is_selective(&self, coordinate: &Coordinate) -> bool;
}
impl<F: Fn(&Coordinate) -> bool + Send + Sync> FieldSelectivityProvider for F {
    fn is_selective(&self, coordinate: &Coordinate) -> bool {
        self(coordinate)
    }
}
impl dyn FieldSelectivityProvider {
    /// No field is selective.
    pub fn never() -> Arc<Self> {
        Arc::new(|_: &Coordinate| false)
    }
    /// Every field is selective.
    pub fn always() -> Arc<Self> {
        Arc::new(|_: &Coordinate| true)
    }
    /// A field is selective if either provider says so.
    pub fn or(self: Arc<Self>, other: Arc<Self>) -> Arc<Self> {
        Arc::new(move |coordinate: &Coordinate| self.is_selective(coordinate) || other.is_selective(coordinate))
    }
}
