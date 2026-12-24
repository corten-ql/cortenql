//! The settings of materialization.
use std::sync::Arc;

use crate::api::materialized_field_value_reader::{DefaultMaterializedFieldValueReader, MaterializedFieldValueReader};

/// Whether selective resolvers can be run again when more of their fields are needed.
#[derive(Clone)]
pub struct MatSettings {
    /// Turns materialization on. Off by default, and then every resolver runs once, as if it were not selective.
    pub is_enabled: bool,
    /// Reads fields from the objects that resolvers return.
    pub field_value_reader: Arc<dyn MaterializedFieldValueReader>,
}
impl Default for MatSettings {
    fn default() -> Self {
        Self { is_enabled: false, field_value_reader: Arc::new(DefaultMaterializedFieldValueReader) }
    }
}
