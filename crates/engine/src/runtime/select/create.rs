//! Makes selection sets, for the engine and for the operations that resolvers run.
use std::sync::Arc;

use cortenql_errors::throwable::Throwable;
use cortenql_graphql::parsed_selections::ParsedSelections;

use super::selection_set::EngineSelectionSetImpl;
use crate::api::engine_schema::EngineSchema;
use crate::api::engine_selection_set::EngineSelectionSet;
use crate::api::selections_parser::parse_selections;
use crate::api::JsonMap;

/// A selection set from selections that are already parsed. For those of a resolver, `schema` is the full schema,
/// whatever schema the client sees.
pub fn create_selections(
    schema: &EngineSchema,
    selections: ParsedSelections,
    variables: JsonMap,
) -> Result<Arc<dyn EngineSelectionSet>, Throwable> {
    Ok(Arc::new(EngineSelectionSetImpl::create(selections, variables, schema.clone())?))
}

/// Like [`create_selections`], from text. `selections` is either a list of fields or a document of fragments.
pub fn create_selections_from_text(
    schema: &EngineSchema,
    type_name: &str,
    selections: &str,
    variables: JsonMap,
) -> Result<Arc<dyn EngineSelectionSet>, Throwable> {
    create_selections(schema, parse_selections(type_name, selections)?, variables)
}
