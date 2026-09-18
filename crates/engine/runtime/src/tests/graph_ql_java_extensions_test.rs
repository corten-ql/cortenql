// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/GraphQLJavaExtensionsTest.kt
use std::collections::{HashMap, HashSet};
use crate::composite_local_context::CompositeLocalContext;

// Kotlin line 13
pub struct GraphQLJavaExtensionsTest {

}

impl GraphQLJavaExtensionsTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn instrumentation_context_on_completed_nullable_forwards_nullable_completion(&self) {
        let throwable = RuntimeException::new("failed".to_owned());
        let mut captured_result: Option<KotlinAny> = Unit;
        let mut captured_throwable: Option<KotlinError> = None;
        let context = todo!("translate ObjectLiteralExpression at Kotlin line 20");
        context.on_completed_nullable(None, throwable);
        assert_null(captured_result);
        assert_same(throwable, captured_throwable);
    }

    pub fn fetched_value_composite_local_context(&self) {
        FetchedValue::new(None, vec![], None)::todo!("translate CallExpression at Kotlin line 41");
        FetchedValue::new(None, vec![], CompositeLocalContext::empty)::todo!("translate CallExpression at Kotlin line 46");
        FetchedValue::new(None, vec![], Unit)::todo!("translate CallExpression at Kotlin line 51");
    }

    pub fn data_fetcher_result_composite_local_context(&self) {
        DataFetcherResult::new_result()::build()::todo!("translate CallExpression at Kotlin line 61");
        DataFetcherResult::new_result()::local_context(CompositeLocalContext::empty)::build()::todo!("translate CallExpression at Kotlin line 69");
        DataFetcherResult::new_result()::local_context(Unit)::build()::todo!("translate CallExpression at Kotlin line 77");
    }
}
