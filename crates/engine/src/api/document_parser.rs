//! Parses GraphQL documents, with a limit on nesting and a cache for text that is parsed repeatedly.
//!
//! Operations, fragments and required selections all go through here, so they share the cache.
use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex, PoisonError};

use apollo_compiler::ast::Document;
use apollo_compiler::parser::Parser;
use cortenql_errors::throwable::Throwable;
use cortenql_graphql::ast_node::syntax_error;

/// How deeply selections and values can be nested.
///
/// Upstream sets no limit. On the JVM a document that is too deep fails with a `StackOverflowError`,
/// but here it would end the process, so there has to be one. A debug build needs the most stack: with the usual
/// 2 MiB of a thread, parsing gets to about 660 levels and planning a query to about 490. Queries of real clients
/// have less than 50.
pub const MAX_DEPTH: usize = 250;

/// Parses a document of any length. Use [`parse_document_cached`] for text that is parsed repeatedly.
pub fn parse_document(text: &str) -> Result<Document, Throwable> {
    Parser::new()
        .recursion_limit(MAX_DEPTH)
        .parse_ast(text, "document.graphql")
        .map_err(|failure| syntax_error(&failure.errors))
}

/// At most this many documents are kept.
const CACHE_SIZE: usize = 10_000;
/// The process-wide cache behind [`parse_document_cached`].
static CACHE: LazyLock<Mutex<Cache>> = LazyLock::new(Mutex::default);

/// Keeps the documents that were used recently, in two generations. When the newer one is full it
/// replaces the older one, so a document is dropped if it was not used for a whole generation.
#[derive(Default)]
struct Cache {
    newer: HashMap<String, Arc<Document>>,
    older: HashMap<String, Arc<Document>>,
}
impl Cache {
    /// Looks in both generations. A hit in the older one moves the document to the newer one.
    fn get(&mut self, text: &str) -> Option<Arc<Document>> {
        if let Some(document) = self.newer.get(text) {
            return Some(document.clone());
        }
        let (text, document) = self.older.remove_entry(text)?;
        self.insert(text, document.clone());
        Some(document)
    }
    /// Adds to the newer generation. If that one is full, it first becomes the older one, which drops the
    /// previous older generation.
    fn insert(&mut self, text: String, document: Arc<Document>) {
        if self.newer.len() >= CACHE_SIZE / 2 {
            self.older = std::mem::take(&mut self.newer);
        }
        self.newer.insert(text, document);
    }
    /// Keeps the document that is already there, if any.
    fn get_or_insert(&mut self, text: &str, document: Arc<Document>) -> Arc<Document> {
        self.get(text).unwrap_or_else(|| {
            self.insert(text.to_owned(), document.clone());
            document
        })
    }
}

/// Runs `block` with the cache locked. A poisoned lock is used anyway, since the maps stay consistent.
fn with_cache<R>(block: impl FnOnce(&mut Cache) -> R) -> R {
    block(&mut CACHE.lock().unwrap_or_else(PoisonError::into_inner))
}

/// Like [`parse_document`], but returns the same document again for text it has seen recently.
/// Failures are not cached.
pub fn parse_document_cached(text: &str) -> Result<Arc<Document>, Throwable> {
    if let Some(document) = with_cache(|cache| cache.get(text)) {
        return Ok(document);
    }
    let document = Arc::new(parse_document(text)?);
    Ok(with_cache(|cache| cache.get_or_insert(text, document)))
}

/// Adds a document that was parsed elsewhere, unless there is already one for the text.
#[cfg(test)]
pub(crate) fn add_to_cache(text: &str, document: Arc<Document>) {
    with_cache(|cache| cache.get_or_insert(text, document));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cache_is_bounded_and_keeps_what_is_used() {
        let mut cache = Cache::default();
        let document = Arc::new(Document::new());
        cache.insert("used".into(), document.clone());
        for i in 0..3 * CACHE_SIZE {
            cache.insert(i.to_string(), document.clone());
            assert!(cache.get("used").is_some());
            assert!(cache.newer.len() + cache.older.len() <= CACHE_SIZE);
        }
        assert!(cache.get("0").is_none());
    }
}
