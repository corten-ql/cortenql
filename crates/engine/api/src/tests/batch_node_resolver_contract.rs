// Draft only. Source core/engine/api/src/testFixtures/kotlin/viaduct/engine/runtime/execution/BatchNodeResolverContract.kt
use std::collections::{HashMap, HashSet};
use crate::engine_execution_context::EngineExecutionContext;
use crate::engine_object_data::EngineObjectData;
use crate::batch_execution_context::invocation_context_for;
use crate::tests::engine_test_module::EngineTestModule;
use crate::tests::mocks::create_engine_object_data;
use crate::tests::feature_test::fetch_as;

// Kotlin line 25
pub trait BatchNodeResolverContract {
    fn node_batch_resolver_returns_value(&self) {
        todo!("translate CallExpression at Kotlin line 44").todo!("translate CallExpression at Kotlin line 65");
    }
    fn node_batch_resolver_batches(&self) {
        todo!("translate CallExpression at Kotlin line 73").todo!("translate CallExpression at Kotlin line 98");
    }
    fn node_batch_resolver_throws(&self) {
        todo!("translate CallExpression at Kotlin line 106").todo!("translate CallExpression at Kotlin line 121");
    }
    fn node_batch_resolver_returns_partial_errors(&self) {
        todo!("translate CallExpression at Kotlin line 135").todo!("translate CallExpression at Kotlin line 161");
    }
    fn repeated_references_to_a_node_reuse_its_batch_result(&self, selective: bool) {
        let calls = CopyOnWriteArrayList::new();
        todo!("translate CallExpression at Kotlin line 176").todo!("translate CallExpression at Kotlin line 190");
        assert_eq!(vec!["same-product".to_owned()], calls.to_list());
    }
    fn a_failed_selective_node_result_is_not_reused_for_a_narrower_request(&self) {
        todo!("translate CallExpression at Kotlin line 199").todo!("translate CallExpression at Kotlin line 221");
    }
    fn an_item_failure_in_a_node_batch_leaves_sibling_nodes_and_other_fields_intact(&self) {
        let calls = CopyOnWriteArrayList::new();
        todo!("translate CallExpression at Kotlin line 233").todo!("translate CallExpression at Kotlin line 257");
        assert!(calls.todo!("translate CallExpression at Kotlin line 264"), format!("The failing node must belong to a shared call: {}", calls));
    }
    fn a_thrown_node_batch_failure_fails_each_node_and_leaves_other_fields_intact(&self, throws_cancellation: bool) {
        let failure = if throws_cancellation { CancellationException::new("node batch cancelled itself".to_owned()) } else { IllegalStateException::new("node batch failed".to_owned()) };
        let calls = CopyOnWriteArrayList::new();
        todo!("translate CallExpression at Kotlin line 272").todo!("translate CallExpression at Kotlin line 290");
        assert!(calls.todo!("translate CallExpression at Kotlin line 298"), format!("The failure must originate in a shared call: {}", calls));
    }
    fn node_batch_items_run_nested_queries_through_distinct_execution_handles(&self) {
        let component_by_kit = map_of(todo!("translate BinaryExpression at Kotlin line 303"), todo!("translate BinaryExpression at Kotlin line 303"));
        let component_prices = map_of(todo!("translate BinaryExpression at Kotlin line 304"), todo!("translate BinaryExpression at Kotlin line 304"));
        let assembly_fee = 5;
        let resolver_calls = CopyOnWriteArrayList::new();
        let kit_execution_handles = ConcurrentHashMap::new();
        todo!("translate CallExpression at Kotlin line 309");
        assert_eq!(vec!["camp-kit".to_owned(), "compass".to_owned(), "lantern".to_owned(), "trail-kit".to_owned()], resolver_calls.flatten().sorted());
        assert_not_same(kit_execution_handles.get_value("trail-kit".to_owned()), kit_execution_handles.get_value("camp-kit".to_owned()));
        assert!(resolver_calls.todo!("translate CallExpression at Kotlin line 336"), "Both kit lookups should reach the resolver in one call".to_owned());
    }
    fn a_nested_query_can_resolve_a_node_still_pending_in_the_outer_batch(&self, selective: bool) {
        let outer_query = todo!("translate StringTemplateExpression at Kotlin line 344").trim_indent();
        let inner_query_from_kit = todo!("translate StringTemplateExpression at Kotlin line 350");
        let node_batches = CopyOnWriteArrayList::new();
        todo!("translate CallExpression at Kotlin line 353");
        let outer_query_batch = set_of("trail-kit".to_owned(), "compass".to_owned());
        let inner_query_batch = set_of("compass".to_owned());
        let actual_batch_counts = node_batches.todo!("translate CallExpression at Kotlin line 376").each_count();
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 378"), todo!("translate BinaryExpression at Kotlin line 378")), actual_batch_counts);
    }
    fn node_reads_after_a_nested_mutation_observe_its_write(&self, selective: bool) {
        let mut stored_version = 1;
        todo!("translate CallExpression at Kotlin line 385").todo!("translate CallExpression at Kotlin line 422");
    }
    fn a_narrower_selective_request_gets_its_own_result_after_a_partial_wider_result(&self) {
        let products = map_of(todo!("translate BinaryExpression at Kotlin line 430"), todo!("translate BinaryExpression at Kotlin line 431"));
        let title_fallback_reached = CompletableDeferred::new();
        let node_batches = CopyOnWriteArrayList::new();
        todo!("translate CallExpression at Kotlin line 436");
        assert!(node_batches.todo!("translate CallExpression at Kotlin line 475"), "The wide lookup and the other product should reach the node resolver in one call".to_owned());
    }
    fn excluded_selection_metadata_distinguishes_selective_node_requests(&self) {
        todo!("translate CallExpression at Kotlin line 482").todo!("translate CallExpression at Kotlin line 501");
    }
    fn a_field_batch_can_read_a_node_that_depends_on_another_item_in_that_batch(&self) {
        let ready_reads = AtomicInteger::new();
        let both_field_inputs_ready = CompletableDeferred::new();
        let sources_in_each_batch = CopyOnWriteArrayList::new();
        let read_node_value: Box<dyn Fn(EngineExecutionContext) -> i32> = todo!("translate LambdaExpression at Kotlin line 513");
        todo!("translate CallExpression at Kotlin line 519");
        assert_eq!(set_of(FieldValueSource::read_node, FieldValueSource::return_constant), sources_in_each_batch.first(), "The node read and the value it depends on should be in the same field batch".to_owned());
    }
    fn concurrent_top_level_executions_never_combine_node_tenant_inputs(&self) {
        let calls = CopyOnWriteArrayList::new();
        let entered_requests = ConcurrentHashMap::new_key_set();
        let both_requests_entered = CompletableDeferred::new();
        todo!("translate CallExpression at Kotlin line 560").todo!("translate CallExpression at Kotlin line 583");
        assert!(calls.todo!("translate CallExpression at Kotlin line 588"), format!("Node tenant calls must contain one request: {}", calls));
        assert!(calls.todo!("translate CallExpression at Kotlin line 589"), format!("Request A must form a node batch: {}", calls));
        assert!(calls.todo!("translate CallExpression at Kotlin line 590"), format!("Request B must form a node batch: {}", calls));
    }
    fn with_product_node_batch(&self, selective: bool, before_product_reference: Box<dyn Fn(bool) -> ()>, resolve_title_field: Box<dyn Fn(Inferred) -> Option<Inferred>>, resolve_batch: Box<dyn Fn(Vec<ProductBatchItem>) -> HashMap<ProductBatchItem, HashMap<String, Option<KotlinAny>>>>, test: Inferred) {
        let title_directive = if resolve_title_field == None { "".to_owned() } else { " @resolver".to_owned() };
        todo!("translate CallExpression at Kotlin line 601").run_contract_test(test);
    }
    fn with_node_and_field_batch(&self, product_id: String, resolve_direct_node_read: Box<dyn Fn(EngineExecutionContext) -> i32>, resolve_node_value: Box<dyn Fn(EngineExecutionContext) -> i32>, value_query_selections: String, resolve_ready: Box<dyn Fn() -> bool>, resolve_value_batch: Box<dyn Fn(Vec<ValueBatchItem>) -> HashMap<ValueBatchItem, i32>>, test: Inferred) {
        todo!("translate CallExpression at Kotlin line 646").run_contract_test(test);
    }
    async fn query(&self, selections: String) -> Sync { query(engine_selection_set_factory.engine_selection_set("Query".to_owned(), selections, HashMap::new())) }
}

pub struct BatchNodeResolverContract_Companion {
    pub schema_sdl: String,
}

impl BatchNodeResolverContract_Companion {
    pub fn new() -> Self {
        Self { schema_sdl: todo!("translate StringTemplateExpression at Kotlin line 28").trim_indent() }
    }
}

// Kotlin line 700
#[derive(Debug, Clone, PartialEq)]
pub struct ProductBatchItem {
    pub id: String,
    pub fields: HashSet<String>,
    pub context: EngineExecutionContext,
}

impl ProductBatchItem {
    pub fn new(id: String, fields: HashSet<String>, context: EngineExecutionContext) -> Self {
        Self { id, fields, context }
    }
}

// Kotlin line 702
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FieldValueSource {
    READ_NODE,
    RETURN_CONSTANT
}

// Kotlin line 704
#[derive(Debug, Clone, PartialEq)]
pub struct ValueBatchItem {
    pub source: FieldValueSource,
    pub context: EngineExecutionContext,
}

impl ValueBatchItem {
    pub fn new(source: FieldValueSource, context: EngineExecutionContext) -> Self {
        Self { source, context }
    }
}
