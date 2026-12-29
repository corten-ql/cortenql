use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};

use crate::api::graphql_error::GraphQLError;
use crate::wiring::document_cache::DocumentCache;
use crate::wiring::document_provider::PreparsedDocument;

#[test]
fn valid_documents_are_prepared_once_for_each_text() {
    let documents = DocumentCache::new(100_000);
    let calls = AtomicUsize::new(0);
    let prepare = |text: &str| {
        calls.fetch_add(1, SeqCst);
        match text {
            "invalid" => PreparsedDocument { document: None, errors: [GraphQLError::new("wrong")].into() },
            _ => PreparsedDocument { document: None, errors: [].into() },
        }
    };
    // How often the text is prepared for two requests.
    let prepared = |text: &str| {
        calls.store(0, SeqCst);
        let results = [(); 2].map(|()| documents.get_or_prepare(text, || prepare(text)));
        (calls.load(SeqCst), results.map(|document| document.errors.len()))
    };
    assert_eq!((1, [0; 2]), prepared("{ a }"));
    assert_eq!((1, [0; 2]), prepared("{ b }"));
    assert_eq!((2, [1; 2]), prepared("invalid"));
    // Too large to be kept.
    assert_eq!((2, [0; 2]), prepared(&format!("{{ {} }}", "a ".repeat(1_000))));
}
