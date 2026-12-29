//! [`DocumentCache`]: the valid documents of an engine, by their schema and text.
use moka::sync::Cache;

use crate::api::engine_schema::EngineSchema;
use crate::runtime::cache_weight::{document_weight, text_key, Weighed};
use crate::wiring::document_validation::CheckedDocument;

/// How many bytes of documents an engine keeps by default: about 5,000 small queries.
pub const DEFAULT_MAXIMUM_BYTES: u64 = 64 * 1024 * 1024;

/// Remembers valid documents by their schema and text. Clients should use variables, so that there are not too many.
///
/// A document is only valid for the schema that it was validated against. A request with another schema never gets it,
/// even if the text is the same.
pub(crate) struct DocumentCache {
    /// By the schema that the client sees, and the hash of the text of the operation.
    documents: Cache<(EngineSchema, [u8; 32]), Weighed<CheckedDocument>>,
}

impl DocumentCache {
    /// Keeps documents up to about `maximum_bytes`. A larger document is not kept at all.
    pub(crate) fn new(maximum_bytes: u64) -> Self {
        let documents =
            Cache::builder().max_capacity(maximum_bytes).weigher(|_, document: &Weighed<_>| document.weight);
        Self { documents: documents.build() }
    }

    /// The document for a schema and a text, which `parse_and_validate` makes if there is none yet. Requests with the
    /// same ones at the same time wait for one result.
    ///
    /// A document with errors is returned to all of them and is not remembered, since clients have no reason to send
    /// it again.
    pub(crate) fn get_or_prepare(
        &self,
        schema: &EngineSchema,
        text: &str,
        parse_and_validate: impl FnOnce() -> CheckedDocument,
    ) -> CheckedDocument {
        let mut is_new = false;
        let document = self.documents.try_get_with((schema.clone(), text_key(&[text])), || {
            is_new = true;
            let document = parse_and_validate();
            match document.errors.is_empty() {
                true => Ok(Weighed { value: document, weight: document_weight(text) }),
                false => Err(document),
            }
        });
        if is_new {
            // Until the cache has done its housekeeping, it can be too full.
            self.documents.run_pending_tasks();
        }
        document.map_or_else(|invalid| (*invalid).clone(), |weighed| weighed.value)
    }
}
