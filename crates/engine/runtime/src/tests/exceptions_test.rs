// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/ExceptionsTest.kt
use std::collections::{HashMap, HashSet};
use crate::field_fetching_exception::FieldFetchingException;

// Kotlin line 11
pub struct ExceptionsTest {
    default_sdl: String,
}

impl ExceptionsTest {
    pub fn new() -> Self {
        Self { default_sdl: "type Query { field: Int }".to_owned() }
    }

    pub fn simple_sync_data_fetcher(&self) {
        let exception = execute("{ field }".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 18")));
        assert!(todo!("translate IsExpression at Kotlin line 25"));
    }

    pub fn simple_async_data_fetcher(&self) {
        let exception = execute("{ field }".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 33")));
        assert!(todo!("translate IsExpression at Kotlin line 42"), todo!("translate StringTemplateExpression at Kotlin line 42"));
    }

    pub fn resolver_returning_a_non_iterable_for_a_list_field_surfaces_a_field_error(&self) {
        todo!("translate CallExpression at Kotlin line 47");
    }

    fn execute(&self, query: String, resolvers: HashMap<String, HashMap<String, DataFetcher<KotlinAny>>>, sdl: String) -> Option<KotlinError> { todo!("translate CallExpression at Kotlin line 69") }
}
