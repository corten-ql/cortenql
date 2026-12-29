use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};

use super::harness::schema;
use crate::api::engine_schema::EngineSchema;
use crate::api::graphql_error::GraphQLError;
use crate::wiring::document_cache::DocumentCache;
use crate::wiring::document_validation::CheckedDocument;

#[test]
fn valid_documents_are_prepared_once_for_each_schema_and_text() {
    let schemas = [(); 2].map(|()| schema("extend type Query { a: Int }"));
    let documents = DocumentCache::new(100_000);
    let calls = AtomicUsize::new(0);
    let prepare = |text: &str| {
        calls.fetch_add(1, SeqCst);
        match text {
            "invalid" => CheckedDocument { document: None, errors: [GraphQLError::new("wrong")].into() },
            _ => CheckedDocument { document: None, errors: [].into() },
        }
    };
    // How often the text is prepared for two requests.
    let prepared_for = |schema: &EngineSchema, text: &str| {
        calls.store(0, SeqCst);
        let results = [(); 2].map(|()| documents.get_or_prepare(schema, text, || prepare(text)));
        (calls.load(SeqCst), results.map(|document| document.errors.len()))
    };
    let prepared = |text: &str| prepared_for(&schemas[0], text);
    assert_eq!((1, [0; 2]), prepared("{ a }"));
    // The same text is another document for another schema.
    assert_eq!((1, [0; 2]), prepared_for(&schemas[1], "{ a }"));
    assert_eq!((1, [0; 2]), prepared("{ b }"));
    assert_eq!((2, [1; 2]), prepared("invalid"));
    // Too large to be kept.
    assert_eq!((2, [0; 2]), prepared(&format!("{{ {} }}", "a ".repeat(1_000))));
}
