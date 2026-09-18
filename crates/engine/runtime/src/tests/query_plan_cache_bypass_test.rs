// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/QueryPlanCacheBypassTest.kt
use std::collections::{HashMap, HashSet};
use crate::composite_local_context::set_skip_query_plan_cache;

// Kotlin line 21
pub struct QueryPlanCacheBypassTest {
    schema: Inferred,
}

impl QueryPlanCacheBypassTest {
    pub fn new() -> Self {
        Self { schema: create_schema("type Query { x: Int y: Int }".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 24"))) }
    }

    pub fn a_request_marked_to_skip_the_query_plan_cache_does_not_cache_its_plan_for_later_requests(&self) {
        todo!("translate CallExpression at Kotlin line 29");
    }

    pub fn a_request_marked_to_skip_the_query_plan_cache_does_not_reuse_the_plan_cached_for_its_query_text(&self) {
        todo!("translate CallExpression at Kotlin line 42");
    }

    fn create_graph_ql(&self) -> GraphQL { create_viaduct_graph_ql(self.schema, RewritingDocumentProvider::new(), QueryPlanFactory::Cached::new()) }

    async fn execute(&self, rewrite_document: bool) -> Option<HashMap<String, Option<KotlinAny>>> {
        let input = create_execution_input(self.schema, QUERY, GraphQLContext::of(map_of(todo!("translate BinaryExpression at Kotlin line 64"))));
        let result = execute_async(input).await_();
        assert_eq!(vec![], result.errors);
        return result.get_data();
    }
}

pub struct QueryPlanCacheBypassTest_RewritingDocumentProvider {

}

impl QueryPlanCacheBypassTest_RewritingDocumentProvider {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn get_document_async(&self, execution_input: ExecutionInput, parse_and_validate_function: Function<ExecutionInput, PreparsedDocumentEntry>) -> CompletableFuture<PreparsedDocumentEntry> {
        let entry = parse_and_validate_function.apply(execution_input);
        if execution_input.graph_ql_context.get(REWRITE_DOCUMENT) != true {
            return CompletableFuture::completed_future(entry);
        };
        execution_input.set_skip_query_plan_cache(true);
        return CompletableFuture::completed_future(PreparsedDocumentEntry::new(Parser::parse(REWRITTEN_QUERY)));
    }
}

pub struct QueryPlanCacheBypassTest_Companion {
    pub query: String,
    pub rewritten_query: String,
    pub rewrite_document: String,
}

impl QueryPlanCacheBypassTest_Companion {
    pub fn new() -> Self {
        Self { query: "{ x y }".to_owned(), rewritten_query: "{ x }".to_owned(), rewrite_document: "test.rewriteDocument".to_owned() }
    }
}
