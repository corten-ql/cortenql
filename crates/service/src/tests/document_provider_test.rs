use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};

use cortenql_engine::api::graphql_error::GraphQLError;
use cortenql_engine::wiring::document_provider::{PreparsedDocument, PreparsedDocumentProvider};

use super::*;
use crate::document_provider::CachingPreparsedDocumentProvider;

#[test]
fn valid_documents_are_prepared_once_for_each_text() {
    let provider = CachingPreparsedDocumentProvider::new(100_000);
    let calls = AtomicUsize::new(0);
    let prepare = |input: &ExecutionInput| {
        calls.fetch_add(1, SeqCst);
        match input.operation_text() {
            "failing" => Err(failure("failed")),
            "invalid" => Ok(PreparsedDocument { document: None, errors: [GraphQLError::new("wrong")].into() }),
            _ => Ok(PreparsedDocument { document: None, errors: [].into() }),
        }
    };
    // How often the text is prepared for two requests.
    let prepared = |text: &str| {
        calls.store(0, SeqCst);
        let results = [(); 2].map(|()| provider.document(&ExecutionInput::new(text), &prepare));
        (calls.load(SeqCst), results.map(|result| result.map(|document| document.errors.len()).ok()))
    };
    assert_eq!((1, [Some(0); 2]), prepared("{ a }"));
    assert_eq!((1, [Some(0); 2]), prepared("{ b }"));
    assert_eq!((2, [Some(1); 2]), prepared("invalid"));
    assert_eq!((2, [None; 2]), prepared("failing"));
    // Too large to be kept.
    assert_eq!((2, [Some(0); 2]), prepared(&format!("{{ {} }}", "a ".repeat(1_000))));
}
