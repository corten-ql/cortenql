//! The cache of parsed and validated documents that each engine uses by default.
use std::sync::Arc;

use cortenql_engine::api::engine_schema::EngineSchema;
use cortenql_engine::api::schema_id::SchemaId;
use cortenql_engine::api::ExecutionInput;
use cortenql_engine::wiring::document_provider::{PreparsedDocument, PreparsedDocumentProvider};
use cortenql_errors::throwable::Throwable;
use moka::sync::Cache;

/// Creates the document provider for the engine of a schema.
pub type DocumentProviderFactory =
    Arc<dyn Fn(&SchemaId, &EngineSchema) -> Arc<dyn PreparsedDocumentProvider> + Send + Sync>;

/// Remembers documents by their text. Clients should use variables, so that there are not too many.
pub struct CachingPreparsedDocumentProvider {
    /// At most 10,000 documents, by the text of the operation.
    cache: Cache<String, PreparsedDocument>,
}
impl Default for CachingPreparsedDocumentProvider {
    fn default() -> Self {
        Self { cache: Cache::new(10_000) }
    }
}
impl PreparsedDocumentProvider for CachingPreparsedDocumentProvider {
    /// Parses and validates a text once. Requests with the same text at the same time wait for one result.
    /// A failure is returned to all of them and is not remembered.
    fn document(
        &self,
        input: &ExecutionInput,
        parse_and_validate: &dyn Fn(&ExecutionInput) -> Result<PreparsedDocument, Throwable>,
    ) -> Result<PreparsedDocument, Throwable> {
        let text = input.operation_text();
        let document = self.cache.try_get_with_by_ref(text, || parse_and_validate(input));
        document.map_err(|error: Arc<Throwable>| (*error).clone())
    }
}
