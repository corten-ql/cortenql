use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};

use cortenql_engine::wiring::document_provider::{PreparsedDocument, PreparsedDocumentProvider};

use super::*;
use crate::document_provider::CachingPreparsedDocumentProvider;

#[test]
fn documents_are_prepared_once_for_each_text() {
    let provider = CachingPreparsedDocumentProvider::default();
    let calls = AtomicUsize::new(0);
    let prepare = |input: &ExecutionInput| {
        if calls.fetch_add(1, SeqCst) == 0 {
            return Err(failure("failed"));
        }
        let error = cortenql_engine::api::graphql_error::GraphQLError::new(input.operation_text());
        Ok(PreparsedDocument { document: None, errors: [error].into() })
    };
    let get = |text: &str| {
        let document = provider.document(&ExecutionInput::new(text), &prepare)?;
        Ok::<_, Throwable>(document.errors[0].message.clone())
    };
    // Failures are not kept.
    assert_eq!("failed", (*get("{ a }").unwrap_err()).to_string());
    assert_eq!("{ a }", get("{ a }").unwrap());
    assert_eq!("{ a }", get("{ a }").unwrap());
    assert_eq!(2, calls.load(SeqCst));
    assert_eq!("{ b }", get("{ b }").unwrap());
    assert_eq!(3, calls.load(SeqCst));
}
