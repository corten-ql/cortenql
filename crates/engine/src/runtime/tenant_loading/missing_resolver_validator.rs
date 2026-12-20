//! Validates that nothing in the schema is left without a resolver.
//!
//! This check is optional: the default `DispatcherRegistryFactory` does not run it, so that a service can start
//! with a schema that is larger than its modules.
use std::fmt;
use std::sync::Arc;

use cortenql_errors::throwable::{CortenQLException, Throwable};
use cortenql_graphql::default_schema_factory::DefaultDirective;

use super::validator::Validator;
use crate::api::engine_schema::EngineSchema;
use crate::runtime::resolvers::dispatcher::DispatcherRegistry;

/// What the validator looks at.
pub struct MissingResolverValidationCtx {
    /// The registry with all resolvers that were loaded.
    pub dispatcher_registry: Arc<DispatcherRegistry>,
}

/// Validates that every field and object type with `@resolver` has a resolver.
pub struct MissingResolverValidator {
    schema: EngineSchema,
}
impl MissingResolverValidator {
    /// Creates the validator for `schema`.
    pub fn new(schema: EngineSchema) -> Self {
        Self { schema }
    }
}
impl Validator<MissingResolverValidationCtx> for MissingResolverValidator {
    fn validate(&self, context: &MissingResolverValidationCtx) -> Result<(), Throwable> {
        let registry = &context.dispatcher_registry;
        let directive = DefaultDirective::Resolver.directive_name();
        let mut missing = MissingResolversException { fields: Vec::new(), nodes: Vec::new() };
        let objects = self.schema.schema().types.values().filter_map(|ty| ty.as_object());
        for object in objects.filter(|object| !object.name.starts_with("__")) {
            if object.directives.has(directive) && registry.node_resolver(&object.name).is_none() {
                missing.nodes.push(object.name.to_string());
            }
            for (name, field) in object.fields.iter().filter(|(name, _)| !name.starts_with("__")) {
                if field.directives.has(directive) && registry.field_resolver(&object.name, name).is_none() {
                    missing.fields.push(format!("{}.{name}", object.name));
                }
            }
        }
        if missing.fields.is_empty() && missing.nodes.is_empty() {
            return Ok(());
        }
        missing.fields.sort();
        missing.nodes.sort();
        Err(missing.into())
    }
}

/// Some fields or node types with `@resolver` have no resolver. All of them are listed, sorted by name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MissingResolversException {
    /// Like `Type.field`.
    pub fields: Vec<String>,
    /// The names of the object types without a node resolver.
    pub nodes: Vec<String>,
}
impl fmt::Display for MissingResolversException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Missing resolver implementations for @resolver-annotated schema elements. ")?;
        if !self.fields.is_empty() {
            write!(f, "Fields without resolvers: {}. ", self.fields.join(", "))?;
        }
        if !self.nodes.is_empty() {
            write!(f, "Types without node resolvers: {}.", self.nodes.join(", "))?;
        }
        Ok(())
    }
}
impl std::error::Error for MissingResolversException {}
impl CortenQLException for MissingResolversException {}
