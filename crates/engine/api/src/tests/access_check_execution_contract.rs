// Draft only. Source core/engine/api/src/testFixtures/kotlin/viaduct/engine/runtime/execution/AccessCheckExecutionContract.kt
use std::collections::{HashMap, HashSet};
use vd_engine_wiring::engine_configuration::EngineConfiguration;
use crate::engine_object_data::EngineObjectData;
use crate::variables_resolver::FromFieldVariablesResolver;
use crate::tests::engine_test_module::EngineTestModule;
use crate::tests::mocks::MockCheckerExecutor;
use crate::tests::mocks::MockTenantModuleBootstrapper;
use crate::tests::mock_tenant_module_dsl::MockTenantModuleDSL;
use crate::tests::mocks::MockVariablesResolver;
use crate::tests::mocks::create_engine_object_data;
use crate::tests::mocks::create_rss;
use crate::tests::mocks::create_schema_with_wiring;
use crate::tests::feature_test::feature_test_default;
use crate::tests::resolver_test_dsl::from_dsl;
use crate::query_plan_execution_condition::QueryPlanExecutionCondition;
use vd_service_api::error_builder::ErrorBuilder;
use vd_service_api::error_reporter::ErrorReporter;
use vd_service_api::resolver_error_builder::ResolverErrorBuilder;

