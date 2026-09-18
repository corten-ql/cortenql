// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/SelectiveNodeExecutionContractTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_arbitrary::checked_arb::CheckedArb;
use vd_shared_arbitrary::config::Config;
use vd_shared_arbitrary::tests::deep_arb_suite::DeepArbSuite;
use vd_shared_arbitrary::tests::kotest_property_base::KotestPropertyBase;
use vd_shared_arbitrary::checked_arb::with_check;
use vd_shared_arbitrary::configs::BatchingResolverWeight;
use vd_shared_arbitrary::configs::CheckerErrorWeight;
use vd_shared_arbitrary::configs::CheckerExceptionWeight;
use vd_shared_arbitrary::configs::DeterministicResolveWeight;
use vd_shared_arbitrary::configs::FieldCheckerWeight;
use vd_shared_arbitrary::configs::FieldResolverExceptionWeight;
use vd_shared_arbitrary::configs::NodeResolverExceptionWeight;
use vd_shared_arbitrary::configs::ResolverFieldRefWeight;
use vd_shared_arbitrary::configs::SelectedTypeBias;
use vd_shared_arbitrary::configs::SelectiveResolverWeight;
use vd_shared_arbitrary::configs::TypeCheckerWeight;
use vd_shared_arbitrary::configs::UndeclaredFieldResolverWeight;
use vd_shared_arbitrary::configs::UndeclaredNodeResolverWeight;
use vd_shared_arbitrary::configs::VariableWeight;
use vd_shared_arbitrary::configs::VariablesResolverExceptionWeight;
use vd_shared_arbitrary::util_63014771::as_viaduct_schema;
use vd_shared_arbitrary::viaducts::viaduct;
use vd_shared_arbitrary::viaduct_execution_inputs::viaduct_execution_input;
use vd_engine_wiring::engine_configuration::EngineConfiguration;
use vd_engine_api::caller::Caller;
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::engine_selection_set::EngineSelection;
use vd_engine_api::engine_selection_set::EngineSelectionSet;
use vd_engine_api::node_engine_object_data::NodeEngineObjectData;
use vd_engine_api::resolved_engine_object_data::ResolvedEngineObjectData;
use vd_engine_api::batch_execution_context::invocation_context_for;
use vd_engine_api::tests::mocks::MockTenantModuleBootstrapper;
use vd_engine_api::tests::mocks::create_engine_object_data;
use vd_engine_api::tests::feature_test::feature_test_default;
use vd_engine_api::tests::feature_test::fetch_as;
use vd_engine_api::materialized_field_value_reader::MaterializedFieldValueReader;
use crate::tests::engine1_query_execution_contract::Engine1QueryExecutionContract;
use vd_shared_errors::exceptions::TenantException;
use vd_shared_errors::exceptions::TenantResolverException;
use vd_service_api::execution_input::ExecutionInput;
use vd_service_api::graph_ql_error::GraphQLError;
use vd_service_api::viaduct::Viaduct;
use vd_service_api::error_reporter::ErrorReporter;
use vd_service_api::resolver_error_builder::ResolverErrorBuilder;
use vd_service_api::global_id_codec_default::GlobalIDCodecDefault;

// Kotlin line 70
pub struct SelectiveNodeExecutionContractTest {
    bar_with_y: Inferred,
}

impl SelectiveNodeExecutionContractTest {
    pub fn new() -> Self {
        Self { bar_with_y: todo!("translate CallExpression at Kotlin line 71") }
    }

    pub fn abstract_fields_launch_required_selections_only_for_their_concrete_type(&self, origin_filtering_kill_switch: bool) {
        let bar_variable_calls = AtomicInteger::new();
        let foo_id = GlobalIDCodecDefault::serialize("Foo".to_owned(), "foo".to_owned());
        let bar_id = GlobalIDCodecDefault::serialize("Bar".to_owned(), "bar".to_owned());
        todo!("translate CallExpression at Kotlin line 88").todo!("translate CallExpression at Kotlin line 117");
    }

    pub fn missing_nested_rss_rematerializes_node_source(&self) {
        let foo_calls = AtomicInteger::new();
        run_nested_rss_coverage_of_selective_node(foo_calls);
        assert_eq!(2, foo_calls.get());
    }

    pub fn node_resolver_can_query_during_refetch(&self) {
        let node_calls = AtomicInteger::new();
        run_selective_node_resolver_subquery(node_calls);
        assert_eq!(2, node_calls.get());
    }
}

pub struct SelectiveNodeExecutionContractTest_ErrorTests {

}

