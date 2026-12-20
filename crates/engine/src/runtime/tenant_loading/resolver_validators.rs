//! Validates the field resolvers.
//!
//! These rules look at one field resolver at a time. What a resolver requires is checked by
//! `required_selections_validators` and `variable_validators`.
use cortenql_errors::throwable::Throwable;

use super::executor_validator::FieldResolverExecutorValidationCtx;
use super::validator::Validator;
use super::{has_mutation_fields, message_exceptions, query_type_name};
use crate::api::engine_schema::EngineSchema;

message_exceptions! {
    BadResolverSelectionSetTypeException,
    SelectiveResolverOnMutationException,
}

/// Object selections must be on the type of the field, and query selections on the query type.
/// Resolvers of mutations have neither.
pub struct ResolverSelectionSetsAreProperlyTyped {
    schema: EngineSchema,
}
impl ResolverSelectionSetsAreProperlyTyped {
    /// Creates the validator for `schema`.
    pub fn new(schema: EngineSchema) -> Self {
        Self { schema }
    }
}
impl Validator<FieldResolverExecutorValidationCtx> for ResolverSelectionSetsAreProperlyTyped {
    fn validate(&self, context: &FieldResolverExecutorValidationCtx) -> Result<(), Throwable> {
        let FieldResolverExecutorValidationCtx { coordinate: (object, field), executor } = context;
        let on_object = executor.object_selection_set().map(|required| &required.selections().type_name);
        let on_query = executor.query_selection_set().map(|required| &required.selections().type_name);
        if (on_object.is_some() || on_query.is_some()) && has_mutation_fields(&self.schema, object) {
            return Err(BadResolverSelectionSetTypeException(format!(
                "Mutation resolver {object}.{field} must not declare object or query selections. \
                 Use ctx.query or ctx.mutation inside resolve instead."
            ))
            .into());
        }
        let query = query_type_name(&self.schema);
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
}

/// A selective resolver may run again when more fields are requested, which for a mutation would
/// repeat its side effects. Code generation rejects this too, but not every executor is generated.
pub struct SelectiveResolverNotAllowedOnMutations {
    schema: EngineSchema,
}
impl SelectiveResolverNotAllowedOnMutations {
    /// Creates the validator for `schema`.
    pub fn new(schema: EngineSchema) -> Self {
        Self { schema }
    }
}
impl Validator<FieldResolverExecutorValidationCtx> for SelectiveResolverNotAllowedOnMutations {
    fn validate(&self, context: &FieldResolverExecutorValidationCtx) -> Result<(), Throwable> {
        let (object, field) = &context.coordinate;
        if context.executor.is_selective() && has_mutation_fields(&self.schema, object) {
            let message = format!("@resolver(isSelective: true) is not supported on mutation field {object}.{field}");
            return Err(SelectiveResolverOnMutationException(message).into());
        }
        Ok(())
    }
}
