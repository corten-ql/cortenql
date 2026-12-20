//! Parses the text of selections, such as the required selections of a resolver, into `ParsedSelections`.
use cortenql_errors::throwable::{IllegalArgumentException, Throwable};
use cortenql_graphql::parsed_selections::ParsedSelections;
use cortenql_graphql::selections_parser::{is_shorthand_form, wrap_shorthand_as_fragment};

use crate::api::data_fetching_environment::CortenQLDataFetchingEnvironment;
use crate::api::document_parser::parse_document_cached;

/// Parses selections on a type. They have one of two forms:
///
/// - Fields without braces, such as `id foo { id }`. They can use inline fragments.
/// - A document of fragments, which can spread each other. If more than one is on the type, the
///   one to use must be named `Main`.
pub fn parse_selections(type_name: &str, selections: &str) -> Result<ParsedSelections, Throwable> {
    let document = if is_shorthand_form(selections) {
        parse_document_cached(&wrap_shorthand_as_fragment(selections, type_name))
    } else {
        parse_document_cached(selections)
    };
    let document = document
        .map_err(|error| IllegalArgumentException(format!("Could not parse selections {selections}: {}", &*error)))?;
    ParsedSelections::from_document(type_name, &document)
}

/// The selections below the field that is being fetched, where `type_name` is the type of its value.
pub fn from_data_fetching_environment(
    type_name: &str,
    environment: &dyn CortenQLDataFetchingEnvironment,
) -> ParsedSelections {
    ParsedSelections {
        type_name: type_name.to_owned(),
        selections: environment.merged_field().iter().flat_map(|field| field.selection_set.clone()).collect(),
        fragments: (*environment.engine_execution_context().field_scope().fragments).clone(),
    }
}