impl SelectiveNodeExecutionContractTest_ErrorTests {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn selective_node_failures_preserve_embedder_error_classification(&self, mat_enabled: bool, fields: String, tenant_exception: bool) {
        let failure = if tenant_exception { MissingNodeException::new() } else { RuntimeException::new("node not found".to_owned()) };
        let reported = vec![];
        let handler = ViaductDataFetcherExceptionHandler::new(todo!("translate CallExpression at Kotlin line 175"), todo!("translate CallExpression at Kotlin line 176"));
        todo!("translate CallExpression at Kotlin line 185").todo!("translate CallExpression at Kotlin line 199");
        assert_same(failure, reported.single());
    }

    pub fn materialization_invariant_failures_remain_internal_errors(&self) {
        let reported = vec![];
        todo!("translate CallExpression at Kotlin line 220").todo!("translate CallExpression at Kotlin line 238");
        assert_instance_of(todo!("translate ClassLiteralExpression at Kotlin line 252").java, reported.single());
        assert!(todo!("translate PostfixExpression at Kotlin line 253").contains("broken materialization".to_owned()));
    }
}

pub struct SelectiveNodeExecutionContractTest_MissingNodeException {

}

impl SelectiveNodeExecutionContractTest_MissingNodeException {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct SelectiveNodeExecutionContractTest_BasicExecutionTests {

}

impl SelectiveNodeExecutionContractTest_BasicExecutionTests {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn engine_managed_node_fields_still_resolve_the_node_reference(&self) {
        let node_calls = AtomicInteger::new(0);
        let mut node_reference: NodeEngineObjectData;
        todo!("translate CallExpression at Kotlin line 265").todo!("translate CallExpression at Kotlin line 283");
        assert_eq!(1, node_calls.get());
        todo!("translate CallExpression at Kotlin line 289");
    }

    pub fn materialization_output_selections_preserve_path_specific_concrete_ownership(&self) {
        let root_calls = AtomicInteger::new();
        let mut materialization_selections: Option<EngineSelectionSet> = None;
        todo!("translate CallExpression at Kotlin line 301").todo!("translate CallExpression at Kotlin line 361");
        assert_eq!(2, root_calls.get());
        let selections = check_not_null(materialization_selections);
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 371"), todo!("translate BinaryExpression at Kotlin line 372")), map_of(todo!("translate BinaryExpression at Kotlin line 375"), todo!("translate BinaryExpression at Kotlin line 379")));
    }

    pub fn fully_skipped_selection_still_resolves_node_reference(&self) {
        let mut node_reference: NodeEngineObjectData;
        todo!("translate CallExpression at Kotlin line 391").todo!("translate CallExpression at Kotlin line 408");
        todo!("translate CallExpression at Kotlin line 413");
    }
}

pub struct SelectiveNodeExecutionContractTest_BasicExecutionTests_ArbitraryTests {

}

impl SelectiveNodeExecutionContractTest_BasicExecutionTests_ArbitraryTests {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct SelectiveNodeExecutionContractTest_ParentFields {

}

impl SelectiveNodeExecutionContractTest_ParentFields {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn parent_traversal_does_not_re_invoke_the_selective_node_resolver_for_already_resolved_data(&self) {
        let node_calls = AtomicInteger::new();
        todo!("translate CallExpression at Kotlin line 435").todo!("translate CallExpression at Kotlin line 471");
        assert_eq!(1, node_calls.get());
    }
}

pub struct SelectiveNodeExecutionContractTest_ParentFields_ArbitraryTests {

}

impl SelectiveNodeExecutionContractTest_ParentFields_ArbitraryTests {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct SelectiveNodeExecutionContractTest_AbstractTypeTests {

}

impl SelectiveNodeExecutionContractTest_AbstractTypeTests {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct SelectiveNodeExecutionContractTest_AbstractTypeTests_ArbitraryTests {

}

impl SelectiveNodeExecutionContractTest_AbstractTypeTests_ArbitraryTests {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct SelectiveNodeExecutionContractTest_CoverageTests {

}

impl SelectiveNodeExecutionContractTest_CoverageTests {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn configured_reader_supplies_returned_coverage_and_path_reads(&self) {
        let foo_calls = AtomicInteger::new();
        todo!("translate CallExpression at Kotlin line 508").todo!("translate CallExpression at Kotlin line 534");
        assert_eq!(1, foo_calls.get());
    }
}

pub struct SelectiveNodeExecutionContractTest_RecursiveTests {

}

impl SelectiveNodeExecutionContractTest_RecursiveTests {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct SelectiveNodeExecutionContractTest_RecursiveTests_ArbitraryTests {

}

impl SelectiveNodeExecutionContractTest_RecursiveTests_ArbitraryTests {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct SelectiveNodeExecutionContractTest_ListTests {

}

impl SelectiveNodeExecutionContractTest_ListTests {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct SelectiveNodeExecutionContractTest_ListTests_ArbitraryTests {

}

impl SelectiveNodeExecutionContractTest_ListTests_ArbitraryTests {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct SelectiveNodeExecutionContractTest_VariablesTests {

}

impl SelectiveNodeExecutionContractTest_VariablesTests {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct SelectiveNodeExecutionContractTest_VariablesTests_ArbitraryTests {

}

impl SelectiveNodeExecutionContractTest_VariablesTests_ArbitraryTests {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct SelectiveNodeExecutionContractTest_CheckerTests {

}

impl SelectiveNodeExecutionContractTest_CheckerTests {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct SelectiveNodeExecutionContractTest_CheckerTests_ArbitraryTests {

}

impl SelectiveNodeExecutionContractTest_CheckerTests_ArbitraryTests {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct SelectiveNodeExecutionContractTest_BatchedTests {

}

impl SelectiveNodeExecutionContractTest_BatchedTests {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn batched_node_refetches_preserve_selection_shapes(&self) {
        let batches = vec![];
        let callers = vec![];
        todo!("translate CallExpression at Kotlin line 609").todo!("translate CallExpression at Kotlin line 669");
        assert_eq!(vec![vec![todo!("translate BinaryExpression at Kotlin line 676"), todo!("translate BinaryExpression at Kotlin line 676")], vec![todo!("translate BinaryExpression at Kotlin line 677"), todo!("translate BinaryExpression at Kotlin line 677")]], batches);
        assert_eq!(set_of(todo!("translate BinaryExpression at Kotlin line 683"), todo!("translate BinaryExpression at Kotlin line 684"), todo!("translate BinaryExpression at Kotlin line 685"), todo!("translate BinaryExpression at Kotlin line 686")), callers.to_set());
    }

