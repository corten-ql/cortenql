// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/MatHelpersTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::parent_managed_value::ParentManagedValue;
use vd_engine_api::resolved_engine_object_data::ResolvedEngineObjectData;
use vd_engine_api::standard_resolution_value::StandardResolutionValue;
use vd_engine_api::variables_resolver::VariablesResolver;
use vd_engine_api::tests::engine_test_module::EngineTestModule;
use crate::field_resolution_result::FieldResolutionResult;
use crate::mat_source::MatSource;
use crate::object_engine_result_impl::ObjectEngineResultImpl;
use crate::field_fetching_exception::FieldFetchingException;
use crate::key_tree::KeyTree;
use crate::key_tree::KeyTreeFilter;
use crate::mat::Mat;
use crate::mat_result::MatResult;
use crate::tests::key_tree_builder::build;
use crate::object_engine_result::ObjectEngineResult;
use vd_shared_errors::exceptions::TenantResolverException;
use vd_shared_errors::exceptions::TenantUsageException;

// Kotlin line 46
pub struct MatHelpersTest {

}

impl MatHelpersTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn materialization_unwraps_nested_list_members(&self) {
        let parameters = mk_execution_parameters("extend type Query { foos: [[Foo]] } type Foo { value: String }".to_owned(), todo!("translate BinaryExpression at Kotlin line 51"), "{ foos { value } }".to_owned());
        let expected = ResolvedEngineObjectData::new(parameters.engine_execution_context.active_schema.schema.get_object_type("Foo".to_owned()), map_of(todo!("translate BinaryExpression at Kotlin line 56")));
        let result = ParentManagedValue::new(vec![None, StandardResolutionValue::new(vec![None, ParentManagedValue::new(expected)])]);
        assert_same(expected, FieldExecutionHelpers::to_materialized_object_data(parameters, result, vec![1, 1]));
    }
}

pub struct MatHelpersTest_QueryPlan_KeyTree {

}

impl MatHelpersTest_QueryPlan_KeyTree {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn empty_selection_set_projects_an_empty_tree(&self) {
        let parameters = mk_execution_parameters("extend type Query { x:Int }".to_owned(), todo!("translate BinaryExpression at Kotlin line 74"), "{ x }".to_owned());
        let query_type = parameters.engine_execution_context.active_schema.schema.query_type;
        let empty_parameters = parameters.copy(QueryPlan::selection_set::empty(query_type));
        assert_eq!(KeyTree::empty, empty_parameters.query_plan.key_tree(empty_parameters));
    }

    pub fn projects_scalar_field(&self) {
        let parameters = mk_execution_parameters("extend type Query { x:Int }".to_owned(), todo!("translate BinaryExpression at Kotlin line 89"), "{ x }".to_owned());
        let shape = KeyTree::todo!("translate CallExpression at Kotlin line 92");
        assert_eq!(shape, parameters.query_plan.key_tree(parameters));
    }

    pub fn objects_in_one_execution_share_the_tree_built_for_their_selections(&self) {
        let parameters = mk_execution_parameters("extend type Query { x:Int }".to_owned(), todo!("translate BinaryExpression at Kotlin line 103"), "{ x }".to_owned());
        assert_same(parameters.query_plan.key_tree(parameters), parameters.query_plan.key_tree(parameters));
    }

    pub fn concrete_projections_reuse_the_tree_built_without_narrowing(&self) {
        let parameters = mk_execution_parameters("extend type Query { x:Int }".to_owned(), todo!("translate BinaryExpression at Kotlin line 114"), "{ x }".to_owned());
        let first = parameters.query_plan.key_tree(parameters, parameters.selection_set);
        let second = parameters.query_plan.key_tree(parameters, parameters.selection_set, parameters.current_object_engine_result.type_);
        assert_same(first, second);
    }