// Kotlin line 34
pub trait AccessCheckExecutionContract {
    fn schema_sdl(&self) -> Inferred { "extend type Query { boo: Boo } type Boo { value: Int }".to_owned() }
    fn checker_object_selections_resolve_interface_fields_on_the_concrete_type(&self) {
        assert_checker_interface_selections(false);
    }
    fn checker_query_selections_resolve_interface_fields_on_query(&self) {
        assert_checker_interface_selections(true);
    }
    fn checker_object_selections_discard_variables_from_pruned_branches(&self) {
        assert_checker_interface_selections(false, CheckerInterfaceVariables::pruned);
    }
    fn checker_query_selections_discard_variables_from_pruned_branches(&self) {
        assert_checker_interface_selections(true, CheckerInterfaceVariables::pruned);
    }
    fn checker_object_selections_retain_only_surviving_provider_variables(&self) {
        assert_checker_interface_selections(false, CheckerInterfaceVariables::provider);
    }
    fn checker_query_selections_retain_only_surviving_provider_variables(&self) {
        assert_checker_interface_selections(true, CheckerInterfaceVariables::provider);
    }
    fn checker_object_selections_omit_independent_providers_from_pruned_branches(&self) {
        assert_checker_interface_selections(false, CheckerInterfaceVariables::independent);
    }
    fn checker_query_selections_omit_independent_providers_from_pruned_branches(&self) {
        assert_checker_interface_selections(true, CheckerInterfaceVariables::independent);
    }
    fn checker_object_selections_retain_field_variable_dependencies_after_pruning(&self) {
        assert_checker_interface_selections(false, CheckerInterfaceVariables::field);
    }
    fn checker_query_selections_retain_field_variable_dependencies_after_pruning(&self) {
        assert_checker_interface_selections(true, CheckerInterfaceVariables::field);
    }
    fn checker_skips_callbacks_used_only_by_statically_excluded_selections(&self, root_type: String, exclusion_location: String, directive: String, shared_callback: bool) {
        let schema = create_schema_with_wiring(todo!("translate StringTemplateExpression at Kotlin line 113").trim_indent());
        let ignored = format!("ignored: policy(prefix: \{})", unused);
        let excluded_selection = todo!("translate WhenExpression at Kotlin line 120");
        let selections = todo!("translate StringTemplateExpression at Kotlin line 126").trim_indent();
        let provider_values = if shared_callback { map_of(todo!("translate BinaryExpression at Kotlin line 135"), todo!("translate BinaryExpression at Kotlin line 135")) } else { map_of(todo!("translate BinaryExpression at Kotlin line 135")) };
        let active_provider = todo!("translate CallExpression at Kotlin line 136");
        let required = create_rss(root_type, selections, todo!("translate CallExpression at Kotlin line 140"), true);
        let checker_inputs = ConcurrentLinkedQueue::new();
        let checker = todo!("translate CallExpression at Kotlin line 147");
        let resolvers = todo!("translate CallExpression at Kotlin line 148");
        let module = EngineTestModule::new(schema, resolvers.field_resolver_executors, map_of(todo!("translate BinaryExpression at Kotlin line 163")), map_of(todo!("translate BinaryExpression at Kotlin line 164")));
        module.todo!("translate CallExpression at Kotlin line 167");
    }
    fn checker_reads_conditionally_excluded_required_selections_as_null(&self, checker_kind: String, directive: String, condition: String) {
        let reads = checker_reads_of_kept_and_guarded(checker_kind, format!("kept guarded @{}(if: {})", directive, condition), (directive == "skip".to_owned()).todo!("translate CallExpression at Kotlin line 200"));
        assert_eq!(vec!["kept".to_owned(), None], reads);
    }
    fn checker_reads_a_required_selection_that_is_statically_excluded_in_one_occurrence_and_included_in_another(&self, checker_kind: String, directive: String) {
        let reads = checker_reads_of_kept_and_guarded(checker_kind, format!("kept guarded {} ... on Item { guarded }", directive));
        assert_eq!(vec!["kept".to_owned(), "guarded".to_owned()], reads);
    }
    fn checker_cannot_read_a_required_selection_that_is_statically_excluded_only_on_another_concrete_type(&self, directive: String) {
        let reads = ConcurrentLinkedQueue::new();
        todo!("translate CallExpression at Kotlin line 229").assert_gate_and_checked_resolve();
        let read = reads.single();
        assert!(todo!("translate SafeQualifiedExpression at Kotlin line 242").or_empty().contains("guarded".to_owned()), read.to_string());
    }
    fn checker_reads_of_kept_and_guarded(&self, checker_kind: String, item_selections: String, flag: Option<bool>) -> Vec<Option<String>> {
        todo!("translate DestructuringDeclaration at Kotlin line 250");
        let vars = todo!("translate SafeQualifiedExpression at Kotlin line 255").or_empty();
        let checker = todo!("translate StringTemplateExpression at Kotlin line 256");
        let reads = CopyOnWriteArrayList::new();
        kept_and_guarded_module(checker.todo!("translate CallExpression at Kotlin line 259").or_empty(), checker.todo!("translate CallExpression at Kotlin line 260").or_empty(), checker.todo!("translate CallExpression at Kotlin line 261").or_empty(), map_of(todo!("translate BinaryExpression at Kotlin line 262"))).assert_gate_and_checked_resolve();
        return reads.to_list();
    }
    fn kept_and_guarded_module(&self, gate_checker: String, item_checker: String, checked_checker: String, script_bindings: HashMap<String, Option<KotlinAny>>, native_executors: Inferred) -> EngineTestModule { EngineTestModule::from_dsl(todo!("translate StringTemplateExpression at Kotlin line 275").trim_indent(), script_bindings, native_executors) }
    fn assert_gate_and_checked_resolve(&self) {
        todo!("translate CallExpression at Kotlin line 294");
    }
    fn checker_skips_disabled_rss_callbacks_while_retaining_callbacks_needed_by_enabled_inputs(&self, root_type: String, shared_callback: bool, directive_variable: bool) {
        let schema = create_schema_with_wiring(todo!("translate StringTemplateExpression at Kotlin line 319").trim_indent());
        let callback_calls = ConcurrentLinkedQueue::new();
        let active_values = if shared_callback {
            map_of(todo!("translate BinaryExpression at Kotlin line 326"), todo!("translate BinaryExpression at Kotlin line 326"));
        } else {
            map_of(todo!("translate BinaryExpression at Kotlin line 328"));
        };
        let active_callback = todo!("translate CallExpression at Kotlin line 330");
        let disabled_callback = if shared_callback {
            active_callback;
        } else {
            todo!("translate CallExpression at Kotlin line 337");
        };
        let required = map_of(todo!("translate BinaryExpression at Kotlin line 340"), todo!("translate BinaryExpression at Kotlin line 346"));
        let resolvers = todo!("translate CallExpression at Kotlin line 354");
        todo!("translate NamedFunction at Kotlin line 367");
        let enabled_only_calls = execute(false);
        assert!(enabled_only_calls > 0);
        assert_eq!(enabled_only_calls, execute(true), "A disabled RSS must not add callback invocations".to_owned());
    }
    fn disabled_checker_rss_skips_its_field_dependencies_and_their_callbacks(&self, root_type: String) {
        let schema = create_schema_with_wiring(todo!("translate StringTemplateExpression at Kotlin line 399").trim_indent());
        let seed_provider = todo!("translate CallExpression at Kotlin line 404");
        let dependency = create_rss(root_type, format!("prefixSeed(value: \{})", seed), vec![seed_provider], true, todo!("translate CallExpression at Kotlin line 410"));
        let required = create_rss(root_type, format!("prefixSeed(value: \{}) policy(prefix: \{})", seed, prefix), vec![seed_provider, FromFieldVariablesResolver::new("prefix".to_owned(), vec!["prefixSeed".to_owned()], dependency)], true, todo!("translate CallExpression at Kotlin line 417"));
        let checker_inputs = ConcurrentLinkedQueue::new();
        let checker = todo!("translate CallExpression at Kotlin line 420");
        let resolvers = todo!("translate CallExpression at Kotlin line 421");
        let module = EngineTestModule::new(schema, resolvers.field_resolver_executors, map_of(todo!("translate BinaryExpression at Kotlin line 433")));
        module.todo!("translate CallExpression at Kotlin line 436");
    }
    fn assert_checker_interface_selections(&self, query_root: bool, variables: CheckerInterfaceVariables) {
        let schema = create_schema_with_wiring(todo!("translate StringTemplateExpression at Kotlin line 452").trim_indent());
        let root_type = if query_root { "Query".to_owned() } else { "Item".to_owned() };
        let owner_arguments = ConcurrentLinkedQueue::new();
        let seed_arguments = ConcurrentLinkedQueue::new();
        let checker_inputs = ConcurrentLinkedQueue::new();
        let provider_values = todo!("translate WhenExpression at Kotlin line 464");
        let provider = todo!("translate SafeQualifiedExpression at Kotlin line 470");
        let variable_providers = todo!("translate CallExpression at Kotlin line 473");
        let prefix = todo!("translate WhenExpression at Kotlin line 489");
        let other_condition = if variables == CheckerInterfaceVariables::none { "".to_owned() } else { format!("@include(if: \{})", only_other) };
        let seed_selection = if variables == CheckerInterfaceVariables::field { format!("prefixSeed(suffix: \{})", seed) } else { "".to_owned() };
        let selections = todo!("translate StringTemplateExpression at Kotlin line 495").trim_indent();
        let checker = todo!("translate CallExpression at Kotlin line 503");
        let resolvers = todo!("translate CallExpression at Kotlin line 506");
        let module = EngineTestModule::new(schema, resolvers.field_resolver_executors, map_of(todo!("translate BinaryExpression at Kotlin line 532")), map_of(todo!("translate BinaryExpression at Kotlin line 533")));
        module.todo!("translate CallExpression at Kotlin line 536");
    }
    fn execute(&self, behavior: CheckerBehavior) -> ExecutionOutcome {
        let schema = create_schema_with_wiring(self.schema_sdl);
        let boo_type = schema.schema.get_object_type("Boo".to_owned());
        let mut parent_checker_called = false;
        let mut child_checker_called = false;
        let module = todo!("translate CallExpression at Kotlin line 566");
        return ExecutionOutcome::new(execute_query(module, "{ boo { value } }".to_owned()), parent_checker_called, child_checker_called);
    }
    fn field_executes_without_checkers(&self) {
        let outcome = execute(CheckerBehavior::none);
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 595")), outcome.result.to_specification()["data".to_owned()]);
        assert!(outcome.result.errors.is_empty());
        assert_false(outcome.parent_checker_called);
        assert_false(outcome.child_checker_called);
    }
    fn parent_and_child_checkers_execute(&self) {
        let outcome = execute(CheckerBehavior::allow_both);
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 604")), outcome.result.to_specification()["data".to_owned()]);
        assert!(outcome.result.errors.is_empty());
        assert!(outcome.parent_checker_called);
        assert!(outcome.child_checker_called);
    }
    fn parent_checker_denial_nulls_parent_field(&self) {
        let outcome = execute(CheckerBehavior::deny_parent);
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 613")), outcome.result.to_specification()["data".to_owned()]);
        assert_eq!(1, outcome.result.errors.len());
        assert_eq!(vec!["boo".to_owned()], outcome.result.errors.single().path);
        assert!(outcome.result.errors.single().message.contains("permission denied".to_owned()));
    }
    fn child_checker_denial_nulls_child_field(&self) {
        let outcome = execute(CheckerBehavior::deny_child);
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 622")), outcome.result.to_specification()["data".to_owned()]);
        assert_eq!(1, outcome.result.errors.len());
        assert_eq!(vec!["boo".to_owned(), "value".to_owned()], outcome.result.errors.single().path);
        assert!(outcome.result.errors.single().message.contains("permission denied".to_owned()));
    }
    fn async_field_throws_checker_throws(&self) {
        todo!("translate CallExpression at Kotlin line 669");
    }
    fn sync_field_throws_checker_throws(&self) {
        todo!("translate CallExpression at Kotlin line 693");
    }
    fn object_value_fragment_field_field_and_checker_successful(&self) {
        todo!("translate CallExpression at Kotlin line 734");
    }
    fn object_value_fragment_field_field_successful_checker_throws(&self) {
        todo!("translate CallExpression at Kotlin line 760");
    }
    fn object_value_fragment_field_field_successful_checker_returns_denial_with_message(&self) {
        todo!("translate CallExpression at Kotlin line 782");
    }
    fn object_value_fragment_field_field_throws_checker_throws(&self) {
        todo!("translate CallExpression at Kotlin line 804");
    }
    fn object_value_fragment_field_field_throws_checker_successful(&self) {
        todo!("translate CallExpression at Kotlin line 837");
    }
    fn checker_with_rss_access_checks_skipped(&self) {
        todo!("translate CallExpression at Kotlin line 869");
    }
    fn mutation_field_with_checker(&self) {
        let mut mutation_resolver_ran = false;
        todo!("translate CallExpression at Kotlin line 921");
        assert_false(mutation_resolver_ran);
    }
    fn field_and_type_checks_fail(&self) {
        todo!("translate CallExpression at Kotlin line 949");
    }
    fn field_check_succeeds_type_check_fails(&self) {
        todo!("translate CallExpression at Kotlin line 980");
    }
    fn field_check_succeeds_type_check_succeeds(&self) {
        todo!("translate CallExpression at Kotlin line 1008");
    }
    fn no_field_check_type_check_fails(&self) {
        todo!("translate CallExpression at Kotlin line 1036");
    }
    fn no_field_check_type_check_fails_on_non_null_field(&self) {
        todo!("translate CallExpression at Kotlin line 1064");
    }
    fn type_check_fail_on_interface_field(&self) {
        todo!("translate CallExpression at Kotlin line 1092");
    }
    fn type_check_succeed_on_interface_field(&self) {
        todo!("translate CallExpression at Kotlin line 1121");
    }
    fn type_check_with_rss(&self) {
        todo!("translate CallExpression at Kotlin line 1148");
    }
    fn type_check_with_rss_access_checks_skipped(&self) {
        todo!("translate CallExpression at Kotlin line 1189");
    }
    fn type_checks_with_rss_for_list_of_objects_fail_one_of_them(&self) {
        todo!("translate CallExpression at Kotlin line 1231");
    }
    fn type_checks_with_rss_for_list_of_objects_all_succeed(&self) {
        todo!("translate CallExpression at Kotlin line 1288");
    }
    fn type_checks_with_rss_for_list_of_polymorphic_objects_fail_one_of_them(&self) {
        todo!("translate CallExpression at Kotlin line 1342");
    }
    fn field_checker_with_query_selections(&self) {
        todo!("translate CallExpression at Kotlin line 1416");
    }
    fn type_checker_with_query_selections(&self) {
        todo!("translate CallExpression at Kotlin line 1445");
    }
    fn checker_eod_variables_are_coerced(&self) {
        let plus_many_value = AtomicReference::new();
        todo!("translate CallExpression at Kotlin line 1482");
    }
    fn type_checker_child_plan_variables_are_coerced(&self) {
        let plus_many_value = AtomicReference::new();
        todo!("translate CallExpression at Kotlin line 1514");
    }
    fn field_access_check_errors_are_handled(&self) {
        let mut reported: bool = false;
        let engine_config = todo!("translate CallExpression at Kotlin line 1552");
        todo!("translate CallExpression at Kotlin line 1555");
    }
    fn list_item_access_check_errors_are_handled(&self) {
        let mut reported: bool = false;
        let engine_config = todo!("translate CallExpression at Kotlin line 1580");
        todo!("translate CallExpression at Kotlin line 1583");
    }
    fn type_checker_rss_variable_resolver_can_fetch_from_current_object(&self) {
        todo!("translate CallExpression at Kotlin line 1628");
    }
    fn engine_config_with_handler(&self, reporter: Box<dyn Fn(KotlinError) -> ()>) -> EngineConfiguration {
        let error_reporter = todo!("translate CallExpression at Kotlin line 1679");
        let error_builder = todo!("translate CallExpression at Kotlin line 1682");
        return EngineConfiguration::feature_test_default::copy(ViaductDataFetcherExceptionHandler::new(error_reporter, error_builder));
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AccessCheckExecutionContract_CheckerInterfaceVariables {
    NONE,
    PRUNED,
    PROVIDER,
    INDEPENDENT,
    FIELD
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AccessCheckExecutionContract_CheckerBehavior {
    NONE,
    ALLOW_BOTH,
    DENY_PARENT,
    DENY_CHILD
}

#[derive(Debug, Clone, PartialEq)]
pub struct AccessCheckExecutionContract_ExecutionOutcome {
    pub result: ExecutionResult,
    pub parent_checker_called: bool,
    pub child_checker_called: bool,
}

impl AccessCheckExecutionContract_ExecutionOutcome {
    pub fn new(result: ExecutionResult, parent_checker_called: bool, child_checker_called: bool) -> Self {
        Self { result, parent_checker_called, child_checker_called }
    }
}

pub struct AccessCheckExecutionContract_Companion {
    pub sdl: String,
    schema: Inferred,
    boo_type: Inferred,
    baz_type: Inferred,
    bar_type: Inferred,
}

impl AccessCheckExecutionContract_Companion {
    pub fn new() -> Self {
        Self { sdl: todo!("translate StringTemplateExpression at Kotlin line 629").trim_indent(), schema: create_schema_with_wiring(self.sdl), boo_type: self.schema.schema.get_object_type("Boo".to_owned()), baz_type: self.schema.schema.get_object_type("Baz".to_owned()), bar_type: self.schema.schema.get_object_type("Bar".to_owned()) }
    }
}
