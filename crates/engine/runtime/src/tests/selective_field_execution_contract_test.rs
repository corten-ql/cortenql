// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/SelectiveFieldExecutionContractTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_arbitrary::checked_arb::CheckedArb;
use vd_shared_arbitrary::config::Config;
use vd_shared_arbitrary::tests::deep_arb_suite::DeepArbSuite;
use vd_shared_arbitrary::checked_arb::with_check;
use vd_shared_arbitrary::configs::BatchingResolverWeight;
use vd_shared_arbitrary::configs::CheckerErrorWeight;
use vd_shared_arbitrary::configs::CheckerExceptionWeight;
use vd_shared_arbitrary::checkers::CheckerExecutor;
use vd_shared_arbitrary::configs::CheckerExecutorFactory;
use vd_shared_arbitrary::configs::DeterministicResolveWeight;
use vd_shared_arbitrary::configs::FieldCheckerWeight;
use vd_shared_arbitrary::field_resolvers::FieldResolver;
use vd_shared_arbitrary::configs::FieldResolverExceptionWeight;
use vd_shared_arbitrary::configs::FieldResolverFactory;
use vd_shared_arbitrary::configs::NodeResolverExceptionWeight;
use vd_shared_arbitrary::configs::ResolverFieldRefWeight;
use vd_shared_arbitrary::configs::SelectedTypeBias;
use vd_shared_arbitrary::configs::SelectiveResolverWeight;
use vd_shared_arbitrary::configs::TypeCheckerWeight;
use vd_shared_arbitrary::configs::UndeclaredFieldResolverWeight;
use vd_shared_arbitrary::configs::VariablesResolverExceptionWeight;
use vd_shared_arbitrary::util_63014771::as_viaduct_schema;
use vd_shared_arbitrary::viaducts::viaduct;
use vd_shared_arbitrary::viaduct_execution_inputs::viaduct_execution_input;
use vd_engine_wiring::engine_configuration::EngineConfiguration;
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::engine_selection_set::EngineSelection;
use vd_engine_api::engine_selection_set::EngineSelectionSet;
use vd_engine_api::parent_managed_value::ParentManagedValue;
use vd_engine_api::parent_supplied_value::ParentSuppliedValue;
use vd_engine_api::resolution_policy::ResolutionPolicy;
use vd_engine_api::resolved_engine_object_data::ResolvedEngineObjectData;
use vd_engine_api::standard_resolution_value::StandardResolutionValue;
use vd_engine_api::i_viaduct_instrumentation::transform_data_fetcher_result;
use vd_engine_api::tests::feature_test::FeatureTest;
use vd_engine_api::tests::mocks::MockFieldUnbatchedResolverExecutor;
use vd_engine_api::tests::mocks::MockTenantModuleBootstrapper;
use vd_engine_api::tests::mocks::create_engine_object_data;
use vd_engine_api::tests::mocks::create_rss;
use vd_engine_api::tests::feature_test::feature_test_default;
use vd_engine_api::tests::feature_test::fetch_as;
use vd_engine_api::materialized_field_value_reader::MaterializedFieldValueReader;
use crate::tests::engine1_query_execution_contract::Engine1QueryExecutionContract;
use vd_engine_api::viaduct_data_fetching_environment::engine_execution_context;
use vd_service_api::execution_input::ExecutionInput;
use vd_service_api::graph_ql_error::GraphQLError;
use vd_service_api::viaduct::Viaduct;
use vd_service_api::error_reporter::ErrorReporter;
use vd_service_api::resolver_error_builder::ResolverErrorBuilder;

// Kotlin line 82
pub struct SelectiveFieldExecutionContractTest {
    pub selective_field_config: EngineConfiguration,
    bar_with_y: Inferred,
    mat_only_flags: Inferred,
}

impl SelectiveFieldExecutionContractTest {
    pub fn new() -> Self {
// REVIEW excluded engine selector:         Self { selective_field_config: EngineConfiguration::feature_test_default::copy(MockFlagManager::create(FlagManager::flags::enable_mat_resolution)), bar_with_y: todo!("translate CallExpression at Kotlin line 1115"), mat_only_flags: MockFlagManager::create(FlagManager::flags::enable_mat_resolution) }
    }