    pub fn trees_are_not_shared_across_variable_bindings(&self) {
        let parameters = mk_execution_parameters("extend type Query { x(a:Int):Int }".to_owned(), todo!("translate BinaryExpression at Kotlin line 131"), format!("query(\{}:Int = 1) { x(a:\{}) }", a, a));
        let rebound = parameters.copy(CoercedVariables::of(map_of(todo!("translate BinaryExpression at Kotlin line 134"))));
        assert_eq!(KeyTree::todo!("translate CallExpression at Kotlin line 137"), rebound.query_plan.key_tree(rebound));
        assert_eq!(KeyTree::todo!("translate CallExpression at Kotlin line 143"), parameters.query_plan.key_tree(parameters));
    }

    pub fn projects_aliases_and_arguments(&self) {
        let parameters = mk_execution_parameters("extend type Query { x(n:Int!):Int }".to_owned(), todo!("translate BinaryExpression at Kotlin line 154"), "{ alias: x(n: 1) }".to_owned());
        let shape = KeyTree::todo!("translate CallExpression at Kotlin line 157");
        assert_eq!(shape, parameters.query_plan.key_tree(parameters));
    }

    pub fn projects_fields_for_every_possible_concrete_type(&self) {
        let parameters = mk_execution_parameters(todo!("translate StringTemplateExpression at Kotlin line 167").trim_indent(), todo!("translate BinaryExpression at Kotlin line 173"), "{ item { x } }".to_owned());
        assert_eq!(KeyTree::todo!("translate CallExpression at Kotlin line 178"), parameters.query_plan.key_tree(parameters, check_not_null(parameters.field)));
    }

    pub fn projection_type_constrains_an_abstract_selection_set(&self) {
        let parameters = mk_execution_parameters(todo!("translate StringTemplateExpression at Kotlin line 192").trim_indent(), todo!("translate BinaryExpression at Kotlin line 198"), "{ item { common ... on Foo { foo } ... on Bar { bar } } }".to_owned());
        let selection_set = check_not_null(todo!("translate SafeQualifiedExpression at Kotlin line 201"));
        let schema = parameters.engine_execution_context.active_schema.schema;
        assert_eq!(KeyTree::todo!("translate CallExpression at Kotlin line 205"), parameters.query_plan.key_tree(parameters, selection_set, schema.get_object_type("Foo".to_owned())));
        assert_eq!(KeyTree::todo!("translate CallExpression at Kotlin line 212"), parameters.query_plan.key_tree(parameters, selection_set, schema.get_object_type("Bar".to_owned())));
    }

    pub fn current_selection_set_does_not_project_required_selections(&self) {
        let parameters = todo!("translate CallExpression at Kotlin line 222");
        assert_eq!(KeyTree::todo!("translate CallExpression at Kotlin line 236"), parameters.query_plan.key_tree(parameters));
    }

    pub fn field_without_a_selection_set_projects_an_empty_tree(&self) {
        let parameters = mk_execution_parameters("extend type Query { scalar:Int }".to_owned(), todo!("translate BinaryExpression at Kotlin line 249"), "{ scalar }".to_owned());
        assert_eq!(KeyTree::empty, parameters.query_plan.key_tree(parameters, check_not_null(parameters.field)));
    }

    pub fn projects_scalar_child_field(&self) {
        let parameters = mk_execution_parameters("extend type Query { foo:Foo } type Foo { x:Int }".to_owned(), todo!("translate BinaryExpression at Kotlin line 266"), "{ foo { x } }".to_owned());
        let shape = KeyTree::todo!("translate CallExpression at Kotlin line 269");
        assert_eq!(shape, parameters.query_plan.key_tree(parameters, check_not_null(parameters.field)));
    }

    pub fn collected_field_does_not_project_required_selections(&self) {
        let parameters = todo!("translate CallExpression at Kotlin line 284");
        assert_eq!(KeyTree::todo!("translate CallExpression at Kotlin line 298"), parameters.query_plan.key_tree(parameters, check_not_null(parameters.field)));
    }

    pub fn output_selection_set_projection_does_not_include_required_selections(&self) {
        let parameters = todo!("translate CallExpression at Kotlin line 310");
        assert_eq!(KeyTree::empty, parameters.query_plan.key_tree(parameters, check_not_null(parameters.field), todo!("translate CallExpression at Kotlin line 338")));
    }

