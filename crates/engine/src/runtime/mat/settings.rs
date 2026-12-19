//! The settings that decide which fields are materialized.
use std::sync::Arc;

use crate::api::field_selectivity_provider::FieldSelectivityProvider;
use crate::api::materialized_field_value_reader::{DefaultMaterializedFieldValueReader, MaterializedFieldValueReader};
use crate::runtime::resolvers::dispatcher::DispatcherRegistry;

/// Which resolvers can be run again when more of their fields are needed. Upstream reads the first
/// two from a flag manager.
#[derive(Clone)]
pub struct MatSettings {
    /// Turns materialization on. Off by default, and then every resolver runs once, as if it were not selective.
    pub is_enabled: bool,
    /// Fields that are excluded, by object type and field name.
    pub is_field_disabled: Arc<dyn Fn(&str, &str) -> bool + Send + Sync>,
    /// Fields that are selective although their resolver does not say so.
    pub field_selectivity: Arc<dyn FieldSelectivityProvider>,
    /// Reads fields from the objects that resolvers return.
    pub field_value_reader: Arc<dyn MaterializedFieldValueReader>,
}
impl Default for MatSettings {
    fn default() -> Self {
        Self {
            is_enabled: false,
            is_field_disabled: Arc::new(|_, _| false),
            field_selectivity: <dyn FieldSelectivityProvider>::never(),
            field_value_reader: Arc::new(DefaultMaterializedFieldValueReader),
        }
    }
}
impl MatSettings {
    /// Whether the resolver of the field can be run again: the field is selective, by its resolver or by
    /// `field_selectivity`, and it is not disabled.
    pub(crate) fn is_field_eligible(&self, registry: &DispatcherRegistry, type_name: &str, field_name: &str) -> bool {
        let resolver = registry.field_resolver(type_name, field_name);
        let is_selective = resolver.is_some_and(|resolver| resolver.is_selective())
            || self.field_selectivity.is_selective(&(type_name.to_owned(), field_name.to_owned()));
        is_selective && !(self.is_field_disabled)(type_name, field_name)
    }
}