    pub fn selective_field_read_by_a_child_resolver_is_materialized_twice(&self) {
        let foo_resolver_calls = AtomicInteger::new();
        run_selective_field_read_by_child_resolver(foo_resolver_calls);
        assert_eq!(2, foo_resolver_calls.get());
    }

    pub fn selective_field_denied_by_its_field_checker_is_materialized_twice(&self) {
        let foo_resolver_calls = AtomicInteger::new();
        run_selective_field_denied_by_field_checker(foo_resolver_calls);
        assert_eq!(2, foo_resolver_calls.get());
    }

    pub fn selective_source_read_by_a_type_checker_is_materialized_twice(&self) {
        let foo_resolver_calls = AtomicInteger::new();
        run_type_checker_reading_selective_source(foo_resolver_calls);
        assert_eq!(2, foo_resolver_calls.get());
    }

    pub fn selective_field_read_by_its_field_checker_is_materialized_twice(&self) {
        let foo_resolver_calls = AtomicInteger::new();
        run_field_checker_reading_selective_field(foo_resolver_calls);
        assert_eq!(2, foo_resolver_calls.get());
    }

    pub fn missing_nested_rss_coverage_rematerializes_selective_source(&self) {
        let foo_calls = AtomicInteger::new();
        run_nested_rss_coverage_of_selective_source(foo_calls);
        assert_eq!(2, foo_calls.get());
    }

    pub fn later_selective_field_failures_preserve_embedder_error_classification(&self) {
        let failure = NullPointerException::new("resolver failed".to_owned());
        let calls = AtomicInteger::new();
        let reported = ConcurrentLinkedQueue::new();
        todo!("translate CallExpression at Kotlin line 144").todo!("translate CallExpression at Kotlin line 169");
        assert_same(failure, reported.single());
        assert_eq!(2, calls.get());
    }

    pub fn supplied_nested_polymorphic_values_do_not_rematerialize_a_selective_connection(&self, parent_supplied: bool) {
        let calls = AtomicInteger::new();
        let supplied_types = set_of("Content".to_owned(), "Metadata".to_owned(), "A".to_owned(), "B".to_owned());
        let reader = todo!("translate ObjectLiteralExpression at Kotlin line 199");
        let instrumentation = todo!("translate ObjectLiteralExpression at Kotlin line 211");
        todo!("translate CallExpression at Kotlin line 223").todo!("translate CallExpression at Kotlin line 281");
        assert_eq!(1, calls.get());
    }

    fn run_feature_test(&self, engine_config: EngineConfiguration, block: Inferred) {
        run_engine_feature_test(engine_config.copy(self.mat_only_flags), block);
    }
}

pub struct SelectiveFieldExecutionContractTest_BasicExecutionTests {

}

impl SelectiveFieldExecutionContractTest_BasicExecutionTests {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn field_mat_killswitch_skips_the_modern_field_ledger_while_other_fields_retain_mat(&self) {
        todo!("translate CallExpression at Kotlin line 305").todo!("translate CallExpression at Kotlin line 330");
    }

    pub fn selective_reruns_reuse_replacement_children_while_resolving_nested_data(&self) {
        let depth = 6;
        let provider_calls = AtomicInteger::new();
        let rerun_selection_sizes = ConcurrentLinkedQueue::new();
        let mut selections = "value".to_owned();
        todo!("translate CallExpression at Kotlin line 351");
        todo!("translate CallExpression at Kotlin line 353").todo!("translate CallExpression at Kotlin line 391");
        assert_eq!(2, provider_calls.get());
        assert!(rerun_selection_sizes.is_not_empty());
        rerun_selection_sizes.todo!("translate CallExpression at Kotlin line 398");
    }

    pub fn selective_resolver_materialization_rejects_data_fetcher_result(&self) {
        let foo_calls = AtomicInteger::new();
        todo!("translate CallExpression at Kotlin line 405").todo!("translate CallExpression at Kotlin line 438");
        assert_eq!(2, foo_calls.get());
    }
}

pub struct SelectiveFieldExecutionContractTest_BasicExecutionTests_ArbitraryTests {

}

impl SelectiveFieldExecutionContractTest_BasicExecutionTests_ArbitraryTests {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct SelectiveFieldExecutionContractTest_ParentFields {

}

impl SelectiveFieldExecutionContractTest_ParentFields {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct SelectiveFieldExecutionContractTest_ParentFields_ArbitraryTests {

}

impl SelectiveFieldExecutionContractTest_ParentFields_ArbitraryTests {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct SelectiveFieldExecutionContractTest_ParentManagedValueTests {

}

impl SelectiveFieldExecutionContractTest_ParentManagedValueTests {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn missing_descendant_of_a_parent_managed_selective_result_refetches_the_parent(&self) {
        assert_parent_managed_refetch();
    }

