//! Any text is refused, or it is a document that can be validated.
#![no_main]
use std::sync::LazyLock;

use libfuzzer_sys::fuzz_target;
use cortenql_engine::api::document_parser::parse_document;
use cortenql_graphql::graphql_schema::GraphQLSchema;
use cortenql_graphql::validation::validate_document;

static SCHEMA: LazyLock<GraphQLSchema> =
    LazyLock::new(|| GraphQLSchema::parse(include_str!("schema.graphqls"), "schema").expect("it is valid"));

fuzz_target!(|text: &str| {
    if let Ok(document) = parse_document(text) {
        validate_document(&SCHEMA, &document);
    }
});