    pub fn output_selection_set_projection_rejects_an_unresolved_variable(&self) {
        let parameters = mk_execution_parameters("extend type Query { x(value:Int!):Int }".to_owned(), todo!("translate BinaryExpression at Kotlin line 349"), todo!("translate StringTemplateExpression at Kotlin line 350")).copy(CoercedVariables::empty_variables());
        todo!("translate CallExpression at Kotlin line 353");
    }
}

pub struct MatHelpersTest_MaterializationPlan {

}

impl MatHelpersTest_MaterializationPlan {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn materialization_reuses_resolved_variables_instead_of_rerunning_their_resolvers(&self) { todo!("translate CallExpression at Kotlin line 367") }

    pub fn materialization_preserves_coerced_enum_values(&self) { todo!("translate CallExpression at Kotlin line 385") }

    pub fn materialization_uses_operation_variables_from_the_reading_selection(&self) { todo!("translate CallExpression at Kotlin line 414") }

    async fn materialize(&self, parameters: ExecutionParameters, key: Key) -> FieldResolutionResult { DefaultCoroutineInterop::todo!("translate CallExpression at Kotlin line 429")::await_() }
}

pub struct MatHelpersTest_ResolveField {

}

impl MatHelpersTest_ResolveField {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn resolves_definition_alias_and_coerced_arguments_from_execution_parameters(&self) {
        let parameters = mk_execution_parameters("extend type Query { x(n:Int!):Int }".to_owned(), todo!("translate BinaryExpression at Kotlin line 469"), todo!("translate StringTemplateExpression at Kotlin line 470"));
        let field = check_not_null(parameters.field);
        let resolved = field.resolve_field(parameters, parameters.current_object_engine_result.type_);
        assert_same(parameters.execution_step_info.field_definition, resolved.field_definition);
        assert_eq!(ObjectEngineResult::Key::new("x".to_owned(), "alias".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 480"))), field.oer_key(resolved.arguments));
    }
}

pub struct MatHelpersTest_FieldOutputSelectionSetFiltering {
    type_: Inferred,
}

impl MatHelpersTest_FieldOutputSelectionSetFiltering {
    pub fn new() -> Self {
        Self { type_: graphql.schema.graph_ql_object_type.new_object().name("Foo".to_owned()).build() }
    }

    pub fn field_filter_drops_introspection_and_resolver_owned_fields(&self) {
        let filter = todo!("translate CallExpression at Kotlin line 494");
        assert_eq!(DROP, filter(self.type_, ObjectEngineResult::Key::new("__typename".to_owned()), true));
        assert_eq!(DROP, filter(self.type_, ObjectEngineResult::Key::new("resolved".to_owned()), true));
        assert_eq!(KEEP_AND_RECURSE, filter(self.type_, ObjectEngineResult::Key::new("plain".to_owned()), true));
    }
}

pub struct MatHelpersTest_NodeOutputSelectionSetFiltering {
    type_: Inferred,
}

impl MatHelpersTest_NodeOutputSelectionSetFiltering {
    pub fn new() -> Self {
        Self { type_: graphql.schema.graph_ql_object_type.new_object().name("Foo".to_owned()).build() }
    }

    pub fn node_filter_drops_introspection_resolver_owned_fields_and_top_level_id(&self) {
        let filter = todo!("translate CallExpression at Kotlin line 510");
        assert_eq!(DROP, filter(self.type_, ObjectEngineResult::Key::new("__typename".to_owned()), true));
        assert_eq!(DROP, filter(self.type_, ObjectEngineResult::Key::new("id".to_owned()), true));
        assert_eq!(DROP, filter(self.type_, ObjectEngineResult::Key::new("resolved".to_owned()), true));
        assert_eq!(KEEP_AND_RECURSE, filter(self.type_, ObjectEngineResult::Key::new("id".to_owned()), false));
        assert_eq!(KEEP_AND_RECURSE, filter(self.type_, ObjectEngineResult::Key::new("plain".to_owned()), true));
    }

