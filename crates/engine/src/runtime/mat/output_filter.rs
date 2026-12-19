//! Filters that keep the fields that a resolver is responsible for.
//!
//! A ledger only covers what the value of its resolver contains. Fields with their own resolver below that value
//! are resolved in the normal way, so these filters take them out of key trees.
use std::sync::Arc;

use apollo_compiler::Name;

use super::{FilterResult, KeyTreeFilter};
use crate::api::resolution_policy::ResolutionPolicy;
use crate::runtime::execution::object_engine_result::Key;
use crate::runtime::resolvers::dispatcher::DispatcherRegistry;

/// Whether a field has its own resolver, by its object type and name.
pub type HasResolver = Arc<dyn Fn(&str, &str) -> bool + Send + Sync>;

/// A `HasResolver` that asks the registry for a field resolver.
pub fn has_resolver(registry: &Arc<DispatcherRegistry>) -> HasResolver {
    let registry = registry.clone();
    Arc::new(move |object_type, field_name| registry.field_resolver(object_type, field_name).is_some())
}

/// Keeps what is found below the value of a resolver: no introspection fields, and no fields with
/// their own resolver.
#[derive(Clone)]
pub struct OutputFilter {
    /// `None` keeps the fields with a resolver too.
    has_resolver: Option<HasResolver>,
    /// Drops `id` at the top level.
    is_for_node: bool,
}
impl OutputFilter {
    /// For the value of a field resolver.
    pub fn for_field(has_resolver: HasResolver) -> Self {
        Self { has_resolver: Some(has_resolver), is_for_node: false }
    }
    /// For the value of a node resolver. The ID of the node itself is already known, so it is dropped.
    pub fn for_node(has_resolver: HasResolver) -> Self {
        Self { has_resolver: Some(has_resolver), is_for_node: true }
    }
    /// For a value that is responsible for everything below it.
    pub fn unbounded() -> Self {
        Self { has_resolver: None, is_for_node: false }
    }

    /// The filter below a value with this policy: this one for `Standard`, `unbounded` for `ParentManaged`.
    pub(super) fn with_policy(&self, policy: ResolutionPolicy) -> Self {
        match policy {
            ResolutionPolicy::Standard => self.clone(),
            ResolutionPolicy::ParentManaged => Self::unbounded(),
        }
    }
}
impl KeyTreeFilter for OutputFilter {
    fn apply(&self, object_type: &Name, key: &Key, top_level: bool) -> FilterResult {
        let name = key.name();
        let is_dropped = name.starts_with("__")
            || top_level && self.is_for_node && name == "id"
            || self.has_resolver.as_ref().is_some_and(|has_resolver| has_resolver(object_type, name));
        if is_dropped {
            FilterResult::Drop
        } else {
            FilterResult::KeepAndRecurse
        }
    }
}

/// Keeps the fields that make it necessary to resolve a node. A field with its own resolver does,
/// because the node might not exist. Introspection fields and the top-level `id` do not.
pub fn node_initial_resolution_filter(_: &Name, key: &Key, top_level: bool) -> FilterResult {
    if key.name().starts_with("__") || top_level && key.name() == "id" {
        FilterResult::Drop
    } else {
        FilterResult::KeepAndRecurse
    }
}
