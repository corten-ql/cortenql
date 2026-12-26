//! Parses the text of selections, such as the required selections of a resolver, into `ParsedSelections`.
use cortenql_errors::throwable::{IllegalArgumentException, Throwable};
use cortenql_graphql::parsed_selections::ParsedSelections;
use cortenql_graphql::selections_parser::{is_shorthand_form, wrap_shorthand_as_fragment};

use crate::api::document_parser::{parse_document, parse_document_cached};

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

/// Parses fields without braces that contain selections of a client. They are not kept in the cache, which only counts
/// its documents: clients could fill the memory with large ones that are all different.
pub fn parse_client_selections(type_name: &str, selections: &str) -> Result<ParsedSelections, Throwable> {
    ParsedSelections::from_document(type_name, &parse_document(&wrap_shorthand_as_fragment(selections, type_name))?)
}