    pub fn batched_node_refetch_isolates_same_id_selector_failure(&self) {
        let refetch_arguments = HashSet::new();
        todo!("translate CallExpression at Kotlin line 696").todo!("translate CallExpression at Kotlin line 742");
        assert_eq!(set_of(1, 2), refetch_arguments);
    }
}

pub struct SelectiveNodeExecutionContractTest_BatchedTests_ArbitraryTests {

}

impl SelectiveNodeExecutionContractTest_BatchedTests_ArbitraryTests {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct SelectiveNodeExecutionContractTest_SelectionSetTests {

}

impl SelectiveNodeExecutionContractTest_SelectionSetTests {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn selected_omitted_node_field_is_treated_as_covered(&self) {
        let node_calls = AtomicInteger::new();
        todo!("translate CallExpression at Kotlin line 788").todo!("translate CallExpression at Kotlin line 813");
        assert_eq!(1, node_calls.get());
    }
}

pub struct SelectiveNodeExecutionContractTest_SelectiveNodeArbTest {
    pub sdl: String,
    pub cfg: Config,
    pub seed: i64,
    pub iterations: i32,
    pub min_violation_iterations: i32,
    pub comparator: Inferred,
    pub checked_arb: CheckedArb<(Viaduct, ExecutionInput)>,
}

impl SelectiveNodeExecutionContractTest_SelectiveNodeArbTest {
    pub fn new(sdl: String, cfg: Config, seed: i64, iterations: i32, min_violation_iterations: i32) -> Self {
        Self { sdl, cfg, seed, iterations, min_violation_iterations, comparator: ViaductAndInputComparator, checked_arb: todo!("derive property at Kotlin line 840") }
    }
}

pub struct SelectiveNodeExecutionContractTest_SelectiveNodeArbTest_Companion {
    pub default_cfg: Config,
}

impl SelectiveNodeExecutionContractTest_SelectiveNodeArbTest_Companion {
    pub fn new() -> Self {
        Self { default_cfg: Config::default + (todo!("translate BinaryExpression at Kotlin line 858")) + (todo!("translate BinaryExpression at Kotlin line 859")) + (todo!("translate BinaryExpression at Kotlin line 860")) + (todo!("translate BinaryExpression at Kotlin line 861")) + (todo!("translate BinaryExpression at Kotlin line 862")) + (todo!("translate BinaryExpression at Kotlin line 863")) + (todo!("translate BinaryExpression at Kotlin line 864")) + (todo!("translate BinaryExpression at Kotlin line 865")) + (todo!("translate BinaryExpression at Kotlin line 866")) + (todo!("translate BinaryExpression at Kotlin line 867")) + (todo!("translate BinaryExpression at Kotlin line 868")) + (todo!("translate BinaryExpression at Kotlin line 869")) + (todo!("translate BinaryExpression at Kotlin line 870")) + (todo!("translate BinaryExpression at Kotlin line 871")) }
    }
}
