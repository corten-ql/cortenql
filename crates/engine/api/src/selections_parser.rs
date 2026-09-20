use vd_shared_errors::throwable::{IllegalArgumentException, Throwable};
use vd_shared_graphql::parsed_selections::{FragmentDefinitions, ParsedSelections};
use vd_shared_graphql::selections_parser_utils::{is_shorthand_form, wrap_shorthand_as_fragment};

use crate::document_parser::parse_document_cached;
use crate::fragment::Fragment;
use crate::viaduct_data_fetching_environment::ViaductDataFetchingEnvironment;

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

/// The selections of a fragment, with `__typename` added.
pub fn parse_fragment(fragment: &Fragment) -> Result<ParsedSelections, Throwable> {
    let definition = fragment.definition()?;
    Ok(ParsedSelections {
        type_name: definition.type_condition.to_string(),
        selections: definition.selection_set.clone(),
        fragments: FragmentDefinitions::of_document(&*fragment.parsed_document()?),
    })
}

/// The selections below the field that is being fetched, where `type_name` is the type of its value.
pub fn from_data_fetching_environment(
    type_name: &str,
    environment: &dyn ViaductDataFetchingEnvironment,
) -> ParsedSelections {
    ParsedSelections {
        type_name: type_name.to_owned(),
        selections: environment.merged_field().iter().flat_map(|field| field.selection_set.clone()).collect(),
        fragments: (*environment.engine_execution_context().field_scope().fragments).clone(),
    }
}