    pub fn parent_managed_refetch_crosses_a_field_with_a_suppressed_resolver(&self) {
        assert_parent_managed_refetch(false);
    }

    pub fn parent_managed_refetch_crosses_a_field_with_a_suppressed_selective_resolver(&self) {
        assert_parent_managed_refetch(true);
    }

    fn assert_parent_managed_refetch(&self, nested_resolver_selective: Option<bool>) {
        let parent_selections = ConcurrentLinkedQueue::new();
        let descendant_resolver_calls = AtomicInteger::new();
        let checker_value = AtomicReference::new();
        todo!("translate CallExpression at Kotlin line 516").todo!("translate CallExpression at Kotlin line 582");
    }

    pub fn missing_selections_beyond_a_standard_boundary_do_not_refetch_the_parent(&self) {
        let parent_calls = AtomicInteger::new();
        let checker_value = AtomicReference::new();
        todo!("translate CallExpression at Kotlin line 598").todo!("translate CallExpression at Kotlin line 637");
        assert_eq!(1, parent_calls.get());
        assert_eq!("child-missing".to_owned(), checker_value.get());
    }
}

pub struct SelectiveFieldExecutionContractTest_ParentSuppliedValueTests {

}

impl SelectiveFieldExecutionContractTest_ParentSuppliedValueTests {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn missing_descendant_of_a_parent_supplied_result_refetches_the_parent_across_resolvers_it_supplies(&self) {
        assert_parent_supplied_refetch(false);
    }

    pub fn parent_supplied_refetch_crosses_a_supplied_field_with_a_selective_resolver(&self) {
        assert_parent_supplied_refetch(true);
    }

    fn assert_parent_supplied_refetch(&self, nested_resolver_selective: bool) {
        let parent_selections = ConcurrentLinkedQueue::new();
        let supplied_resolver_calls = AtomicInteger::new();
        let checker_value = AtomicReference::new();
        todo!("translate CallExpression at Kotlin line 664").todo!("translate CallExpression at Kotlin line 721");
    }
}

pub struct SelectiveFieldExecutionContractTest_CoverageTests {

}

impl SelectiveFieldExecutionContractTest_CoverageTests {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn configured_reader_supplies_returned_coverage_and_path_reads(&self) {
        let foo_calls = AtomicInteger::new();
        todo!("translate CallExpression at Kotlin line 739").todo!("translate CallExpression at Kotlin line 767");
        assert_eq!(1, foo_calls.get());
    }
}

pub struct SelectiveFieldExecutionContractTest_RecursiveTests {

}

impl SelectiveFieldExecutionContractTest_RecursiveTests {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct SelectiveFieldExecutionContractTest_RecursiveTests_ArbitraryTests {

}

impl SelectiveFieldExecutionContractTest_RecursiveTests_ArbitraryTests {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct SelectiveFieldExecutionContractTest_ListTests {

}

impl SelectiveFieldExecutionContractTest_ListTests {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct SelectiveFieldExecutionContractTest_ListTests_ArbitraryTests {

}

impl SelectiveFieldExecutionContractTest_ListTests_ArbitraryTests {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct SelectiveFieldExecutionContractTest_AbstractTypeTests {

}

impl SelectiveFieldExecutionContractTest_AbstractTypeTests {
    pub fn new() -> Self {
        Self {  }
    }
}

pub trait SelectiveFieldExecutionContractTest_AbstractTypeTests_ArbitraryTests {

}

pub struct SelectiveFieldExecutionContractTest_VariablesTests {

}

impl SelectiveFieldExecutionContractTest_VariablesTests {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn field_ast_arguments_resolve_with_mat_enabled(&self) {
        assert_field_ast_arguments(true);
    }

    pub fn field_ast_arguments_resolve_with_mat_disabled(&self) {
        assert_field_ast_arguments(false);
    }

