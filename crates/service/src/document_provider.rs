//! The cache of parsed and validated documents that each engine uses by default.
use std::sync::Arc;

use cortenql_engine::api::engine_schema::EngineSchema;
use cortenql_engine::api::schema_id::SchemaId;
use cortenql_engine::api::ExecutionInput;
use cortenql_engine::runtime::cache_weight::{document_weight, text_key, Weighed};
use cortenql_engine::wiring::document_provider::{PreparsedDocument, PreparsedDocumentProvider};
use moka::sync::Cache;

/// Creates the document provider for the engine of a schema.
pub type DocumentProviderFactory =
    Arc<dyn Fn(&SchemaId, &EngineSchema) -> Arc<dyn PreparsedDocumentProvider> + Send + Sync>;

/// How many bytes of documents the default provider keeps: about 5,000 small queries.
pub const DEFAULT_MAXIMUM_BYTES: u64 = 64 * 1024 * 1024;

/// Remembers valid documents by their text. Clients should use variables, so that there are not too many.
pub struct CachingPreparsedDocumentProvider {
    /// By the hash of the text of the operation.
    cache: Cache<[u8; 32], Weighed<PreparsedDocument>>,
}
impl CachingPreparsedDocumentProvider {
    /// Keeps documents up to about `maximum_bytes`. A larger document is not kept at all.
    pub fn new(maximum_bytes: u64) -> Self {
        let cache = Cache::builder().max_capacity(maximum_bytes).weigher(|_, document: &Weighed<_>| document.weight);
        Self { cache: cache.build() }
    }
}
/// Keeps [`DEFAULT_MAXIMUM_BYTES`].
impl Default for CachingPreparsedDocumentProvider {
    fn default() -> Self {
        Self::new(DEFAULT_MAXIMUM_BYTES)
    }
}

impl PreparsedDocumentProvider for CachingPreparsedDocumentProvider {
    /// Parses and validates a text once. Requests with the same text at the same time wait for one result.
    /// A document with errors is returned to all of them and is not remembered, since clients have no reason to send
    /// it again.
    fn document(
        &self,
        input: &ExecutionInput,
        parse_and_validate: &dyn Fn(&ExecutionInput) -> PreparsedDocument,
    ) -> PreparsedDocument {
        let text = input.operation_text();
        let mut is_new = false;
        let document = self.cache.try_get_with(text_key(&[text]), || {
            is_new = true;
            let document = parse_and_validate(input);
            match document.errors.is_empty() {
                true => Ok(Weighed { value: document, weight: document_weight(text) }),
                false => Err(document),
            }
        });
        if is_new {
            // Until the cache has done its housekeeping, it can be too full.
            self.cache.run_pending_tasks();
        }
        document.map_or_else(|invalid| (*invalid).clone(), |weighed| weighed.value)
    }
}
