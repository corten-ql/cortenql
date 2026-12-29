//! Validates the field resolvers.
//!
//! These rules look at one field resolver at a time. What a resolver requires is checked by
//! `required_selections_validators` and `variable_validators`.
use cortenql_errors::error::Error;

use super::{has_mutation_fields, query_type_name};
use crate::api::coordinate::Coordinate;
use crate::api::engine_schema::EngineSchema;
use crate::api::exceptions::GraphQLBuildError;
use crate::api::field_resolver_executor::FieldResolverExecutor;

/// Object selections must be on the type of the field, and query selections on the query type.
/// Resolvers of mutations have neither.
pub fn validate_resolver_selection_types(
    schema: &EngineSchema,
    coordinate: &Coordinate,
    executor: &dyn FieldResolverExecutor,
) -> Result<(), Error> {
    let object = &coordinate.type_name;
    let on_object = executor.object_selection_set().map(|required| &required.selections().type_name);
    let on_query = executor.query_selection_set().map(|required| &required.selections().type_name);
    if (on_object.is_some() || on_query.is_some()) && has_mutation_fields(schema, object) {
        return Err(GraphQLBuildError::because(format!(
            "Mutation resolver {coordinate} must not declare object or query selections. \
             Use ctx.query or ctx.mutation inside resolve instead."
        ))
        .into());
    }
    let query = query_type_name(schema);
    let mut mistakes = Vec::new();
    if let Some(actual) = on_object.filter(|actual| *actual != object) {
        mistakes.push(format!("Object selection type ({actual}) does not match coordinate type ({object})"));
    }
    if let Some(actual) = on_query.filter(|actual| *actual != query) {
        mistakes.push(format!("Query selection type ({actual}) does not match query type ({query})"));
    }
    if mistakes.is_empty() {
        return Ok(());
    }
    Err(GraphQLBuildError::because(mistakes.join(" and ")).into())
}

/// A mutation changes something, whatever is selected on its result. So its resolver should not depend on the
/// selections. Code generation rejects this too, but not every executor is generated.
pub fn validate_mutation_is_not_selective(
    schema: &EngineSchema,
    coordinate: &Coordinate,
    executor: &dyn FieldResolverExecutor,
) -> Result<(), Error> {
    if executor.is_selective() && has_mutation_fields(schema, &coordinate.type_name) {
        let message = format!("@resolver(isSelective: true) is not supported on mutation field {coordinate}");
        return Err(GraphQLBuildError::because(message).into());
    }
    Ok(())
}
