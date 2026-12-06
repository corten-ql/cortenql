use std::sync::Arc;

use moka::sync::Cache;
use viaduct_engine::api::engine_schema::EngineSchema;
use viaduct_engine::api::schema_id::SchemaId;
use viaduct_engine::api::ExecutionInput;
use viaduct_engine::wiring::document_provider::{PreparsedDocument, PreparsedDocumentProvider};
use viaduct_errors::throwable::Throwable;

/// Creates the document provider for the engine of a schema.
pub type DocumentProviderFactory =
    Arc<dyn Fn(&SchemaId, &EngineSchema) -> Arc<dyn PreparsedDocumentProvider> + Send + Sync>;

/// Remembers documents by their text. Clients should use variables, so that there are not too many.
pub struct CachingPreparsedDocumentProvider {
    cache: Cache<String, PreparsedDocument>,
}
impl Default for CachingPreparsedDocumentProvider {
    fn default() -> Self {
        Self { cache: Cache::new(10_000) }
    }
}
impl PreparsedDocumentProvider for CachingPreparsedDocumentProvider {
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
