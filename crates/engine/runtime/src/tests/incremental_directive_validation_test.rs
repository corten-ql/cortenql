// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/validation/IncrementalDirectiveValidationTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_schema::EngineSchema;

// Kotlin line 32
pub struct IncrementalDirectiveValidationTest {
    schema: Inferred,
    provider: Inferred,
}

impl IncrementalDirectiveValidationTest {
    pub fn new() -> Self {
        Self { schema: EngineSchema::new(UnExecutableSchemaGenerator::make_un_executable_schema(SchemaParser::new()::parse(todo!("translate StringTemplateExpression at Kotlin line 36").trim_indent()))), provider: IncrementalDirectiveValidation::new(NoOpPreparsedDocumentProvider::instance, self.schema) }
    }

    pub fn label_errors_on_inline_fragments_and_fragment_spreads_use_the_containing_field_path(&self, kind: String) {
        let selection = if kind == "inline".to_owned() { todo!("translate StringTemplateExpression at Kotlin line 53") } else { todo!("translate StringTemplateExpression at Kotlin line 53") };
        let fragment = if kind == "fragment".to_owned() { "fragment Details on IncrementalItem { value }".to_owned() } else { "".to_owned() };
        let error = validation_error(todo!("translate StringTemplateExpression at Kotlin line 56"));
        assert_eq!(vec!["item".to_owned()], error.query_path);
    }

    pub fn label_errors_use_field_names_through_nested_fields_and_aliases(&self) {
        let error = validation_error(todo!("translate StringTemplateExpression at Kotlin line 65").trim_indent());
        assert_eq!(vec!["item".to_owned(), "child".to_owned()], error.query_path);
    }

    pub fn label_errors_in_a_reused_fragment_definition_include_the_fragment_name_once(&self) {
        let error = validation_error(todo!("translate StringTemplateExpression at Kotlin line 82").trim_indent());
        assert_eq!(vec!["Details".to_owned(), "child".to_owned()], error.query_path);
    }

    pub fn label_errors_at_the_query_root_have_no_field_path(&self) {
        let error = validation_error(todo!("translate StringTemplateExpression at Kotlin line 96").trim_indent());
        assert_eq!(vec![], error.query_path);
    }

    pub fn duplicate_label_errors_point_to_the_conflicting_use_across_experimental_boundaries(&self, experimental_first: bool) {
        let experimental = "child @useExperimental { ... @defer(label: \"same\") { value } }".to_owned();
        let stable = "... @defer(label: \"same\") { value }".to_owned();
        let selections = if experimental_first { format!("{} {}", experimental, stable) } else { format!("{} {}", stable, experimental) };
        let error = validation_error(format!("{ item { {} } }", selections));
        assert_eq!(if experimental_first { vec!["item".to_owned()] } else { vec!["item".to_owned(), "child".to_owned()] }, error.query_path);
    }

    pub fn root_errors_on_inline_fragments_and_fragment_spreads_have_empty_query_paths(&self, operation: String) {
        let root_type = operation.todo!("translate CallExpression at Kotlin line 120");
        todo!("translate ForExpression at Kotlin line 121");
    }

    pub fn root_errors_inside_nested_named_fragments_use_the_innermost_definition_name(&self, operation: String) {
        let root_type = operation.todo!("translate CallExpression at Kotlin line 133");
        let error = validation_error(todo!("translate StringTemplateExpression at Kotlin line 135").trim_indent());
        assert_eq!(vec!["Inner".to_owned()], error.query_path);
    }

    pub fn defer_on_a_root_fragment_spread_uses_the_containing_fragment_name(&self, operation: String) {
        let root_type = operation.todo!("translate CallExpression at Kotlin line 148");
        let error = validation_error(todo!("translate StringTemplateExpression at Kotlin line 150").trim_indent());
        assert_eq!(vec!["Outer".to_owned()], error.query_path);
    }

    pub fn repeated_root_fragment_spreads_keep_the_path_of_each_invalid_directive(&self, operation: String) {
        let root_type = operation.todo!("translate CallExpression at Kotlin line 163");
        let errors = validation_errors(todo!("translate StringTemplateExpression at Kotlin line 165").trim_indent());
        assert_eq!(vec![vec!["Inner".to_owned()], vec!["Outer".to_owned()]], errors.todo!("translate CallExpression at Kotlin line 172"));
    }

