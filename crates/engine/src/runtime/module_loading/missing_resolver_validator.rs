//! Validates that nothing in the schema is left without a resolver.
//!
//! This check is optional: the default `DispatcherRegistryFactory` does not run it, so that a service can start
//! with a schema that is larger than its modules.
use std::fmt;
use std::sync::Arc;

use cortenql_errors::throwable::{CortenQLException, Throwable};
use cortenql_graphql::default_schema_factory::DefaultDirective;
use cortenql_graphql::extensions::is_parent_field;

use super::validator::Validator;
use crate::api::engine_schema::EngineSchema;
use crate::runtime::resolvers::dispatcher::DispatcherRegistry;

/// What the validator looks at.
pub struct MissingResolverValidationCtx {
    /// The registry with all resolvers that were loaded.
    pub dispatcher_registry: Arc<DispatcherRegistry>,
}

/// Validates that every field and object type with `@resolver` has a resolver, and that no field of a root type or a
/// `@namespaceType` needs one without it.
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
        let mut missing = MissingResolversException::default();
        let schema = self.schema.schema();
        let is_namespace = |name: &str| {
            let directive = DefaultDirective::NamespaceType.directive_name();
            schema.get_object(name).is_some_and(|object| object.directives.has(directive))
        };
        let roots = [&schema.schema_definition.query, &schema.schema_definition.mutation];
        let is_root = |name: &str| roots.into_iter().flatten().any(|root| root.name == name);
        let objects = schema.types.values().filter_map(|ty| ty.as_object());
        for object in objects.filter(|object| !object.name.starts_with("__")) {
            if object.directives.has(directive) && registry.node_resolver(&object.name).is_none() {
                missing.nodes.push(object.name.to_string());
            }
            for (name, field) in object.fields.iter().filter(|(name, _)| !name.starts_with("__")) {
                if registry.field_resolver(&object.name, name).is_some() {
                    continue;
                }
                // Nothing above these objects could give the field a value. `_` is only there so that a root type is not
                // empty. A `@parent` field gets the object above.
                let has_no_source = name != "_"
                    && !is_parent_field(field)
                    && (is_root(&object.name) || is_namespace(&object.name))
                    && !is_namespace(field.ty.inner_named_type());
                if field.directives.has(directive) {
                    missing.fields.push(format!("{}.{name}", object.name));
                } else if has_no_source {
                    missing.always_null.push(format!("{}.{name}", object.name));
                }
            }
        }
        if missing == MissingResolversException::default() {
            return Ok(());
        }
        missing.fields.sort();
        missing.always_null.sort();
        missing.nodes.sort();
        Err(missing.into())
    }
}

/// Some fields or node types with `@resolver` have no resolver. All of them are listed, sorted by name.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MissingResolversException {
    /// Like `Type.field`.
    pub fields: Vec<String>,
    /// Like `Type.field`: the fields that would always be null, because they have no `@resolver` either.
    pub always_null: Vec<String>,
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
            write!(f, "Types without node resolvers: {}. ", self.nodes.join(", "))?;
        }
        if !self.always_null.is_empty() {
            let fields = self.always_null.join(", ");
            write!(
                f,
                "Fields that would always be null, because nothing gives them a value: {fields}. Add @resolver."
            )?;
        }
        Ok(())
    }
}
impl std::error::Error for MissingResolversException {}
impl CortenQLException for MissingResolversException {}