    pub fn initial_node_filter_preserves_resolver_owned_fields(&self) {
        assert_eq!(DROP, node_initial_resolution_filter(self.type_, ObjectEngineResult::Key::new("__typename".to_owned()), true));
        assert_eq!(DROP, node_initial_resolution_filter(self.type_, ObjectEngineResult::Key::new("id".to_owned()), true));
        assert_eq!(KEEP_AND_RECURSE, node_initial_resolution_filter(self.type_, ObjectEngineResult::Key::new("id".to_owned()), false));
        assert_eq!(KEEP_AND_RECURSE, node_initial_resolution_filter(self.type_, ObjectEngineResult::Key::new("plain".to_owned()), true));
    }
}

pub struct MatHelpersTest_RequireMaterializedNotNull {

}

impl MatHelpersTest_RequireMaterializedNotNull {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn returns_non_null_value(&self) {
        assert_same(Unit, todo!("translate CallExpression at Kotlin line 532"));
    }

    pub fn throws_materialization_exception_for_null(&self) {
        let thrown = todo!("translate CallExpression at Kotlin line 537");
        assert_eq!("missing value".to_owned(), thrown.message);
    }
}

pub struct MatHelpersTest_MaterializationException {

}

impl MatHelpersTest_MaterializationException {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn wraps_message_in_internal_engine_exception(&self) {
        let thrown = materialization_exception("missing value".to_owned());
        assert_eq!("missing value".to_owned(), thrown.message);
        assert_eq!(todo!("translate ClassLiteralExpression at Kotlin line 552"), todo!("translate ClassLiteralExpression at Kotlin line 552"));
    }

    pub fn returns_existing_internal_engine_exception(&self) {
        let existing = materialization_exception("already wrapped".to_owned());
        assert_same(existing, materialization_exception("ignored".to_owned(), existing));
    }

    pub fn failed_materialization_preserves_tenant_exception(&self) {
        let parameters = mk_execution_parameters("extend type Query { x:Int }".to_owned(), todo!("translate BinaryExpression at Kotlin line 566"), "{ x }".to_owned());
        let failure = TenantUsageException::new("not found".to_owned());
        let result = Mat::null::failed_result_for(KeyTree::empty, parameters, failure);
        assert_same(failure, result.source.exception_or_null());
    }

    pub fn failed_materialization_preserves_wrapped_tenant_exception(&self) {
        let parameters = mk_execution_parameters("extend type Query { x:Int }".to_owned(), todo!("translate BinaryExpression at Kotlin line 580"), "{ x }".to_owned());
        let failure = TenantUsageException::new("not found".to_owned());
        let wrapped_failure = TenantResolverException::new(failure, "StaySpecialOffer".to_owned());
        let result = Mat::null::failed_result_for(KeyTree::empty, parameters, wrapped_failure);
        assert_same(failure, result.source.exception_or_null());
    }

    pub fn failed_materialization_preserves_resolver_failures(&self, resolver_type: String, async_: bool) {
        let parameters = mk_execution_parameters("extend type Query { x:Int }".to_owned(), todo!("translate BinaryExpression at Kotlin line 599"), "{ x }".to_owned());
        let failure = NullPointerException::new("resolver failed".to_owned());
        let attributed_failure = todo!("translate WhenExpression at Kotlin line 603");
        let cause = if async_ { CompletionException::new(ExecutionException::new(attributed_failure)) } else { attributed_failure };
        let coverage = KeyTree::todo!("translate CallExpression at Kotlin line 608");
        let result = Mat::null::failed_result_for(coverage, parameters, cause);
        assert_same(attributed_failure, result.source.exception_or_null());
        assert_eq!(coverage, result.coverage);
    }

    pub fn failed_materialization_wraps_unattributed_failures_as_internal_errors(&self) {
        let parameters = mk_execution_parameters("extend type Query { x:Int }".to_owned(), todo!("translate BinaryExpression at Kotlin line 620"), "{ x }".to_owned());
        let failure = IllegalStateException::new("broken materialization".to_owned());
        let result = Mat::null::failed_result_for(KeyTree::empty, parameters, failure);
        let internal_error = assert_instance_of(todo!("translate ClassLiteralExpression at Kotlin line 627").java, result.source.exception_or_null());
        assert_same(failure, todo!("translate PostfixExpression at Kotlin line 628").cause);
    }
}