    pub fn nested_namespace_errors_report_the_namespace_type_and_use_field_names_instead_of_aliases(&self) {
        let error = validation_error("mutation { admin { renamed: billing { ... @defer { item { value } } } } }".to_owned());
        assert_eq!(ValidationErrorType::misplaced_directive, error.validation_error_type);
        assert_eq!(vec!["admin".to_owned(), "billing".to_owned()], error.query_path);
        assert_eq!(vec![SourceLocation::new(1, 43)], error.locations);
        assert_eq!("The @defer directive cannot be used on a selection of mutation namespace type 'Billing'.".to_owned(), error.description);
    }

    pub fn namespace_errors_inside_a_fragment_include_the_fragment_name_and_nested_field_path(&self) {
        let error = validation_error(todo!("translate StringTemplateExpression at Kotlin line 188").trim_indent());
        assert_eq!(vec!["AdminFields".to_owned(), "billing".to_owned()], error.query_path);
    }

    pub fn defer_is_rejected_in_mutation_namespaces_even_when_the_namespace_field_returns_a_list(&self) {
        assert_eq!(vec!["admins".to_owned()], validation_error("mutation { admins { ...Fields @defer } } fragment Fields on Admin { item { value } }".to_owned()).query_path);
    }

    pub fn mutation_namespaces_reject_defer_even_when_it_is_disabled_or_its_fragment_is_skipped(&self) {
        todo!("translate ForExpression at Kotlin line 204");
    }

    pub fn a_namespace_fragment_shared_by_two_mutations_reports_an_error_for_each_operation(&self) {
        let errors = validation_errors(todo!("translate StringTemplateExpression at Kotlin line 216").trim_indent());
        assert_eq!(vec![vec!["AdminFields".to_owned()], vec!["AdminFields".to_owned()]], errors.todo!("translate CallExpression at Kotlin line 223"));
    }

    pub fn namespace_validation_skips_mutation_results_queries_and_unknown_fields(&self, query: String) {
        assert_eq!(vec![], validation_errors(query));
    }

    pub fn subscription_errors_use_field_names_through_nested_fields_and_aliases(&self, kind: String) {
        let selection = if kind == "inline".to_owned() { "... @defer { value }".to_owned() } else { "...Details @defer".to_owned() };
        let fragment = if kind == "fragment".to_owned() { "fragment Details on IncrementalItem { value }".to_owned() } else { "".to_owned() };
        let error = validation_error(format!("subscription { renamedItem: item { renamedChild: child { {} } } } {}", selection, fragment));
        assert_eq!(vec!["item".to_owned(), "child".to_owned()], error.query_path);
    }

    pub fn subscription_errors_in_nested_named_fragments_use_the_innermost_definition_name(&self) {
        let error = validation_error(todo!("translate StringTemplateExpression at Kotlin line 255").trim_indent());
        assert_eq!(vec!["Inner".to_owned(), "child".to_owned()], error.query_path);
    }

    pub fn subscription_errors_are_appended_to_existing_validation_errors(&self) {
        let query = "subscription { item { ... @defer { value } } }".to_owned();
        let existing = ValidationError::new_validation_error()::validation_error_type(ValidationErrorType::field_undefined)::description("An existing validation error".to_owned())::build();
        let input = ExecutionInput::new_execution_input()::query(query)::build();
        let entry = require_not_null(self.provider.todo!("translate CallExpression at Kotlin line 275").join());
        assert_eq!(2, entry.errors.len(), entry.errors.to_string());
        assert_eq!(existing, entry.errors.first());
        assert_eq!(vec!["item".to_owned()], assert_instance_of(todo!("translate ClassLiteralExpression at Kotlin line 280").java, entry.errors.last()).query_path);
    }

    pub fn label_and_root_errors_do_not_hide_errors_on_nested_subscription_defer(&self) {
        let errors = validation_errors(todo!("translate StringTemplateExpression at Kotlin line 286").trim_indent());
        assert_eq!(vec![vec![], vec![], vec!["item".to_owned()]], errors.todo!("translate CallExpression at Kotlin line 293"));
        assert_eq!(1, errors.todo!("translate CallExpression at Kotlin line 294"));
        assert_eq!(1, errors.todo!("translate CallExpression at Kotlin line 295"));
    }

    pub fn a_fragment_visited_at_the_subscription_root_is_also_checked_when_used_inside_a_field(&self) {
        let errors = validation_errors(todo!("translate StringTemplateExpression at Kotlin line 301").trim_indent());
        assert_eq!(2, errors.len(), errors.to_string());
        assert_eq!(vec![vec!["Root".to_owned()], vec!["Root".to_owned()]], errors.todo!("translate CallExpression at Kotlin line 310"));
        assert_eq!(1, errors.todo!("translate CallExpression at Kotlin line 311"));
    }

