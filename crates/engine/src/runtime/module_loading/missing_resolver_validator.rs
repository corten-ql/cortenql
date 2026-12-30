//! Validates that nothing in the schema is left without a resolver.
//!
//! This check is optional, so that a service can start with a schema that is larger than its modules.
use std::fmt;

use apollo_compiler::ast::FieldDefinition;
use apollo_compiler::schema::ObjectType;
use apollo_compiler::{Name, Schema};
use cortenql_errors::error::Error;
use cortenql_graphql::default_schema_factory::DefaultDirective;
use cortenql_graphql::extensions::is_parent_field;

use crate::api::engine_schema::EngineSchema;
use crate::runtime::resolvers::dispatcher::DispatcherRegistry;

/// Validates that every field and object type with `@resolver` has a resolver, and that no field of a root type or a
/// `@namespaceType` needs one without it.
pub fn validate_no_missing_resolvers(schema: &EngineSchema, registry: &DispatcherRegistry) -> Result<(), Error> {
    let schema = schema.schema();
    let directive = DefaultDirective::Resolver.directive_name();
    let mut missing = MissingResolversError::default();
    let objects = schema.types.values().filter_map(|type_definition| type_definition.as_object());
    for object in objects.filter(|object| !object.name.starts_with("__")) {
        if object.directives.has(directive) && !registry.node_resolvers.contains_key(object.name.as_str()) {
            missing.nodes.push(object.name.to_string());
        }
        for (name, field) in object.fields.iter().filter(|(name, _)| !name.starts_with("__")) {
            if registry.field_resolvers.get(&object.name, name).is_some() {
                continue;
            }
            if field.directives.has(directive) {
                missing.fields.push(format!("{}.{name}", object.name));
            } else if is_always_null(schema, object, field) {
                missing.always_null.push(format!("{}.{name}", object.name));
            }
        }
    }
    if missing == MissingResolversError::default() {
        return Ok(());
    }
    missing.fields.sort();
    missing.always_null.sort();
    missing.nodes.sort();
    Err(missing.into())
}

/// Whether nothing can give a value to a field that has no resolver.
///
/// That is so for the fields of a root type or a namespace, because there is no value above them to read from.
fn is_always_null(schema: &Schema, object: &ObjectType, field: &FieldDefinition) -> bool {
    // It is only there so that a root type is not empty.
    if field.name == "_" {
        return false;
    }
    // It gets the object above.
    if is_parent_field(field) {
        return false;
    }
    // The engine makes the object of a namespace itself.
    if is_namespace(schema, field.ty.inner_named_type()) {
        return false;
    }
    is_query_or_mutation(schema, &object.name) || is_namespace(schema, &object.name)
}

/// Whether the type is the query or the mutation type of the schema.
fn is_query_or_mutation(schema: &Schema, type_name: &Name) -> bool {
    let definition = &schema.schema_definition;
    [&definition.query, &definition.mutation].into_iter().flatten().any(|root| root.name == *type_name)
}

/// Whether the type is an object with `@namespaceType`.
fn is_namespace(schema: &Schema, type_name: &Name) -> bool {
    let directive = DefaultDirective::NamespaceType.directive_name();
    schema.get_object(type_name).is_some_and(|object| object.directives.has(directive))
}

/// Some fields or node types with `@resolver` have no resolver. All of them are listed, sorted by name.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MissingResolversError {
    /// Like `Type.field`.
    pub fields: Vec<String>,
    /// Like `Type.field`: the fields that would always be null, because they have no `@resolver` either.
    pub always_null: Vec<String>,
    /// The names of the object types without a node resolver.
    pub nodes: Vec<String>,
}
impl fmt::Display for MissingResolversError {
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
impl std::error::Error for MissingResolversError {}
