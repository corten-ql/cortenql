// Draft only. Source core/engine/api/src/testFixtures/kotlin/viaduct/engine/runtime/execution/OperationValidationContract.kt
use std::collections::{HashMap, HashSet};
use crate::engine::Engine;
use crate::engine_schema::EngineSchema;
use crate::execution_input::ExecutionInput;
use crate::incremental_execution_result::IncrementalExecutionResult;
use crate::tests::engine_test_module::EngineTestModule;
use crate::tests::mocks::create_engine_object_data;
use vd_shared_graphql::scoped_schema_builder::SchemaScopingMode;
use vd_shared_graphql::scoped_schema_builder::SchemaView;
use vd_shared_graphql::scoped_schema_builder::ScopedSchemaBuilder;

// Kotlin line 28
pub trait OperationValidationContract {
    fn run_subscription_test(&self, module: EngineTestModule, block: Box<dyn Fn(Engine) -> ()>);
    fn operation_validation_module(&self) -> Inferred { todo!("translate CallExpression at Kotlin line 35") }
    fn valid_full_schema_query(&self) {
        operation_validation_module().todo!("translate CallExpression at Kotlin line 54");
    }
    fn full_schema_accepts_internal_bypass_policy_check_directive(&self) {
        operation_validation_module().todo!("translate CallExpression at Kotlin line 62");
    }
    fn client_fragments_accept_repeatable_metadata_on_definitions(&self) {
        todo!("translate CallExpression at Kotlin line 70").todo!("translate CallExpression at Kotlin line 77");
    }
    fn client_fragments_reject_conditional_directives_on_definitions(&self, directive: String, fragment_name: String) {
        let resolver_calls = AtomicInteger::new();
        todo!("translate CallExpression at Kotlin line 100").todo!("translate CallExpression at Kotlin line 109");
    }
    fn invalid_full_schema_query(&self) {
        operation_validation_module().todo!("translate CallExpression at Kotlin line 127");
    }
    fn invalid_scoped_schema_query(&self) {
        let bootstrapper = operation_validation_module();
        let public_schema = EngineSchema::new(ScopedSchemaBuilder::new(bootstrapper.full_schema.schema, vec![], SchemaScopingMode::ScopeAware::new(set_of("public".to_owned(), "private".to_owned())))::build(SchemaView::Scoped::new(set_of("public".to_owned())))::filtered);
        bootstrapper.todo!("translate CallExpression at Kotlin line 145");
    }
    fn scoped_schema_rejects_internal_bypass_policy_check_directive(&self) {
        let bootstrapper = operation_validation_module();
        let public_schema = EngineSchema::new(ScopedSchemaBuilder::new(bootstrapper.full_schema.schema, vec![], SchemaScopingMode::ScopeAware::new(set_of("public".to_owned(), "private".to_owned())))::build(SchemaView::Scoped::new(set_of("public".to_owned())))::filtered);
        bootstrapper.todo!("translate CallExpression at Kotlin line 163");
    }
    fn internal_scoped_schema_accepts_bypass_policy_check_directive(&self) {
        let bootstrapper = operation_validation_module();
        let internal_schema = EngineSchema::new(ScopedSchemaBuilder::new(bootstrapper.full_schema.schema, vec![], SchemaScopingMode::ScopeAware::new(set_of("public".to_owned(), "private".to_owned())))::build_scoped_full(set_of("public".to_owned()))::filtered);
        bootstrapper.todo!("translate CallExpression at Kotlin line 181");
    }
    fn defer_accepts_omitted_null_empty_and_nonempty_string_labels(&self, kind: String) {
        label_validation_module().todo!("translate CallExpression at Kotlin line 190");
    }
    fn defer_rejects_variable_labels_even_with_a_string_default(&self, kind: String) {
        assert_label_validation_error(todo!("translate StringTemplateExpression at Kotlin line 204"), "static string".to_owned());
    }
    fn defer_rejects_non_string_label_literals(&self, kind: String, label: String) {
        assert_label_validation_error(todo!("translate StringTemplateExpression at Kotlin line 216"), "static string".to_owned(), 2);
    }
    fn duplicate_defer_labels_are_rejected_and_identify_both_directives(&self, first_kind: String, second_kind: String) {
        let first = label_selection(first_kind, "(label: \"same\")".to_owned());
        let second = label_selection(second_kind, "(label: \"same\")".to_owned());
        let fragment = label_fragment(if first_kind == "fragment".to_owned() || second_kind == "fragment".to_owned() { "fragment".to_owned() } else { "inline".to_owned() });
        let error = assert_label_validation_error(todo!("translate StringTemplateExpression at Kotlin line 232").trim_indent(), "unique".to_owned());
        assert_eq!(vec![SourceLocation::new(3, first.index_of('@') + 9), SourceLocation::new(4, second.index_of('@') + 9)], error.locations);
    }
    fn duplicate_label_locations_follow_document_order_across_nested_selections(&self) {
        let first = "... @defer { ... @defer(label: \"same\") { value } }".to_owned();
        let second = "... @defer(label: \"same\") { value }".to_owned();
        let error = assert_label_validation_error(todo!("translate StringTemplateExpression at Kotlin line 254").trim_indent(), "unique".to_owned());
        assert_eq!(vec![SourceLocation::new(3, first.last_index_of('@') + 9), SourceLocation::new(4, second.index_of('@') + 9)], error.locations);
    }
    fn defer_rejects_duplicate_labels_across_operations_even_when_a_directive_is_disabled(&self) {
        assert_label_validation_error(todo!("translate StringTemplateExpression at Kotlin line 273").trim_indent(), "unique".to_owned());
    }
    fn duplicate_defer_labels_are_still_rejected_when_another_field_fails_validation(&self) {
        let calls = AtomicInteger::new();
        let result = execute_query(todo!("translate CallExpression at Kotlin line 285"), todo!("translate StringTemplateExpression at Kotlin line 286").trim_indent());
        assert_eq!(2, result.errors.len(), result.errors.to_string());
        assert!(result.errors.todo!("translate CallExpression at Kotlin line 298"), result.errors.to_string());
        assert!(result.errors.todo!("translate CallExpression at Kotlin line 299"), result.errors.to_string());
        assert_eq!(0, calls.get(), "Validation errors must not execute resolvers".to_owned());
    }
    fn syntax_errors_are_preserved_when_the_document_cannot_be_parsed(&self) {
        let result = execute_query(label_validation_module(), "{ item {".to_owned());
        assert_eq!(1, result.errors.len(), result.errors.to_string());
        assert_eq!(ErrorType::invalid_syntax::to_string(), result.errors.single().error_type.to_string());
    }
    fn spreading_a_fragment_twice_does_not_duplicate_defer_labels_declared_inside_its_definition(&self) {
        label_validation_module().todo!("translate CallExpression at Kotlin line 313");
    }
    fn defer_allows_distinct_labels_mixed_with_multiple_unlabeled_uses(&self) {
        label_validation_module().todo!("translate CallExpression at Kotlin line 327");
    }
    fn mutation_and_subscription_roots_reject_defer_on_inline_fragments_and_fragment_spreads(&self, operation: String) {
        let root_type = operation.todo!("translate CallExpression at Kotlin line 346");
        todo!("translate ForExpression at Kotlin line 347");
    }
    fn disabling_defer_or_excluding_its_selection_does_not_allow_defer_at_an_operation_root(&self, operation: String) {
        let root_type = operation.todo!("translate CallExpression at Kotlin line 360");
        todo!("translate ForExpression at Kotlin line 361");
    }
    fn defer_on_either_occurrence_of_a_repeated_root_fragment_spread_is_rejected(&self, operation: String, deferred_first: bool) {
        let root_type = operation.todo!("translate CallExpression at Kotlin line 377");
        let deferred = "...Root @defer(if: false)".to_owned();
        let direct = if deferred_first { format!("{} ...Root", deferred) } else { format!("...Root {}", deferred) };
        let indirect = if deferred_first { format!("{} ...Outer", deferred) } else { format!("...Outer {}", deferred) };
        todo!("translate ForExpression at Kotlin line 381");
    }
    fn a_shared_root_fragment_is_validated_separately_for_each_operation(&self, operation: String) {
        let root_type = operation.todo!("translate CallExpression at Kotlin line 392");
        assert_root_validation_errors(format!("{} First { ...Root } {} Second { ...Root } fragment Root on {} { ... @defer { item { value } } }", operation, operation, root_type), operation, 2);
    }
    fn using_a_fragment_in_a_query_does_not_hide_its_invalid_defer_in_another_operation(&self, operation: String) {
        assert_root_validation_errors(format!("query Read { ...Root } {} Write { ...Root } fragment Root on IncrementalRoot { ... @defer { item { value } } }", operation), operation);
    }
    fn query_roots_allow_defer_on_inline_fragments_and_fragment_spreads(&self) {
        root_validation_module("mutation".to_owned()).todo!("translate CallExpression at Kotlin line 411");
    }
    fn mutation_fields_allow_defer_in_nested_selections_including_through_root_fragments(&self) {
        root_validation_module("mutation".to_owned()).todo!("translate CallExpression at Kotlin line 423");
    }
    fn root_defer_restrictions_also_apply_when_the_schema_uses_custom_root_type_names(&self, operation: String) {
        todo!("translate ForExpression at Kotlin line 437");
    }
    fn subscriptions_reject_defer_without_an_if_condition_or_with_if_true(&self, kind: String) {
        todo!("translate ForExpression at Kotlin line 448");
    }
    fn subscription_validation_follows_nested_fragments_also_used_by_a_query(&self) {
        let query = todo!("translate StringTemplateExpression at Kotlin line 457").trim_indent();
        let lines = query.lines();
        todo!("translate CallExpression at Kotlin line 464");
    }
    fn an_excluded_fragment_spread_does_not_hide_an_invalid_included_use(&self, directive: String, excluded: bool) {
        assert_subscription_validation_error(todo!("translate StringTemplateExpression at Kotlin line 483").trim_indent());
    }
    fn conditions_that_always_include_a_selection_do_not_allow_unconditional_subscription_defer(&self, directive: String, included: bool) {
        todo!("translate ForExpression at Kotlin line 496");
    }
    fn subscriptions_allow_disabled_defer_and_selections_excluded_by_literal_conditions(&self, kind: String) {
        subscription_validation_module().todo!("translate CallExpression at Kotlin line 507");
    }
    fn subscription_defer_is_evaluated_separately_for_each_execution(&self, kind: String) {
        subscription_validation_module().todo!("translate CallExpression at Kotlin line 527");
    }
    fn subscription_defer_uses_the_variable_default_when_no_value_is_supplied(&self, enabled: bool) {
        subscription_validation_module().todo!("translate CallExpression at Kotlin line 543");
    }
    fn variable_conditions_allow_validation_but_report_enabled_defer_when_the_selection_is_included(&self, directive: String, excluded: bool) {
        subscription_validation_module().todo!("translate CallExpression at Kotlin line 561");
    }
    fn an_enclosing_field_condition_suppresses_defer_errors_only_when_the_field_is_excluded(&self, directive: String, excluded: bool) {
        subscription_validation_module().todo!("translate CallExpression at Kotlin line 583");
    }
    fn an_earlier_plain_spread_cannot_hide_an_enabled_subscription_defer_on_a_later_spread(&self) {
        subscription_validation_module().todo!("translate CallExpression at Kotlin line 603");
    }
    fn null_subscription_fields_do_not_execute_their_deferred_selections(&self) {
        subscription_validation_module().todo!("translate CallExpression at Kotlin line 621");
    }
    fn subscription_defer_is_checked_only_for_fragments_matching_the_actual_object_type(&self, type_condition: String, matches: bool) {
        subscription_validation_module().todo!("translate CallExpression at Kotlin line 633");
    }
    fn enabled_subscription_defer_follows_non_null_field_error_propagation(&self) {
        subscription_validation_module().todo!("translate CallExpression at Kotlin line 655");
    }
    fn enabled_subscription_defer_returns_a_field_error_including_when_parent_fields_are_merged(&self, kind: String) {
        todo!("translate ForExpression at Kotlin line 664");
    }
    fn subscription_defer_errors_use_response_aliases_and_preserve_sibling_fields(&self) {
        subscription_validation_module().todo!("translate CallExpression at Kotlin line 681");
    }
    fn subscription_defer_checks_each_list_item_runtime_type_and_ignores_null_items(&self) {
        subscription_validation_module().todo!("translate CallExpression at Kotlin line 703");
    }
    fn subscription_defer_checks_cover_each_runtime_type_of_a_reused_fragment(&self) {
        subscription_validation_module().todo!("translate CallExpression at Kotlin line 717");
    }
    fn enabled_subscription_defer_does_not_reject_null_or_empty_lists(&self) {
        subscription_validation_module().todo!("translate CallExpression at Kotlin line 742");
    }
    fn assert_subscription_validation_error(&self, query: String, check_error: Box<dyn Fn(GraphQLError) -> ()>) {
        let calls = AtomicInteger::new();
        subscription_validation_module(todo!("translate LambdaExpression at Kotlin line 755")).todo!("translate CallExpression at Kotlin line 755");
    }
    fn run_subscription_validation_test(&self, block: Inferred) {
        todo!("translate ForExpression at Kotlin line 768");
    }
    fn assert_subscription_execution_error(&self, result: ExecutionResult, path: Vec<KotlinAny>, expected_data: Option<KotlinAny>) {
        assert_eq!(expected_data, result.get_data());
        assert_eq!(1, result.errors.len(), result.errors.to_string());
        let error = result.errors.single();
        assert_eq!(ErrorType::data_fetching_exception::to_string(), error.error_type.to_string());
        assert!(error.message.contains("@defer".to_owned()) && error.message.contains("subscription".to_owned()), error.to_string());
        assert_eq!(path, error.path);
        assert!(!error.locations.is_null_or_empty(), error.to_string());
    }
    fn subscription_validation_module(&self, on_resolve: Box<dyn Fn() -> ()>) -> Inferred { todo!("translate CallExpression at Kotlin line 790") }
    fn defer_on_fragments_inside_mutation_namespaces_is_rejected_before_resolvers_run(&self, query: String, namespace_type: String) {
        let calls = AtomicInteger::new();
        let result = execute_query(todo!("translate CallExpression at Kotlin line 863"), query);
        assert_eq!(1, result.errors.len(), result.errors.to_string());
        let error = result.errors.single();
        assert_eq!(ErrorType::validation_error::to_string(), error.error_type.to_string());
        assert!(error.message.contains("@defer".to_owned()), error.to_string());
        assert!(error.message.contains(format!("mutation namespace type '{}'", namespace_type)), error.to_string());
        assert_eq!(vec![SourceLocation::new(1, query.index_of("@defer".to_owned()) + 1)], error.locations);
        assert_eq!(0, calls.get(), "Invalid defer in a mutation namespace must be rejected before resolvers run".to_owned());
    }
    fn defer_is_allowed_in_mutation_results_and_in_queries_that_use_namespace_types(&self, query: String, expected_data: String) {
        namespace_validation_module().todo!("translate CallExpression at Kotlin line 889");
    }
    fn namespace_validation_module(&self, on_resolve: Box<dyn Fn() -> ()>) -> Inferred { todo!("translate CallExpression at Kotlin line 895") }
    fn assert_root_validation_errors(&self, query: String, operation: String, root_type: String, expected_count: i32) {
        let calls = AtomicInteger::new();
        let result = execute_query(todo!("translate CallExpression at Kotlin line 927"), query);
        assert_eq!(expected_count, result.errors.len(), result.errors.to_string());
        todo!("translate ForExpression at Kotlin line 929");
        assert_eq!(0, calls.get(), "Invalid root directives must not execute resolvers".to_owned());
    }
    fn root_validation_module(&self, operation: String, root_type: String, on_resolve: Box<dyn Fn() -> ()>) -> Inferred { todo!("translate CallExpression at Kotlin line 942") }
    fn label_selection(&self, kind: String, argument: String) -> String { if kind == "inline".to_owned() { format!("... @defer{} { value }", argument) } else { format!("...Details @defer{}", argument) } }
    fn label_fragment(&self, kind: String) -> String { if kind == "fragment".to_owned() { "fragment Details on IncrementalItem { value }".to_owned() } else { "".to_owned() } }
    fn assert_label_validation_error(&self, query: String, message: String, expected_error_count: i32) -> GraphQLError {
        let calls = AtomicInteger::new();
        let result = execute_query(todo!("translate CallExpression at Kotlin line 979"), query);
        assert_eq!(expected_error_count, result.errors.len(), result.errors.to_string());
        let error = result.errors.todo!("translate CallExpression at Kotlin line 981");
        assert_eq!(ErrorType::validation_error::to_string(), error.error_type.to_string());
        assert!(!error.locations.is_null_or_empty(), error.to_string());
        assert_eq!(0, calls.get(), "Invalid labels must not execute resolvers".to_owned());
        return error;
    }
    fn label_validation_module(&self, on_resolve: Box<dyn Fn() -> ()>) -> Inferred { todo!("translate CallExpression at Kotlin line 989") }
}

// Kotlin line 1010
pub struct SubscriptionQueryRunner {
    engine: Engine,
    incremental_execution: bool,
}

impl SubscriptionQueryRunner {
    pub fn new(engine: Engine, incremental_execution: bool) -> Self {
        Self { engine, incremental_execution }
    }

    pub async fn run_query(&self, query: String, variables: HashMap<String, Option<KotlinAny>>) -> ExecutionResult {
        let result = self.engine.execute(ExecutionInput::new(query, variables, Any::new()), self.incremental_execution);
        if todo!("translate IsExpression at Kotlin line 1019") { result.cancel() };
        assert_false(todo!("translate IsExpression at Kotlin line 1020"), format!("Subscription data and errors must be returned together, without deferred patches (incrementalExecution={})", self.incremental_execution));
        return result;
    }
}