    pub fn concurrent_completion_reuses_enabled_and_disabled_defer_decisions(&self, enabled: bool) {
        let decisions = AtomicInteger::new();
        let graph_ql_context = GraphQLContext::new_context()::of(todo!("translate ClassLiteralExpression at Kotlin line 320").java, todo!("translate CallExpression at Kotlin line 321"))::build();
        let environment = defer_environment(todo!("translate StringTemplateExpression at Kotlin line 328"), graph_ql_context, map_of(todo!("translate BinaryExpression at Kotlin line 330")));
        IntStream::range(0, 16)::parallel()::todo!("translate CallExpression at Kotlin line 333");
        assert_eq!(1, decisions.get(), "Completing more objects must not reevaluate the selections".to_owned());
    }

    pub fn cached_checks_retain_the_first_applicable_directive_for_each_runtime_type(&self, typed_first: bool) {
        let typed = todo!("translate StringTemplateExpression at Kotlin line 349");
        let universal = todo!("translate StringTemplateExpression at Kotlin line 350");
        let selections = if typed_first { format!("{} {}", typed, universal) } else { format!("{} {}", universal, typed) };
        let query = todo!("translate StringTemplateExpression at Kotlin line 352");
        let environment = defer_environment(query);
        todo!("translate ForExpression at Kotlin line 355");
    }

    pub fn reusing_a_document_and_graph_ql_context_does_not_reuse_another_execution_s_defer_decision(&self) {
        let disabled = defer_environment(todo!("translate StringTemplateExpression at Kotlin line 365"), map_of(todo!("translate BinaryExpression at Kotlin line 366")));
        let enabled = DataFetchingEnvironmentImpl::new_data_fetching_environment(disabled)::execution_id(ExecutionId::generate())::variables(map_of(todo!("translate BinaryExpression at Kotlin line 370")))::build();
        let path = ResultPath::root_path()::segment("items".to_owned())::segment(0);
        todo!("translate CallExpression at Kotlin line 374");
    }

    pub fn query_completion_does_not_evaluate_subscription_defer_checks(&self) {
        let decisions = AtomicInteger::new();
        let graph_ql_context = GraphQLContext::new_context()::of(todo!("translate ClassLiteralExpression at Kotlin line 386").java, todo!("translate CallExpression at Kotlin line 387"))::build();
        let environment = defer_environment(todo!("translate StringTemplateExpression at Kotlin line 394"), graph_ql_context);
        assert_null(SubscriptionDeferChecks::error(environment, "IncrementalItem".to_owned(), ResultPath::root_path()::segment("items".to_owned())));
        assert_eq!(0, decisions.get(), "Queries must not traverse selections for the subscription check".to_owned());
    }

    fn defer_environment(&self, query: String, graph_ql_context: GraphQLContext, variables: HashMap<String, Option<KotlinAny>>) -> DataFetchingEnvironment {
        let document = Parser::parse(query);
        let schema = UnExecutableSchemaGenerator::make_un_executable_schema(SchemaParser::new()::parse(todo!("translate StringTemplateExpression at Kotlin line 410").trim_indent()));
        let operation = document.get_definitions_of_type(todo!("translate ClassLiteralExpression at Kotlin line 419").java).single();
        let field = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 420");
        return DataFetchingEnvironmentImpl::new_data_fetching_environment()::execution_id(ExecutionId::generate())::merged_field(MergedField::new_merged_field(field)::build())::document(document)::operation_definition(operation)::fragments_by_name(document.get_definitions_of_type(todo!("translate ClassLiteralExpression at Kotlin line 426").java).todo!("translate CallExpression at Kotlin line 426"))::graph_ql_schema(schema)::graph_ql_context(graph_ql_context)::variables(variables)::build();
    }

    fn validation_error(&self, query: String) -> ValidationError {
        let errors = validation_errors(query);
        assert_eq!(1, errors.len(), errors.to_string());
        return errors.single();
    }

    fn validation_errors(&self, query: String) -> Vec<ValidationError> {
        let input = ExecutionInput::new_execution_input()::query(query)::build();
        let entry = require_not_null(self.provider.todo!("translate CallExpression at Kotlin line 442").join());
        return entry.errors.todo!("translate CallExpression at Kotlin line 447");
    }
}
