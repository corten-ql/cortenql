//! Validates the field resolvers.
//!
//! These rules look at one field resolver at a time. What a resolver requires is checked by
//! `required_selections_validators` and `variable_validators`.
use cortenql_errors::throwable::Throwable;

use super::{has_mutation_fields, message_exceptions, query_type_name};
use crate::api::coordinate::Coordinate;
use crate::api::engine_schema::EngineSchema;
use crate::api::field_resolver_executor::FieldResolverExecutor;

message_exceptions! {
    BadResolverSelectionSetTypeException,
    SelectiveResolverOnMutationException,
}

/// Object selections must be on the type of the field, and query selections on the query type.
/// Resolvers of mutations have neither.
pub fn validate_resolver_selection_types(
    schema: &EngineSchema,
    (object, field): &Coordinate,
    executor: &dyn FieldResolverExecutor,
) -> Result<(), Throwable> {
    let on_object = executor.object_selection_set().map(|required| &required.selections().type_name);
    let on_query = executor.query_selection_set().map(|required| &required.selections().type_name);
    if (on_object.is_some() || on_query.is_some()) && has_mutation_fields(schema, object) {
        return Err(BadResolverSelectionSetTypeException(format!(
            "Mutation resolver {object}.{field} must not declare object or query selections. \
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
    Err(BadResolverSelectionSetTypeException(mistakes.join(" and ")).into())
}

/// A mutation changes something, whatever is selected on its result. So its resolver should not depend on the
/// selections. Code generation rejects this too, but not every executor is generated.
pub fn validate_mutation_is_not_selective(
    schema: &EngineSchema,
    (object, field): &Coordinate,
    executor: &dyn FieldResolverExecutor,
) -> Result<(), Throwable> {
    if executor.is_selective() && has_mutation_fields(schema, object) {
        let message = format!("@resolver(isSelective: true) is not supported on mutation field {object}.{field}");
        return Err(SelectiveResolverOnMutationException(message).into());
    }
    Ok(())
}