    fn assert_field_ast_arguments(&self, mat_enabled: bool) {
        let instrumentation = RecordingInstrumentation::new();
        let expected_id = "listing-1".to_owned();
        todo!("translate CallExpression at Kotlin line 837").todo!("translate CallExpression at Kotlin line 865");
        let environments = instrumentation.data_fetching_environments.todo!("translate CallExpression at Kotlin line 881");
        assert_eq!(if mat_enabled { 2 } else { 1 }, environments.len());
        environments.todo!("translate CallExpression at Kotlin line 885");
    }

    pub fn selective_field_inputs_survive_rematerialization(&self) {
        let mut initial_request_context: Option<KotlinAny> = None;
        todo!("translate CallExpression at Kotlin line 906").todo!("translate CallExpression at Kotlin line 949");
    }
}

pub struct SelectiveFieldExecutionContractTest_VariablesTests_ArbitraryTests {

}

impl SelectiveFieldExecutionContractTest_VariablesTests_ArbitraryTests {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct SelectiveFieldExecutionContractTest_BatchedTests {

}

impl SelectiveFieldExecutionContractTest_BatchedTests {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct SelectiveFieldExecutionContractTest_BatchedTests_ArbitraryTests {

}

impl SelectiveFieldExecutionContractTest_BatchedTests_ArbitraryTests {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct SelectiveFieldExecutionContractTest_CheckerTests {

}

impl SelectiveFieldExecutionContractTest_CheckerTests {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct SelectiveFieldExecutionContractTest_CheckerTests_ArbitraryTests {

}

impl SelectiveFieldExecutionContractTest_CheckerTests_ArbitraryTests {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct SelectiveFieldExecutionContractTest_SelectionSetTests {

}

impl SelectiveFieldExecutionContractTest_SelectionSetTests {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn materialization_output_selections_preserve_path_specific_concrete_ownership(&self) {
        let mut materialization_selections: Option<EngineSelectionSet> = None;
        todo!("translate CallExpression at Kotlin line 1004").todo!("translate CallExpression at Kotlin line 1062");
        let selections = check_not_null(materialization_selections);
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 1071"), todo!("translate BinaryExpression at Kotlin line 1072")), map_of(todo!("translate BinaryExpression at Kotlin line 1075"), todo!("translate BinaryExpression at Kotlin line 1079")));
    }

    pub fn resolver_hydrates_unselected_fields_outside_its_output_selection_set(&self) {
        todo!("translate CallExpression at Kotlin line 1089").todo!("translate CallExpression at Kotlin line 1108");
    }
}

pub struct SelectiveFieldExecutionContractTest_SelectiveFieldArbTest {
    pub sdl: String,
    pub cfg: Config,
    pub seed: i64,
    pub iterations: i32,
    pub comparator: Inferred,
    pub checked_arb: CheckedArb<(Viaduct, ExecutionInput)>,
}

impl SelectiveFieldExecutionContractTest_SelectiveFieldArbTest {
    pub fn new(sdl: String, cfg: Config, seed: i64, iterations: i32) -> Self {
        Self { sdl, cfg, seed, iterations, comparator: ViaductAndInputComparator, checked_arb: todo!("derive property at Kotlin line 1147") }
    }
}

pub struct SelectiveFieldExecutionContractTest_SelectiveFieldArbTest_Companion {
    pub default_cfg: Config,
}

impl SelectiveFieldExecutionContractTest_SelectiveFieldArbTest_Companion {
    pub fn new() -> Self {
        Self { default_cfg: Config::default + (todo!("translate BinaryExpression at Kotlin line 1165")) + (todo!("translate BinaryExpression at Kotlin line 1166")) + (todo!("translate BinaryExpression at Kotlin line 1167")) + (todo!("translate BinaryExpression at Kotlin line 1171")) + (todo!("translate BinaryExpression at Kotlin line 1172")) + (todo!("translate BinaryExpression at Kotlin line 1173")) + (todo!("translate BinaryExpression at Kotlin line 1174")) + (todo!("translate BinaryExpression at Kotlin line 1175")) + (todo!("translate BinaryExpression at Kotlin line 1176")) + (todo!("translate BinaryExpression at Kotlin line 1177")) + (todo!("translate BinaryExpression at Kotlin line 1178")) + (todo!("translate BinaryExpression at Kotlin line 1179")) + (todo!("translate BinaryExpression at Kotlin line 1180")) + (todo!("translate BinaryExpression at Kotlin line 1181")) }
    }
}
