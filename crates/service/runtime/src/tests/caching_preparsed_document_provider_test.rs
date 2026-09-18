// Draft only. Source core/service/runtime/src/test/kotlin/viaduct/service/runtime/CachingPreparsedDocumentProviderTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 14
pub struct CachingPreparsedDocumentProviderTest {
    provider: CachingPreparsedDocumentProvider,
    mock_compute_function: Function<ExecutionInput, PreparsedDocumentEntry>,
    mock_entry: PreparsedDocumentEntry,
}

impl CachingPreparsedDocumentProviderTest {
    pub fn new() -> Self {
        Self { provider: todo!("derive property at Kotlin line 15"), mock_compute_function: todo!("derive property at Kotlin line 16"), mock_entry: todo!("derive property at Kotlin line 17") }
    }

    pub fn set_up(&self) {
        self.provider = CachingPreparsedDocumentProvider::new();
        self.mock_compute_function = mockk();
        self.mock_entry = mockk();
    }

    pub fn should_cache_and_return_same_result_for_identical_queries(&self) {
        let query = "query { user { id } }".to_owned();
        let input1 = ExecutionInput::new_execution_input()::query(query)::build();
        let input2 = ExecutionInput::new_execution_input()::query(query)::build();
        todo!("translate BinaryExpression at Kotlin line 31");
        let result1 = self.provider.get_document_async(input1, self.mock_compute_function);
        let result2 = self.provider.get_document_async(input2, self.mock_compute_function);
        assert_eq!(self.mock_entry, result1.get());
        assert_eq!(self.mock_entry, result2.get());
        assert!(result1.is_done && result2.is_done);
        todo!("translate CallExpression at Kotlin line 39");
    }

    pub fn should_cache_different_queries_separately(&self) {
        let query1 = "query { user { id } }".to_owned();
        let query2 = "query { user { name } }".to_owned();
        let input1 = ExecutionInput::new_execution_input()::query(query1)::build();
        let input2 = ExecutionInput::new_execution_input()::query(query2)::build();
        todo!("translate BinaryExpression at Kotlin line 48");
        self.provider.get_document_async(input1, self.mock_compute_function);
        self.provider.get_document_async(input2, self.mock_compute_function);
        todo!("translate CallExpression at Kotlin line 53");
    }
}
