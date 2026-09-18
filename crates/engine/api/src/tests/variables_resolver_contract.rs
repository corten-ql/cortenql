// Draft only. Source core/engine/api/src/testFixtures/kotlin/viaduct/engine/runtime/execution/VariablesResolverContract.kt
use std::collections::{HashMap, HashSet};
use crate::engine_execution_context::EngineExecutionContext;
use crate::engine_object_data::EngineObjectData;
use crate::variables_resolver::VariablesResolver;
use crate::tests::engine_test_module::EngineTestModule;
use crate::tests::mocks::MockFieldUnbatchedResolverExecutor;
use crate::tests::mocks::MockTenantModuleBootstrapper;
use crate::tests::mocks::create_engine_object_data;
use crate::tests::mocks::create_rss;
use crate::tests::feature_test::fetch_as;
use crate::variable_definitions::VariableFromFunctionDefinitions;

// Kotlin line 25
pub trait VariablesResolverContract {
    fn constant_variable_provider(&self) {
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 28")), execute_query(constant_provider_module(), "{ foo }".to_owned()).to_specification()["data".to_owned()]);
    }
    fn variable_provider_uses_parent_field_argument(&self) {
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 33")), execute_query(parent_argument_module(), "{ foo(y: 1) }".to_owned()).to_specification()["data".to_owned()]);
    }
    fn variable_provider_returns_null_value(&self) {
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 38")), execute_query(null_provider_module(), "{ foo }".to_owned()).to_specification()["data".to_owned()]);
    }
    fn variable_name_may_match_unbound_field_argument(&self) {
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 45")), execute_query(unbound_argument_module(), "{ foo }".to_owned()).to_specification()["data".to_owned()]);
    }
    fn variables_provider_returns_extra_variables(&self) {
        todo!("translate CallExpression at Kotlin line 50");
    }
    fn variables_provider_does_not_return_declared_variable_value(&self) {
        todo!("translate CallExpression at Kotlin line 57");
    }
    fn invalid_variable_reference(&self) {
        todo!("translate CallExpression at Kotlin line 64");
    }
    fn variables_are_coerced(&self) {
        assert_query(coercion_module("varx".to_owned()), "{ foo }".to_owned(), "{data: {foo: 25}}".to_owned());
    }
    fn variables_resolver_rss_without_a_selection_reference_is_missing_from_query_plan_index(&self) {
        let variable_resolver_calls = AtomicInteger::new();
        assert_query(unused_provider_module(variable_resolver_calls), "{ a }".to_owned(), "{data: {a: 1}}".to_owned());
        assert_eq!(0, variable_resolver_calls.get());
    }
    fn variables_resolver_throwing_surfaces_as_error_at_resolver_field(&self) {
        let result = execute_query(throwing_provider_module(), "{ foo }".to_owned());
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 97")), result.get_data());
        assert_eq!(1, result.errors.len());
        let error = result.errors[0];
        assert_eq!(vec!["foo".to_owned()], error.path);
        assert!(error.message.contains("variable resolver boom".to_owned()));
    }
    fn variable_resolver_required_selection_with_aliased_typename_does_not_hang(&self) {
        assert_query_with_timeout(aliased_typename_module(), "{ query { flag } }".to_owned(), "{data: {query: {flag: true}}}".to_owned());
    }
    fn variables_provider_kotlin_float_is_coerced_to_float(&self) {
        assert_query(scalar_provider_module("Float".to_owned(), 2.5f), "{ foo }".to_owned(), "{data: {foo: \"Double:2.5\"}}".to_owned());
    }
    fn variables_provider_shared_float_is_coerced_across_object_and_query_nullability_requirements(&self, object_type: String, query_type: String) {
        assert_shared_provider_coercion(object_type, query_type, 2.5f, 2.5);
    }
    fn variables_provider_shared_list_is_coerced_across_object_and_query_nullability_requirements(&self) {
        assert_shared_provider_coercion("[Float]".to_owned(), "[Float!]!".to_owned(), vec![2.5f, 3.5f], vec![2.5, 3.5]);
    }
    fn variables_provider_shared_nested_list_is_coerced_across_object_and_query_nullability_requirements(&self) {
        assert_shared_provider_coercion("[[Float]!]".to_owned(), "[[Float!]!]!".to_owned(), vec![vec![2.5f], vec![3.5f, 4.5f]], vec![vec![2.5], vec![3.5, 4.5]]);
    }
    fn variables_provider_int_is_coerced_to_long(&self) {
        assert_query(scalar_provider_module("Long".to_owned(), 3), "{ foo }".to_owned(), "{data: {foo: \"Long:3\"}}".to_owned());
    }
    fn variables_provider_int_is_coerced_to_float(&self) {
        assert_query(scalar_provider_module("Float".to_owned(), 3), "{ foo }".to_owned(), "{data: {foo: \"Double:3.0\"}}".to_owned());
    }
    fn variables_provider_iso_string_is_coerced_to_date(&self) {
        assert_query(scalar_provider_module("Date".to_owned(), "2026-11-19".to_owned()), "{ foo }".to_owned(), "{data: {foo: \"LocalDate:2026-11-19\"}}".to_owned());
    }
    fn variables_provider_scalar_values_inside_input_objects_and_lists_are_coerced(&self) {
        let received = AtomicReference::new();
        let request = map_of(todo!("translate BinaryExpression at Kotlin line 156"), todo!("translate BinaryExpression at Kotlin line 156"), todo!("translate BinaryExpression at Kotlin line 156"));
        let result = execute_query(scalar_provider_module("[Request!]".to_owned(), request, received), "{ foo }".to_owned());
        assert_eq!(vec![], result.errors);
        assert_eq!(vec![map_of(todo!("translate BinaryExpression at Kotlin line 159"), todo!("translate BinaryExpression at Kotlin line 159"), todo!("translate BinaryExpression at Kotlin line 159"))], received.get());
    }
    fn variables_provider_canonical_values_pass_through_unchanged(&self) {
        let date = LocalDate::of(2026, 11, 19);
        let received = AtomicReference::new();
        assert_query(scalar_provider_module("Date".to_owned(), date, received), "{ foo }".to_owned(), "{data: {foo: \"LocalDate:2026-11-19\"}}".to_owned());
        assert_same(date, received.get());
    }
    fn variables_provider_invalid_scalar_value_fails_at_the_resolver_field(&self) {
        let result = execute_query(scalar_provider_module("Date".to_owned(), "not-a-date".to_owned()), "{ foo }".to_owned());
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 173")), result.get_data());
        assert_eq!(vec!["foo".to_owned()], result.errors.single().path);
        assert!(result.errors.single().message.contains("not-a-date".to_owned()), result.errors.single().message);
    }
    fn checker_variables_provider_scalar_values_are_coerced(&self) {
        let received = AtomicReference::new();
        assert_query(todo!("translate CallExpression at Kotlin line 182"), "{ foo }".to_owned(), "{data: {foo: \"ok\"}}".to_owned());
        assert_eq!("Double:2.5".to_owned(), received.get());
    }
    fn variables_provider_variables_nested_in_json_literals_are_bound(&self, selection: String, expected: String) {
        assert_query(json_literal_provider_module(selection), "{ foo }".to_owned(), format!("{data: {foo: {}}}", expected));
    }
    fn variables_provider_a_null_value_nested_in_a_json_literal_stays_null(&self) {
        assert_query(json_literal_provider_module(format!("echo(value: {a: \{}, b: \"lit\"})", v), None), "{ foo }".to_owned(), "{data: {foo: {a: null, b: \"lit\"}}}".to_owned());
    }
    fn checker_variables_provider_variables_nested_in_json_literals_are_bound(&self) {
        let received = AtomicReference::new();
        assert_query(todo!("translate CallExpression at Kotlin line 231"), "{ foo }".to_owned(), "{data: {foo: \"ok\"}}".to_owned());
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 248")), received.get());
    }
    fn assert_shared_provider_coercion(&self, object_type: String, query_type: String, provided_value: KotlinAny, expected_value: KotlinAny) {
        let object_value = AtomicReference::new();
        let query_value = AtomicReference::new();
        let provider = todo!("translate ObjectLiteralExpression at Kotlin line 259");
        let module = todo!("translate CallExpression at Kotlin line 273");
        let result = execute_query(module, "{ item { summary } }".to_owned());
        assert_eq!(vec![], result.errors);
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 313")), result.get_data());
        assert_eq!(expected_value, object_value.get());
        assert_eq!(expected_value, query_value.get());
    }
    fn scalar_provider_module(&self, type_: String, value: Option<KotlinAny>, received: AtomicReference<Option<KotlinAny>>) -> Inferred { todo!("translate CallExpression at Kotlin line 322") }
    fn json_literal_provider_module(&self, selection: String, provided: Option<KotlinAny>) -> Inferred { todo!("translate CallExpression at Kotlin line 349") }
    fn constant_provider_module(&self) -> Inferred { todo!("translate CallExpression at Kotlin line 371") }
    fn parent_argument_module(&self) -> Inferred { todo!("translate CallExpression at Kotlin line 386") }
    fn null_provider_module(&self) -> Inferred { todo!("translate CallExpression at Kotlin line 401") }
    fn unbound_argument_module(&self) -> Inferred { todo!("translate CallExpression at Kotlin line 416") }
    fn provider_module(&self, values: HashMap<String, Option<KotlinAny>>) -> Inferred { todo!("translate CallExpression at Kotlin line 431") }
    fn coercion_module(&self, query_variable_name: String) -> Inferred { todo!("translate CallExpression at Kotlin line 446") }
    fn unused_provider_module(&self, variable_resolver_calls: AtomicInteger) -> Inferred { todo!("translate CallExpression at Kotlin line 464") }
    fn throwing_provider_module(&self) -> Inferred { todo!("translate CallExpression at Kotlin line 479") }
    fn aliased_typename_module(&self) -> Inferred { todo!("translate CallExpression at Kotlin line 494").to_engine_test_module() }
    fn aliased_typename_alternative_module(&self) -> Inferred { todo!("translate CallExpression at Kotlin line 522").to_engine_test_module() }
}
