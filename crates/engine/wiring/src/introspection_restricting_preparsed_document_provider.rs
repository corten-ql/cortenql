// Draft only. Source core/engine/wiring/src/main/kotlin/viaduct/engine/IntrospectionRestrictingPreparsedDocumentProvider.kt
use std::collections::{HashMap, HashSet};
use vd_engine_runtime::composite_local_context::set_is_introspective;

// Kotlin line 14
pub struct IntrospectionRestrictingPreparsedDocumentProvider {
    wrapped_provider: PreparsedDocumentProvider,
}

impl IntrospectionRestrictingPreparsedDocumentProvider {
    pub fn new(wrapped_provider: PreparsedDocumentProvider) -> Self {
        Self { wrapped_provider }
    }

    pub fn get_document_async(&self, execution_input: ExecutionInput, parse_and_validate_function: Function<ExecutionInput, PreparsedDocumentEntry>) -> CompletableFuture<Option<PreparsedDocumentEntry>> { self.wrapped_provider.get_document_async(execution_input, parse_and_validate_function).todo!("translate CallExpression at Kotlin line 21") }
}
