// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/ExecutionParametersTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::execution_attribution::ExecutionAttribution;
use vd_engine_api::node_engine_object_data::NodeEngineObjectData;
use vd_engine_api::required_selection_set::RequiredSelectionSet;
use vd_engine_api::viaduct_modern_gj_instrumentation::ViaductModernGJInstrumentation;
use vd_engine_api::tests::mocks::create_rss;
use crate::dispatcher_registry::DispatcherRegistry;
use crate::engine_execution_context_impl::EngineExecutionContextImpl;
use crate::engine_result_local_context::EngineResultLocalContext;
use crate::field_resolution_result::FieldResolutionResult;
use crate::field_resolver_dispatcher::FieldResolverDispatcher;
use crate::node_resolver_dispatcher::NodeResolverDispatcher;
use crate::object_engine_result_impl::ObjectEngineResultImpl;
use vd_engine_api::query_plan_execution_condition::QueryPlanExecutionCondition;
use crate::composite_local_context::CompositeLocalContext;
use vd_engine_api::viaduct_data_fetching_environment::engine_execution_context;
use crate::constraints::Constraints;
use crate::tests::context_mocks::ContextMocks;
use crate::execution_observability_context::ExecutionObservabilityContext;
use crate::resolver_output_context::ResolverOutputContext;

// Kotlin line 73
pub struct ExecutionParametersTest {
    viaduct_schema: Inferred,
    schema: GraphQLSchema,
    foo_type: GraphQLObjectType,
    query_type: GraphQLObjectType,
    foo_field_definition: Inferred,
    empty_variables: Inferred,
    default_root_value: Inferred,
    default_local_context: CompositeLocalContext,
}

impl ExecutionParametersTest {
    pub fn new() -> Self {
        Self { viaduct_schema: create_schema(todo!("translate StringTemplateExpression at Kotlin line 75").trim_indent(), HashMap::new(), map_of(todo!("translate BinaryExpression at Kotlin line 98"))), schema: self.viaduct_schema.schema, foo_type: self.schema.get_object_type("Foo".to_owned()), query_type: self.schema.query_type, foo_field_definition: require_not_null(self.query_type.get_field_definition("foo".to_owned())), empty_variables: CoercedVariables::of(HashMap::new()), default_root_value: map_of(todo!("translate BinaryExpression at Kotlin line 108")), default_local_context: create_local_context(self.viaduct_schema) }
    }

    pub fn copied_parameters_and_constants_share_delivery_group_ids(&self) {
        let parameters = root_collection_parameters(query_plan_for(self.query_type));
        let first = DeferDeliveryGroup::new(ResultPath::root_path(), "first".to_owned(), None);
        let second = DeferDeliveryGroup::new(ResultPath::root_path(), "second".to_owned(), None);
        let third = DeferDeliveryGroup::new(ResultPath::root_path(), "third".to_owned(), None);
        assert_eq!("0".to_owned(), parameters.constants.ensure_id(first));
        assert_eq!("1".to_owned(), parameters.copy().constants.ensure_id(second));
        let copied_constants = parameters.copy(parameters.constants.copy());
        assert_eq!("0".to_owned(), copied_constants.constants.ensure_id(first));
        assert_eq!("1".to_owned(), copied_constants.constants.ensure_id(second));
        assert_eq!("2".to_owned(), copied_constants.constants.ensure_id(third));
        assert_eq!("2".to_owned(), parameters.constants.ensure_id(third));
    }

    pub fn separate_requests_allocate_delivery_group_ids_independently(&self) {
        let first_request = root_collection_parameters(query_plan_for(self.query_type));
        let second_request = root_collection_parameters(query_plan_for(self.query_type));
        let first = DeferDeliveryGroup::new(ResultPath::root_path(), "first".to_owned(), None);
        let second = DeferDeliveryGroup::new(ResultPath::root_path(), "second".to_owned(), None);
        assert_eq!("0".to_owned(), first_request.constants.ensure_id(first));
        assert_eq!("1".to_owned(), first_request.constants.ensure_id(second));
        assert_eq!("0".to_owned(), second_request.constants.ensure_id(second));
        assert_eq!("1".to_owned(), first_request.constants.ensure_id(second));
    }

    pub fn with_new_defer_map_reuses_parameters_for_the_same_map(&self) {
        let usage = DeferUsage::new(mk_defer("A".to_owned()), None);
        let group = DeferDeliveryGroup::new(ResultPath::root_path(), "A".to_owned(), None);
        let parameters = root_collection_parameters(query_plan_for(self.query_type)).copy(map_of(todo!("translate BinaryExpression at Kotlin line 145")));
        let result = parameters.with_new_defer_map(parameters.defer_map);
        assert_same(parameters, result);
    }

    pub fn with_new_defer_map_replaces_the_map_without_changing_the_original_parameters(&self) {
        let old_usage = DeferUsage::new(mk_defer("old".to_owned()), None);
        let new_usage = DeferUsage::new(mk_defer("new".to_owned()), None);
        let old_map = map_of(todo!("translate BinaryExpression at Kotlin line 156"));
        let new_map = map_of(todo!("translate BinaryExpression at Kotlin line 157"));
        let parameters = root_collection_parameters(query_plan_for(self.query_type)).copy(old_map);
        let result = parameters.with_new_defer_map(new_map);
        assert_not_same(parameters, result);
        assert_same(new_map, result.defer_map);
        assert_same(old_map, parameters.defer_map);
    }

    pub fn with_new_defer_map_replaces_equal_maps_that_have_different_identities(&self) {
        let usage = DeferUsage::new(mk_defer("A".to_owned()), None);
        let group = DeferDeliveryGroup::new(ResultPath::root_path(), "A".to_owned(), None);
        let parameters = root_collection_parameters(query_plan_for(self.query_type)).copy(map_of(todo!("translate BinaryExpression at Kotlin line 171")));
        let equal_map = parameters.defer_map.to_mutable_map();
        let result = parameters.with_new_defer_map(equal_map);
        assert_not_same(parameters, result);
        assert_same(equal_map, result.defer_map);
    }

    pub fn with_new_defer_map_clears_an_existing_map(&self) {
        let usage = DeferUsage::new(mk_defer("A".to_owned()), None);
        let group = DeferDeliveryGroup::new(ResultPath::root_path(), "A".to_owned(), None);
        let parameters = root_collection_parameters(query_plan_for(self.query_type)).copy(map_of(todo!("translate BinaryExpression at Kotlin line 184")));
        let result = parameters.with_new_defer_map(HashMap::new());
        assert_eq!(HashMap::new(), result.defer_map);
        assert_same(group, parameters.defer_map.get_value(usage));
    }

    pub fn with_new_defer_map_keeps_execution_handles_isolated(&self) {
        let usage = DeferUsage::new(mk_defer("A".to_owned()), None);
        let group = DeferDeliveryGroup::new(ResultPath::root_path(), "A".to_owned(), None);
        let parameters = root_collection_parameters(query_plan_for(self.query_type));
        let result = parameters.with_new_defer_map(map_of(todo!("translate BinaryExpression at Kotlin line 198")));
        assert_not_same(parameters.engine_execution_context, result.engine_execution_context);
        assert_same(result, result.engine_execution_context.execution_handle);
        assert_same(parameters, parameters.engine_execution_context.execution_handle);
    }

    pub fn normal_traversal_preserves_the_defer_context(&self) {
        let usage = DeferUsage::new(mk_defer("A".to_owned()), None);
        let group = DeferDeliveryGroup::new(ResultPath::root_path(), "A".to_owned(), None);
        let root = create_execution_parameters(self.default_root_value, ExecutionStepInfo::new_execution_step_info()::type_(self.query_type)::path(ResultPath::root_path())::build(), query_plan_for(self.query_type)).copy(set_of(usage), map_of(todo!("translate BinaryExpression at Kotlin line 213")));
        let field = collected_foo_field(merged_field("foo".to_owned(), selection_set("id".to_owned())));
        let field_parameters = root.for_field(self.query_type, field);
        let object_parameters = field_parameters.for_object_traversal(field, ObjectEngineResultImpl::new_for_type(self.foo_type), self.default_local_context, None);
        assert_eq!(root.defer_usage_set, field_parameters.defer_usage_set);
        assert_eq!(root.defer_usage_set, object_parameters.defer_usage_set);
        assert_same(root.defer_map, field_parameters.defer_map);
        assert_same(root.defer_map, object_parameters.defer_map);
    }

    pub fn child_query_plans_start_with_an_empty_defer_context(&self) {
        let usage = DeferUsage::new(mk_defer("A".to_owned()), None);
        let group = DeferDeliveryGroup::new(ResultPath::root_path(), "A".to_owned(), None);
        let root = create_execution_parameters(self.default_root_value, ExecutionStepInfo::new_execution_step_info()::type_(self.query_type)::path(ResultPath::root_path())::build(), query_plan_for(self.query_type)).copy(set_of(usage), map_of(todo!("translate BinaryExpression at Kotlin line 237")));
        let field = collected_foo_field(merged_field("foo".to_owned(), selection_set("id".to_owned())));
        let object_parameters = root.for_field(self.query_type, field).for_object_traversal(field, ObjectEngineResultImpl::new_for_type(self.foo_type), self.default_local_context, None);
        let child = object_parameters.for_child_plan(query_plan_for(self.foo_type), self.empty_variables, ChildQueryPlanTarget::current_object_result);
        assert_eq!(HashSet::new(), child.defer_usage_set);
        assert_eq!(root.defer_usage_set, object_parameters.defer_usage_set);
        assert_eq!(HashMap::new(), child.defer_map);
        assert_same(group, object_parameters.defer_map.get_value(usage));
    }

    pub fn completion_contexts_distinguish_client_traversal_from_child_plans_without_relying_on_attribution(&self) {
        let execution_input = ExecutionInput::new_execution_input()::query("{ foo { id } }".to_owned())::build();
        let execution_context = ExecutionContextBuilder::new_execution_context_builder()::execution_id(ExecutionId::generate())::instrumentation(mockk(true))::execution_input(execution_input)::graph_ql_context(execution_input.graph_ql_context)::graph_ql_schema(self.schema)::local_context(self.default_local_context)::build();
        let base = create_execution_parameters(self.default_root_value, ExecutionStepInfo::new_execution_step_info()::type_(self.query_type)::path(ResultPath::root_path())::build(), query_plan_for(self.query_type));
        let root = base.copy(base.constants.copy(execution_context));
        let field = collected_foo_field(merged_field("foo".to_owned(), selection_set("id".to_owned())));
        todo!("translate NamedFunction at Kotlin line 273");
        let child = root.for_child_plan(query_plan_for(self.query_type), self.empty_variables, ChildQueryPlanTarget::current_query_result);
        let attributed_child = root.for_child_plan(query_plan_for(self.query_type, ExecutionAttribution::from_operation("Internal".to_owned())), self.empty_variables, ChildQueryPlanTarget::current_query_result);
        assert_eq!(false, todo!("translate SafeQualifiedExpression at Kotlin line 287"));
        assert_eq!(false, todo!("translate SafeQualifiedExpression at Kotlin line 288"));
        vec![child, traverse(child), attributed_child].todo!("translate CallExpression at Kotlin line 289");
    }

    pub fn field_collection_receives_the_incremental_execution_choice_from_the_request(&self) {
        let plan = build_plan("{ ... @defer(label: \"later\") { foo { id } } }".to_owned(), self.viaduct_schema);
        let disabled_parameters = create_execution_parameters(self.default_root_value, ExecutionStepInfo::new_execution_step_info()::type_(self.query_type)::path(ResultPath::root_path())::build(), plan);
        let enabled_parameters = disabled_parameters.copy(ContextMocks::new(self.viaduct_schema, true)::engine_execution_context);
        assert_eq!(false, disabled_parameters.engine_execution_context.incremental_execution_enabled);
        assert_eq!(true, enabled_parameters.engine_execution_context.incremental_execution_enabled);
        assert_same(enabled_parameters.engine_execution_context.full_schema, QueryPlanFilterCtx::new(enabled_parameters)::schema);
        assert_eq!(true, QueryPlanFilterCtx::new(enabled_parameters)::incremental_execution_enabled);
        assert_eq!(false, QueryPlanFilterCtx::new(disabled_parameters)::incremental_execution_enabled);
        let disabled_result = FieldExecutionHelpers::collect_fields(self.query_type, disabled_parameters);
        let enabled_result = FieldExecutionHelpers::collect_fields(self.query_type, enabled_parameters);
        assert_eq!(vec![], disabled_result.new_defer_usages);
        assert_null(disabled_result.collected_fields_map.get_value("foo".to_owned()).occurrences.single().defer_usage);
        assert_eq!("later".to_owned(), enabled_result.new_defer_usages.single().defer.label);
        assert_same(enabled_result.new_defer_usages.single(), enabled_result.collected_fields_map.get_value("foo".to_owned()).occurrences.single().defer_usage);
        assert_not_same(disabled_result, enabled_result);
        assert_same(enabled_result, FieldExecutionHelpers::collect_fields(self.query_type, enabled_parameters.copy()));
        assert_same(disabled_result, FieldExecutionHelpers::collect_fields(self.query_type, disabled_parameters.copy()));
    }

    pub fn object_collection_preserves_parent_defers_and_child_plans_start_a_fresh_collection(&self) {
        let plan = build_plan(todo!("translate StringTemplateExpression at Kotlin line 328").trim_indent(), self.viaduct_schema);
        let root = create_execution_parameters(self.default_root_value, ExecutionStepInfo::new_execution_step_info()::type_(self.query_type)::path(ResultPath::root_path())::build(), plan, ContextMocks::new(self.viaduct_schema, true)::engine_execution_context);
        let root_fields = FieldExecutionHelpers::collect_fields(self.query_type, root);
        let a = root_fields.new_defer_usages.single();
        let field = root_fields.collected_fields_map.get_value("foo".to_owned());
        let field_parameters = root.for_field(self.query_type, field);
        let object_parameters = field_parameters.for_object_traversal(field, ObjectEngineResultImpl::new_for_type(self.foo_type), root.local_context, HashMap::new());
        let subfields = FieldExecutionHelpers::collect_fields(self.foo_type, object_parameters);
        assert_eq!(vec!["id".to_owned(), "name".to_owned(), "foo".to_owned(), "child".to_owned()], subfields.collected_fields_map.keys.to_list());
        assert_eq!(vec![None, a], subfields.collected_fields_map.get_value("id".to_owned()).occurrences.todo!("translate CallExpression at Kotlin line 362"));
        assert_same(a, subfields.collected_fields_map.get_value("name".to_owned()).occurrences.single().defer_usage);
        let b = subfields.new_defer_usages.single();
        assert_eq!("B".to_owned(), b.defer.label);
        assert_same(a, b.parent);
        assert_same(b, subfields.collected_fields_map.get_value("foo".to_owned()).occurrences.single().defer_usage);
        let child_field = subfields.collected_fields_map.get_value("child".to_owned());
        assert_same(a, child_field.occurrences.single().defer_usage);
        let execution_plan = BuildExecutionPlan::new(subfields.collected_fields_map);
        assert_eq!(vec!["id".to_owned()], execution_plan.collected_fields_map.keys.to_list());
        assert_eq!(vec!["name".to_owned(), "child".to_owned()], execution_plan.new_collected_fields_maps.get_value(set_of(a)).keys.to_list());
        assert_eq!(vec!["foo".to_owned()], execution_plan.new_collected_fields_maps.get_value(set_of(b)).keys.to_list());
        let child_object_parameters = object_parameters.for_field(self.foo_type, child_field).for_object_traversal(child_field, ObjectEngineResultImpl::new_for_type(self.foo_type), object_parameters.local_context, HashMap::new());
        let child_subfields = FieldExecutionHelpers::collect_fields(self.foo_type, child_object_parameters);
        let c = child_subfields.new_defer_usages.single();
        assert_eq!("C".to_owned(), c.defer.label);
        assert_same(a, c.parent);
        assert_same(c, child_subfields.collected_fields_map.get_value("fooSpecific".to_owned()).occurrences.single().defer_usage);
        let child_parameters = object_parameters.for_child_plan(query_plan_for(self.foo_type), self.empty_variables, ChildQueryPlanTarget::current_object_result);
        assert_eq!(HashMap::new(), FieldExecutionHelpers::collect_fields(self.foo_type, child_parameters)::collected_fields_map);
        let disabled_parameters = object_parameters.copy(ContextMocks::new(self.viaduct_schema, false)::engine_execution_context);
        let disabled_subfields = FieldExecutionHelpers::collect_fields(self.foo_type, disabled_parameters);
        assert_eq!(vec!["id".to_owned(), "name".to_owned(), "foo".to_owned(), "child".to_owned()], disabled_subfields.collected_fields_map.keys.to_list());
        assert_eq!(1, disabled_subfields.collected_fields_map.get_value("id".to_owned()).occurrences.len());
        disabled_subfields.collected_fields_map.values.todo!("translate CallExpression at Kotlin line 400");
        assert_eq!(vec![], disabled_subfields.new_defer_usages);
        let repeated_disabled = FieldExecutionHelpers::collect_fields(self.foo_type, disabled_parameters.copy());
        assert_same(disabled_subfields, repeated_disabled);
        assert_eq!(vec![], repeated_disabled.new_defer_usages);
    }

    pub fn object_collection_separates_inherited_defer_contexts_and_reuses_cached_usages(&self) {
        let plan = build_plan(todo!("translate StringTemplateExpression at Kotlin line 412").trim_indent(), self.viaduct_schema);
        let root = root_collection_parameters(plan);
        let root_fields = FieldExecutionHelpers::collect_fields(self.query_type, root);
        todo!("translate DestructuringDeclaration at Kotlin line 423");
        let field = root_fields.collected_fields_map.get_value("foo".to_owned());
        let parameters = root.for_field(self.query_type, field).for_object_traversal(field, ObjectEngineResultImpl::new_for_type(self.foo_type), root.local_context, HashMap::new());
        let result = FieldExecutionHelpers::collect_fields(self.foo_type, parameters);
        let parents = result.collected_fields_map.get_value("id".to_owned()).occurrences.todo!("translate CallExpression at Kotlin line 434");
        assert_eq!(2, parents.len());
        assert_same(a, parents.first());
        assert_same(b, parents.last());
        assert_eq!(2, result.new_defer_usages.len());
        assert_same(a, result.new_defer_usages.first().parent);
        assert_same(b, result.new_defer_usages.last().parent);
        assert_eq!(result.new_defer_usages.first().defer, result.new_defer_usages.last().defer);
        let names = result.collected_fields_map.get_value("name".to_owned()).occurrences;
        assert_same(result.new_defer_usages.first(), names.first().defer_usage);
        assert_same(result.new_defer_usages.last(), names.last().defer_usage);
        let repeated = FieldExecutionHelpers::collect_fields(self.foo_type, parameters.copy());
        assert_eq!(result.collected_fields_map.keys, repeated.collected_fields_map.keys);
        assert_same(result.new_defer_usages.first(), repeated.new_defer_usages.first());
        assert_same(result.new_defer_usages.last(), repeated.new_defer_usages.last());
    }

    pub fn repeated_rss_child_executions_bypass_the_request_subfield_cache(&self) {
        let plan = build_plan("{ foo(id: \"foo-id\") { id } }".to_owned(), self.viaduct_schema);
        let root = root_collection_parameters(plan);
        let foo = FieldExecutionHelpers::collect_fields(self.query_type, root)::collected_fields_map::get_value("foo".to_owned());
        let foo_parameters = root.for_field(self.query_type, foo).for_object_traversal(foo, ObjectEngineResultImpl::new_for_type(self.foo_type), root.local_context, HashMap::new());
        let root_subfields = FieldExecutionHelpers::collect_fields(self.foo_type, foo_parameters);
        assert_same(root_subfields, FieldExecutionHelpers::collect_fields(self.foo_type, foo_parameters));
        let child_field = collected_foo_field(merged_field("child".to_owned(), selection_set("id".to_owned())), query_plan_selection_set(self.foo_type, "id".to_owned()));
        let rss_plan = query_plan_for(self.foo_type, QueryPlan::SelectionSet::new(self.foo_type, child_field.to_query_plan_fields()), create_rss("Foo".to_owned(), "child { id }".to_owned()).id);
        todo!("translate CallExpression at Kotlin line 475");
    }

    pub fn parent_traversal_collects_rss_selections_without_inheriting_client_defers(&self) {
        let plan = build_plan("{ ... @defer(label: \"client\") { foo(id: \"foo-id\") { id child { id } } } }".to_owned(), self.viaduct_schema);
        let root = create_execution_parameters(self.default_root_value, ExecutionStepInfo::new_execution_step_info()::type_(self.query_type)::path(ResultPath::root_path())::build(), plan, ContextMocks::new(self.viaduct_schema, true)::engine_execution_context);
        let foo_field = FieldExecutionHelpers::collect_fields(self.query_type, root)::collected_fields_map::get_value("foo".to_owned());
        let foo_parameters = root.for_field(self.query_type, foo_field).for_object_traversal(foo_field, ObjectEngineResultImpl::new_for_type(self.foo_type), root.local_context, HashMap::new());
        let child_field = FieldExecutionHelpers::collect_fields(self.foo_type, foo_parameters)::collected_fields_map::get_value("child".to_owned());
        let child_parameters = foo_parameters.for_field(self.foo_type, child_field).for_object_traversal(child_field, ObjectEngineResultImpl::new_for_type(self.foo_type), foo_parameters.local_context, HashMap::new());
        let parent_field = collected_foo_field(merged_field("parent".to_owned(), selection_set("fooSpecific".to_owned())), query_plan_selection_set(self.foo_type, "fooSpecific".to_owned()));
        let rss_plan = query_plan_for(self.foo_type, QueryPlan::SelectionSet::new(self.foo_type, parent_field.to_query_plan_fields()));
        let rss_parameters = child_parameters.for_child_plan(rss_plan, self.empty_variables, ChildQueryPlanTarget::current_object_result);
        let parent_field_parameters = rss_parameters.for_field(self.foo_type, parent_field);
        let ancestor = require_not_null(parent_field_parameters.nearest_object_ancestor());
        let parent_parameters = parent_field_parameters.for_parent_field_traversal(parent_field, ancestor, rss_parameters.local_context);
        let result = FieldExecutionHelpers::collect_fields(self.foo_type, parent_parameters);
        assert_same(foo_parameters, ancestor);
        assert_same(ancestor.execution_origin, parent_parameters.execution_origin);
        assert_eq!(vec!["fooSpecific".to_owned()], result.collected_fields_map.keys.to_list());
        assert_null(result.collected_fields_map.get_value("fooSpecific".to_owned()).occurrences.single().defer_usage);
        assert_eq!(vec![], result.new_defer_usages);
    }

    pub fn for_child_plan_derives_current_query_result_and_uses_active_query_engine_result_for_query_plans(&self) {
        let parent_source = map_of(todo!("translate BinaryExpression at Kotlin line 544"));
        let root_value = map_of(todo!("translate BinaryExpression at Kotlin line 545"));
        let parent_plan = query_plan_for(self.query_type);
        let child_plan = query_plan_for(self.query_type, ExecutionAttribution::from_operation("RootQuery".to_owned()));
        let parameters = create_execution_parameters(parent_source, ExecutionStepInfo::new_execution_step_info()::type_(self.query_type)::path(ResultPath::root_path())::build(), parent_plan, ObjectEngineResultImpl::new_for_type(self.foo_type), root_value);
        let target = parameters.target_for_child_plan(child_plan);
        let result = parameters.for_child_plan(child_plan, self.empty_variables, target);
        assert_same(ExecutionOrigin::root, parameters.execution_origin);
        assert_same(parent_plan, parameters.query_plan);
        assert_same(child_plan, result.query_plan);
        assert_not_same(parameters.query_plan, result.query_plan);
        assert_same(ChildQueryPlanTarget::current_query_result, target);
        assert_same(parameters.query_engine_result, result.current_object_engine_result);
        assert_same(parameters.query_engine_result, result.query_engine_result);
        assert_eq!(root_value, result.source);
        assert_eq!(self.query_type, result.execution_step_info.type_);
        assert_eq!(ResultPath::root_path(), result.execution_step_info.path);
        assert_eq!(child_plan.attribution, result.attribution);
        let origin = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 576");
        assert_same(parameters, origin.parameters);
        assert_same(target, origin.target);
    }

    pub fn for_child_plan_derives_current_object_result_and_reuses_field_context_for_object_plans(&self) {
        let parent_source = map_of(todo!("translate BinaryExpression at Kotlin line 583"));
        let child_selection = query_plan_selection_set(self.foo_type, "name".to_owned());
        let parent_plan = query_plan_for(self.foo_type);
        let child_plan = query_plan_for(self.foo_type, child_selection, ExecutionAttribution::from_resolver("FooResolver".to_owned()));
        let foo_merged_field = merged_field("foo".to_owned(), selection_set("id".to_owned()));
        let foo_step_info = execution_step_info_for_field(foo_merged_field);
        let id_merged_field = merged_field("id".to_owned());
        let id_step_info = execution_step_info_for_field(id_merged_field, self.foo_type, foo_step_info);
        let parameters = create_execution_parameters(parent_source, id_step_info, parent_plan, ObjectEngineResultImpl::new_for_type(self.foo_type));
        let target = parameters.target_for_child_plan(child_plan);
        let result = parameters.for_child_plan(child_plan, self.empty_variables, target);
        assert_same(ChildQueryPlanTarget::current_object_result, target);
        assert_same(parent_plan, parameters.query_plan);
        assert_same(child_plan, result.query_plan);
        assert_not_same(parameters.query_plan, result.query_plan);
        assert_same(parameters.current_object_engine_result, result.current_object_engine_result);
        assert_eq!(parent_source, result.source);
        assert_eq!(self.foo_type, result.execution_step_info.type_);
        assert_eq!(ResultPath::root_path()::segment("foo".to_owned()), result.execution_step_info.path);
        assert_eq!(child_selection.to_ast_selection_set().selections, result.execution_step_info.field.single_field.selection_set.selections);
        assert_eq!(child_plan.attribution, result.attribution);
        let origin = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 618");
        assert_same(parameters, origin.parameters);
        assert_same(target, origin.target);
    }

    pub fn for_child_plan_clears_the_parent_plan_field(&self) {
        let root_parameters = create_execution_parameters(self.default_root_value, ExecutionStepInfo::new_execution_step_info()::type_(self.query_type)::path(ResultPath::root_path())::build(), query_plan_for(self.query_type));
        let field_parameters = root_parameters.for_field(self.query_type, collected_foo_field(merged_field("foo".to_owned(), selection_set("id".to_owned()))));
        let child_plan = query_plan_for(self.query_type);
        let result = field_parameters.for_child_plan(child_plan, self.empty_variables, ChildQueryPlanTarget::current_query_result);
        assert_null(result.field);
        assert_same(field_parameters, (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 646")).parameters);
    }

    pub fn explicit_object_result_target_uses_supplied_result_without_replacing_query_context(&self) {
        let completion_result = ObjectEngineResultImpl::new_for_type(self.foo_type);
        let child_plan = query_plan_for(self.foo_type);
        let foo_step_info = execution_step_info_for_field(merged_field("foo".to_owned(), selection_set("id".to_owned())));
        let parameters = create_execution_parameters(self.default_root_value, execution_step_info_for_field(merged_field("id".to_owned()), self.foo_type, foo_step_info), child_plan, ObjectEngineResultImpl::new_for_type(self.foo_type));
        let target = ChildQueryPlanTarget::ExplicitObjectResult::new(completion_result);
        let result = parameters.for_child_plan(child_plan, self.empty_variables, target);
        assert_same(completion_result, result.current_object_engine_result);
        assert_same(parameters.query_engine_result, result.query_engine_result);
        assert_same(parameters.root_engine_result, result.root_engine_result);
        assert_eq!(target, (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 671")).target);
    }

    pub fn for_child_plan_with_resolved_field_object_result_target_switches_to_field_engine_result_for_object_plans(&self) {
        let parent_source = map_of(todo!("translate BinaryExpression at Kotlin line 676"));
        let child_selection = query_plan_selection_set(self.foo_type, "name".to_owned());
        let child_plan = query_plan_for(self.foo_type, child_selection);
        let field_engine_result = ObjectEngineResultImpl::new_for_type(self.foo_type);
        let field_resolution_result = FieldResolutionResult::new(field_engine_result, vec![], CompositeLocalContext::empty, HashMap::new(), map_of(todo!("translate BinaryExpression at Kotlin line 688")));
        let parameters = create_execution_parameters(parent_source, execution_step_info_for_field(merged_field("foo".to_owned(), selection_set("id".to_owned()))), child_plan, ObjectEngineResultImpl::new_for_type(self.foo_type));
        let target = ChildQueryPlanTarget::ResolvedFieldObjectResult::new(field_engine_result, field_resolution_result.original_source);
        let result = parameters.for_child_plan(child_plan, self.empty_variables, target);
        assert_same(field_engine_result, result.current_object_engine_result);
        assert_eq!(field_resolution_result.original_source, result.source);
        assert_eq!(self.foo_type, result.execution_step_info.type_);
        assert_eq!(child_selection.to_ast_selection_set().selections, result.execution_step_info.field.single_field.selection_set.selections);
        let origin = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 712");
        assert_same(parameters, origin.parameters);
        assert_same(target, origin.target);
    }

    pub fn for_child_plan_wraps_selection_set_for_abstract_parent_type(&self) {
        let base_parameters = create_execution_parameters(self.default_root_value, ExecutionStepInfo::new_execution_step_info()::type_(self.query_type)::path(ResultPath::root_path())::build(), query_plan_for(self.query_type));
        let node_selection_set = GJSelectionSet::new_selection_set()::selection(GJInlineFragment::new_inline_fragment()::type_condition(GJTypeName::new("Foo".to_owned()))::selection_set(selection_set("foo".to_owned()))::build())::build();
        let node_merged_field = merged_field("node".to_owned(), node_selection_set);
        let node_type = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 739");
        let node_collected_field = collected_field("node".to_owned(), node_merged_field, QueryPlan::selection_set::empty(node_type));
        let node_field_parameters = base_parameters.for_field(self.query_type, node_collected_field);
        let node_engine_result = ObjectEngineResultImpl::new_for_type(self.foo_type);
        let node_traversal_parameters = node_field_parameters.for_object_traversal(node_collected_field, node_engine_result, node_field_parameters.local_context, map_of(todo!("translate BinaryExpression at Kotlin line 751")));
        let foo_merged_field = merged_field("foo".to_owned());
        let foo_collected_field = collected_field("foo".to_owned(), foo_merged_field);
        let foo_field_parameters = node_traversal_parameters.for_field(self.foo_type, foo_collected_field);
        let child_selection = query_plan_selection_set(self.foo_type, "fooSpecific".to_owned());
        let child_plan = query_plan_for(self.foo_type, child_selection, ExecutionAttribution::from_resolver("FooInterfaceResolver".to_owned()));
        let result = foo_field_parameters.for_child_plan(child_plan, self.empty_variables, ChildQueryPlanTarget::current_object_result);
        let selection_set = todo!("translate CallExpression at Kotlin line 771");
        let inline_fragment = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 774");
        assert_eq!("Foo".to_owned(), todo!("translate SafeQualifiedExpression at Kotlin line 775"));
        assert_eq!(child_selection.to_ast_selection_set().selections, inline_fragment.selection_set.selections);
    }

    pub fn for_child_plan_with_resolved_field_object_result_target_uses_active_query_engine_result_for_root_query_plans(&self) {
        let parent_source = map_of(todo!("translate BinaryExpression at Kotlin line 781"));
        let child_plan = query_plan_for(self.query_type, ExecutionAttribution::from_operation("RootChild".to_owned()));
        let parameters = create_execution_parameters(parent_source, execution_step_info_for_field(merged_field("foo".to_owned(), selection_set("id".to_owned()))), child_plan);
        let field_resolution_result = FieldResolutionResult::new(None, vec![], CompositeLocalContext::empty, HashMap::new(), Any::new());
        let result = parameters.for_child_plan(child_plan, self.empty_variables, ChildQueryPlanTarget::ResolvedFieldObjectResult::new(ObjectEngineResultImpl::new_for_type(self.query_type), field_resolution_result.original_source));
        assert_same(parameters.query_engine_result, result.current_object_engine_result);
        assert_same(parameters.query_engine_result, result.query_engine_result);
        assert_eq!(self.default_root_value, result.source);
        assert_eq!(ResultPath::root_path(), result.execution_step_info.path);
        assert_eq!(self.query_type, result.execution_step_info.type_);
        assert_eq!(child_plan.attribution, result.attribution);
        assert_same(parameters, (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 816")).parameters);
    }

    pub fn for_child_plan_with_isolated_root_result_replaces_root_and_query_constants_for_object_plans(&self) {
        let child_plan = query_plan_for(self.foo_type, query_plan_selection_set(self.foo_type, "name".to_owned()));
        let isolated_root_result = ObjectEngineResultImpl::new_for_type(self.foo_type);
        let isolated_query_result = ObjectEngineResultImpl::new_for_type(self.query_type);
        let parameters = create_execution_parameters(self.default_root_value, todo!("translate CallExpression at Kotlin line 829"), child_plan, ObjectEngineResultImpl::new_for_type(self.query_type), ObjectEngineResultImpl::new_for_type(self.query_type));
        let result = parameters.for_child_plan(child_plan, self.empty_variables, ChildQueryPlanTarget::IsolatedRootResults::new(isolated_root_result, isolated_query_result));
        assert_same(isolated_root_result, result.current_object_engine_result);
        assert_same(isolated_root_result, result.root_engine_result);
        assert_same(isolated_query_result, result.query_engine_result);
        assert_eq!(self.default_root_value, result.source);
        assert_same(parameters, (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 851")).parameters);
    }

    pub fn for_child_plan_with_isolated_root_result_uses_isolated_query_result_for_root_query_plans(&self) {
        let child_plan = query_plan_for(self.query_type);
        let isolated_root_result = ObjectEngineResultImpl::new_for_type(self.query_type);
        let isolated_query_result = ObjectEngineResultImpl::new_for_type(self.query_type);
        let parameters = create_execution_parameters(map_of(todo!("translate BinaryExpression at Kotlin line 862")), execution_step_info_for_field(merged_field("foo".to_owned(), selection_set("id".to_owned()))), child_plan, ObjectEngineResultImpl::new_for_type(self.query_type), ObjectEngineResultImpl::new_for_type(self.query_type));
        let result = parameters.for_child_plan(child_plan, self.empty_variables, ChildQueryPlanTarget::IsolatedRootResults::new(isolated_root_result, isolated_query_result));
        assert_same(isolated_query_result, result.current_object_engine_result);
        assert_same(isolated_root_result, result.root_engine_result);
        assert_same(isolated_query_result, result.query_engine_result);
        assert_eq!(self.default_root_value, result.source);
        assert_eq!(ResultPath::root_path(), result.execution_step_info.path);
        assert_same(parameters, (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 883")).parameters);
    }

    pub fn for_child_plan_reuses_isolated_query_engine_result_for_later_root_query_plans(&self) {
        let child_plan = query_plan_for(self.query_type, ExecutionAttribution::from_operation("RootChild".to_owned()));
        let isolated_root_result = ObjectEngineResultImpl::new_for_type(self.query_type);
        let isolated_query_result = ObjectEngineResultImpl::new_for_type(self.query_type);
        let parameters = create_execution_parameters(map_of(todo!("translate BinaryExpression at Kotlin line 895")), execution_step_info_for_field(merged_field("foo".to_owned(), selection_set("id".to_owned()))), child_plan, ObjectEngineResultImpl::new_for_type(self.query_type));
        let subquery_parameters = parameters.for_child_plan(child_plan, self.empty_variables, ChildQueryPlanTarget::IsolatedRootResults::new(isolated_root_result, isolated_query_result));
        let nested_query_parameters = subquery_parameters.for_child_plan(child_plan, self.empty_variables, subquery_parameters.target_for_child_plan(child_plan));
        assert_same(isolated_query_result, nested_query_parameters.current_object_engine_result);
        assert_same(isolated_root_result, nested_query_parameters.root_engine_result);
        assert_same(isolated_query_result, nested_query_parameters.query_engine_result);
        assert_eq!(self.default_root_value, nested_query_parameters.source);
        assert_eq!(ResultPath::root_path(), nested_query_parameters.execution_step_info.path);
        assert_eq!(self.query_type, nested_query_parameters.execution_step_info.type_);
        assert_same(subquery_parameters, (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 921")).parameters);
    }

    pub fn for_child_plan_preserves_child_plan_attribution(&self) {
        let resolver_attribution = ExecutionAttribution::from_resolver("ChildResolver".to_owned());
        let child_plan = query_plan_for(self.foo_type, query_plan_selection_set(self.foo_type, "name".to_owned()), resolver_attribution);
        let foo_merged_field = merged_field("foo".to_owned(), selection_set("id".to_owned()));
        let foo_step_info = execution_step_info_for_field(foo_merged_field);
        let id_merged_field = merged_field("id".to_owned());
        let id_step_info = execution_step_info_for_field(id_merged_field, self.foo_type, foo_step_info);
        let parameters = create_execution_parameters(self.default_root_value, id_step_info, child_plan, ObjectEngineResultImpl::new_for_type(self.foo_type));
        let result = parameters.for_child_plan(child_plan, self.empty_variables, ChildQueryPlanTarget::current_object_result);
        assert_eq!(resolver_attribution, result.query_plan.attribution);
        assert_eq!(ExecutionAttribution::type_::resolver, todo!("translate SafeQualifiedExpression at Kotlin line 952"));
    }

    pub fn for_child_plan_adds_explicit_query_plan_index_without_changing_constants(&self) {
        let rss = create_rss("Query".to_owned(), "foo".to_owned());
        let indexed_plan = query_plan_for(self.query_type, rss.id);
        let dynamic_plan = query_plan_for(self.query_type, vec![indexed_plan]);
        let parameters = create_execution_parameters(self.default_root_value, execution_step_info_for_field(merged_field("foo".to_owned(), selection_set("id".to_owned()))), query_plan_for(self.foo_type));
        let result = parameters.for_child_plan(dynamic_plan, self.empty_variables, ChildQueryPlanTarget::current_query_result);
        assert_null(parameters.query_plan_index.find(rss.id));
        assert_same(indexed_plan, result.query_plan_index.find(rss.id));
        assert_same(parameters.constants, result.constants);
    }

    pub fn for_field_builds_execution_step_info_for_collected_field(&self) {
        let base_parameters = create_execution_parameters(self.default_root_value, ExecutionStepInfo::new_execution_step_info()::type_(self.query_type)::path(ResultPath::root_path())::build(), query_plan_for(self.query_type));
        let argument_value = "foo-id".to_owned();
        let merged_field = merged_field("foo".to_owned(), selection_set("id".to_owned()), map_of(todo!("translate BinaryExpression at Kotlin line 988")));
        let collected_field = collected_foo_field(merged_field);
        let result = base_parameters.for_field(self.query_type, collected_field);
        assert_same(base_parameters.query_plan, result.query_plan);
        assert_same(base_parameters.current_object_engine_result, result.current_object_engine_result);
        assert_same(collected_field, result.field);
        assert_eq!(ResultPath::root_path()::segment("foo".to_owned()), result.execution_step_info.path);
        assert_same(self.foo_field_definition, result.execution_step_info.field_definition);
        assert_same(self.query_type, result.execution_step_info.object_type);
        assert_same(collected_field.merged_field, result.execution_step_info.field);
        let arguments = result.execution_step_info.arguments;
        assert_eq!(argument_value, arguments["id".to_owned()]);
        assert_same(arguments, result.execution_step_info.arguments);
        assert_same(base_parameters, (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 1003")).parameters);
    }

    pub fn for_field_materialization_updates_selection_context_and_keeps_original_arguments(&self) {
        let schema_sdl = todo!("translate StringTemplateExpression at Kotlin line 1009").trim_indent();
        todo!("translate NamedFunction at Kotlin line 1029");
        let original_parameters = parameters("originalX".to_owned(), 1, "x".to_owned());
        let selection_parameters = parameters("laterX".to_owned(), 2, "y".to_owned());
        let parent_defer = mk_defer("parent".to_owned());
        let child_defer = mk_defer("child".to_owned());
        let usage = DeferUsage::new(child_defer, DeferUsage::new(parent_defer, None));
        let original_field = check_not_null(original_parameters.field).todo!("translate CallExpression at Kotlin line 1062");
        let requested_selection_set = check_not_null(todo!("translate SafeQualifiedExpression at Kotlin line 1065"));
        let materialization_field = FieldExecutionHelpers::with_materialization_selection_set(original_field, original_parameters, requested_selection_set);
        let materialization_plan = selection_parameters.query_plan.copy(requested_selection_set);
        let result = original_parameters.for_field_materialization(materialization_field, materialization_plan, selection_parameters);
        let current_selection = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 1083");
        let enclosing_type_selection = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 1085");
        let enclosing_field = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 1088");
        let enclosing_child_selection = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 1090");
        assert_same(usage, materialization_field.occurrences.single().defer_usage);
        assert_same(requested_selection_set, materialization_field.occurrences.single().field.selection_set);
        assert_eq!("y".to_owned(), current_selection.name);
        assert_eq!("Bar".to_owned(), enclosing_type_selection.type_condition.name);
        assert_eq!("y".to_owned(), enclosing_field.name);
        assert_eq!("y".to_owned(), enclosing_child_selection.name);
        assert_eq!(1, result.execution_step_info.arguments["x".to_owned()]);
        assert_same(original_parameters.source, result.source);
        assert_same(original_parameters.current_object_engine_result, result.current_object_engine_result);
        assert_eq!(selection_parameters.mat_batch_depth + 1, result.mat_batch_depth);
    }

    pub fn nearest_object_ancestor_returns_null_from_request_root(&self) {
        let root_parameters = create_execution_parameters(self.default_root_value, ExecutionStepInfo::new_execution_step_info()::type_(self.query_type)::path(ResultPath::root_path())::build(), query_plan_for(self.query_type));
        assert_null(root_parameters.nearest_object_ancestor());
    }

    pub fn for_object_traversal_updates_state_and_preserves_field_execution_origin(&self) {
        let base_parameters = create_execution_parameters(self.default_root_value, ExecutionStepInfo::new_execution_step_info()::type_(self.query_type)::path(ResultPath::root_path())::build(), query_plan_for(self.query_type));
        let argument_value = "foo-id".to_owned();
        let merged_field = merged_field("foo".to_owned(), selection_set("id".to_owned()), map_of(todo!("translate BinaryExpression at Kotlin line 1129")));
        let collected_field = collected_foo_field(merged_field);
        let field_parameters = base_parameters.for_field(self.query_type, collected_field);
        let next_engine_result = ObjectEngineResultImpl::new_for_type(self.foo_type);
        let updated_local_context = field_parameters.local_context.add_or_update(ExecutionObservabilityContext::new(ExecutionAttribution::from_resolver("FooChild".to_owned())));
        let child_source = map_of(todo!("translate BinaryExpression at Kotlin line 1136"));
        let result = field_parameters.for_object_traversal(collected_field, next_engine_result, updated_local_context, child_source);
        assert_same(field_parameters.query_plan, result.query_plan);
        assert_same(field_parameters.field, result.field);
        assert_same(next_engine_result, result.current_object_engine_result);
        assert_same(updated_local_context, result.local_context);
        assert_eq!(child_source, result.source);
        assert_same(collected_field.selection_set, result.selection_set);
        assert_eq!(field_parameters.execution_step_info.path, result.execution_step_info.path);
        assert_eq!(next_engine_result.type_, unwrap_non_null(result.execution_step_info.type_));
        assert_same(field_parameters, (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 1148")).parameters);
        assert_same(base_parameters, result.nearest_object_ancestor());
    }

    pub fn for_object_traversal_marks_returned_object_as_resolver_output(&self) {
        let dispatcher_registry = todo!("translate CallExpression at Kotlin line 1154");
        let base_parameters = root_parameters(dispatcher_registry, true);
        let foo_field = collected_foo_field(merged_field("foo".to_owned(), selection_set("id".to_owned())));
        let field_parameters = base_parameters.for_field(self.query_type, foo_field);
        let result = field_parameters.for_object_traversal(foo_field, ObjectEngineResultImpl::new_for_type(self.foo_type), field_parameters.local_context, map_of(todo!("translate BinaryExpression at Kotlin line 1166")));
        let output_context = result.local_context.get();
        assert_not_null(output_context);
        assert_eq!(true, todo!("translate SafeQualifiedExpression at Kotlin line 1171"));
    }

    pub fn for_object_traversal_marks_node_object_as_resolver_output(&self) {
        let dispatcher_registry = todo!("translate CallExpression at Kotlin line 1176");
        let base_parameters = root_parameters(dispatcher_registry, true);
        let node_field = collected_field("node".to_owned(), merged_field("node".to_owned(), selection_set("id".to_owned())), QueryPlan::selection_set::empty(todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 1186")));
        let field_parameters = base_parameters.for_field(self.query_type, node_field);
        let node_source = todo!("translate CallExpression at Kotlin line 1189");
        let result = field_parameters.for_object_traversal(node_field, ObjectEngineResultImpl::new_for_type(self.foo_type), field_parameters.local_context, node_source);
        assert_not_null(result.local_context.get());
    }

    pub fn for_object_traversal_preserves_resolver_output_marker_through_nested_unowned_object(&self) {
        let dispatcher_registry = todo!("translate CallExpression at Kotlin line 1205");
        let root_parameters = root_parameters(dispatcher_registry, true);
        let foo_field = collected_foo_field(merged_field("foo".to_owned(), selection_set("child".to_owned())));
        let foo_field_parameters = root_parameters.for_field(self.query_type, foo_field);
        let foo_parameters = foo_field_parameters.for_object_traversal(foo_field, ObjectEngineResultImpl::new_for_type(self.foo_type), foo_field_parameters.local_context, map_of(todo!("translate BinaryExpression at Kotlin line 1217")));
        let resolver_output_context = foo_parameters.local_context.get();
        let child_field = collected_field("child".to_owned(), merged_field("child".to_owned(), selection_set("id".to_owned())), query_plan_selection_set(self.foo_type, "id".to_owned()));
        let child_field_parameters = foo_parameters.for_field(self.foo_type, child_field);
        let result = child_field_parameters.for_object_traversal(child_field, ObjectEngineResultImpl::new_for_type(self.foo_type), child_field_parameters.local_context, map_of(todo!("translate BinaryExpression at Kotlin line 1231")));
        assert_not_null(resolver_output_context);
        assert_same(resolver_output_context, result.local_context.get());
    }

    pub fn for_object_traversal_marks_returned_object_when_field_errors_are_disabled(&self) {
        let dispatcher_registry = todo!("translate CallExpression at Kotlin line 1240");
        let base_parameters = root_parameters(dispatcher_registry, false);
        let foo_field = collected_foo_field(merged_field("foo".to_owned(), selection_set("id".to_owned())));
        let field_parameters = base_parameters.for_field(self.query_type, foo_field);
        let result = field_parameters.for_object_traversal(foo_field, ObjectEngineResultImpl::new_for_type(self.foo_type), field_parameters.local_context, map_of(todo!("translate BinaryExpression at Kotlin line 1255")));
        let output_context = result.local_context.get();
        assert_not_null(output_context);
        assert_eq!(false, todo!("translate SafeQualifiedExpression at Kotlin line 1260"));
        todo!("translate CallExpression at Kotlin line 1261");
        todo!("translate CallExpression at Kotlin line 1262");
    }

    pub fn for_object_traversal_requires_field_execution_parameters(&self) {
        let root_parameters = create_execution_parameters(self.default_root_value, ExecutionStepInfo::new_execution_step_info()::type_(self.query_type)::path(ResultPath::root_path())::build(), query_plan_for(self.query_type));
        let foo_field = collected_foo_field(merged_field("foo".to_owned(), selection_set("id".to_owned())));
        todo!("translate CallExpression at Kotlin line 1277");
    }

    pub fn nearest_object_ancestor_skips_field_execution_scope(&self) {
        let root_parameters = create_execution_parameters(self.default_root_value, ExecutionStepInfo::new_execution_step_info()::type_(self.query_type)::path(ResultPath::root_path())::build(), query_plan_for(self.query_type));
        let foo_field = collected_foo_field(merged_field("foo".to_owned(), selection_set("id".to_owned())));
        let foo_field_parameters = root_parameters.for_field(self.query_type, foo_field);
        let foo_parameters = foo_field_parameters.for_object_traversal(foo_field, ObjectEngineResultImpl::new_for_type(self.foo_type), foo_field_parameters.local_context, map_of(todo!("translate BinaryExpression at Kotlin line 1303")));
        let nested_field = collected_field("foo".to_owned(), merged_field("foo".to_owned()));
        let nested_field_parameters = foo_parameters.for_field(self.foo_type, nested_field);
        assert_same(root_parameters, nested_field_parameters.nearest_object_ancestor());
    }

    pub fn nearest_object_ancestor_skips_child_query_plan_scope(&self) {
        let root_parameters = create_execution_parameters(self.default_root_value, ExecutionStepInfo::new_execution_step_info()::type_(self.query_type)::path(ResultPath::root_path())::build(), query_plan_for(self.query_type));
        let foo_field = collected_foo_field(merged_field("foo".to_owned(), selection_set("id".to_owned())));
        let foo_field_parameters = root_parameters.for_field(self.query_type, foo_field);
        let foo_parameters = foo_field_parameters.for_object_traversal(foo_field, ObjectEngineResultImpl::new_for_type(self.foo_type), foo_field_parameters.local_context, map_of(todo!("translate BinaryExpression at Kotlin line 1327")));
        let nested_field = collected_field("foo".to_owned(), merged_field("foo".to_owned()));
        let nested_field_parameters = foo_parameters.for_field(self.foo_type, nested_field);
        let child_plan_parameters = nested_field_parameters.for_child_plan(query_plan_for(self.foo_type), self.empty_variables, ChildQueryPlanTarget::current_object_result);
        let field_in_child_plan_parameters = child_plan_parameters.for_field(self.foo_type, nested_field);
        assert_same(root_parameters, field_in_child_plan_parameters.nearest_object_ancestor());
    }

    pub fn nearest_object_ancestor_preserves_traversal_through_materialization_child_plan(&self) {
        let root_parameters = create_execution_parameters(self.default_root_value, ExecutionStepInfo::new_execution_step_info()::type_(self.query_type)::path(ResultPath::root_path())::build(), query_plan_for(self.query_type));
        let foo_field = collected_foo_field(merged_field("foo".to_owned(), selection_set("id".to_owned())));
        let foo_field_parameters = root_parameters.for_field(self.query_type, foo_field);
        let foo_parameters = foo_field_parameters.for_object_traversal(foo_field, ObjectEngineResultImpl::new_for_type(self.foo_type), foo_field_parameters.local_context, map_of(todo!("translate BinaryExpression at Kotlin line 1357")));
        let materialization_parameters = foo_parameters.for_child_plan(query_plan_for(self.foo_type), self.empty_variables, ChildQueryPlanTarget::current_object_result);
        assert_same(root_parameters, materialization_parameters.nearest_object_ancestor());
    }

    pub fn for_parent_field_traversal_reuses_nearest_object_ancestor_execution_origin(&self) {
        let base_parameters = create_execution_parameters(self.default_root_value, ExecutionStepInfo::new_execution_step_info()::type_(self.query_type)::path(ResultPath::root_path())::build(), query_plan_for(self.query_type));
        let collected_field = collected_foo_field(merged_field("foo".to_owned(), selection_set("id".to_owned())));
        let field_parameters = base_parameters.for_field(self.query_type, collected_field);
        let child_engine_result = ObjectEngineResultImpl::new_for_type(self.foo_type);
        let child_source = map_of(todo!("translate BinaryExpression at Kotlin line 1381"));
        let child_parameters = field_parameters.for_object_traversal(collected_field, child_engine_result, field_parameters.local_context, child_source);
        let parent_field_parameters = child_parameters.for_field(self.foo_type, collected_field);
        let ancestor = require_not_null(parent_field_parameters.nearest_object_ancestor());
        let result = parent_field_parameters.for_parent_field_traversal(collected_field, ancestor, child_parameters.local_context);
        assert_same(ancestor.current_object_engine_result, result.current_object_engine_result);
        assert_same(ancestor.source, result.source);
        assert_eq!(ancestor.execution_origin, result.execution_origin);
    }

    pub fn build_data_fetching_environment_updates_query_engine_result_in_local_context(&self) {
        let root_engine_result = ObjectEngineResultImpl::new_for_type(self.query_type);
        let stale_query_engine_result = ObjectEngineResultImpl::new_for_type(self.query_type);
        let active_query_engine_result = ObjectEngineResultImpl::new_for_type(self.query_type);
        let current_object_engine_result = ObjectEngineResultImpl::new_for_type(self.query_type);
        let extant_local_context = self.default_local_context.add_or_update(EngineResultLocalContext::new(root_engine_result, ObjectEngineResultImpl::new_for_type(self.foo_type), stale_query_engine_result, mockk(), mockk()));
        let base_parameters = create_execution_parameters(self.default_root_value, ExecutionStepInfo::new_execution_step_info()::type_(self.query_type)::path(ResultPath::root_path())::build(), query_plan_for(self.query_type), current_object_engine_result, extant_local_context, active_query_engine_result, root_engine_result);
        let collected_field = collected_foo_field(merged_field("foo".to_owned(), selection_set("id".to_owned())));
        let field_parameters = base_parameters.for_field(self.query_type, collected_field);
        let dfe = FieldExecutionHelpers::build_data_fetching_environment(field_parameters, collected_field, current_object_engine_result);
        let local_context = dfe.get_local_context_for_type();
        assert_same(current_object_engine_result, todo!("translate SafeQualifiedExpression at Kotlin line 1435"));
        assert_same(active_query_engine_result, todo!("translate SafeQualifiedExpression at Kotlin line 1436"));
        assert_same(root_engine_result, todo!("translate SafeQualifiedExpression at Kotlin line 1437"));
    }

    pub fn query_rooted_child_plan_keeps_shadow_loader_scope_in_dfe_local_context(&self) {
        let production_engine_execution_context = check_not_null(self.default_local_context.get());
        let root_parameters = create_execution_parameters(self.default_root_value, ExecutionStepInfo::new_execution_step_info()::type_(self.query_type)::path(ResultPath::root_path())::build(), query_plan_for(self.query_type), production_engine_execution_context);
        let collected_field = collected_foo_field(merged_field("foo".to_owned(), selection_set("id".to_owned())));
        let shadow_parameters = root_parameters.for_field(self.query_type, collected_field).for_shadow_field_execution(EmptyCoroutineContext);
        let query_rss_parameters = shadow_parameters.for_child_plan(query_plan_for(self.query_type), self.empty_variables, ChildQueryPlanTarget::current_query_result).for_field(self.query_type, collected_field);
        let dfe = FieldExecutionHelpers::build_data_fetching_environment(query_rss_parameters, collected_field, query_rss_parameters.current_object_engine_result);
        let shadow_context = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 1470");
        let local_context = check_not_null(dfe.get_local_context_for_type());
        assert_not_same(production_engine_execution_context.field_data_loaders, shadow_context.field_data_loaders);
        assert_same(shadow_context.field_data_loaders, local_context.field_data_loaders, "DFE context views must use the same shadow field-loader scope".to_owned());
    }

    pub fn for_child_plan_throws_when_plan_type_is_not_an_object(&self) {
        let interface_plan = query_plan_for(GraphQLInterfaceType::new_interface()::name("Node".to_owned())::todo!("translate CallExpression at Kotlin line 1489")::build());
        let parameters = create_execution_parameters(self.default_root_value, ExecutionStepInfo::new_execution_step_info()::type_(self.query_type)::path(ResultPath::root_path())::build(), interface_plan);
        todo!("translate CallExpression at Kotlin line 1501");
    }

    pub fn for_child_plan_with_resolved_field_object_result_throws_when_plan_type_is_not_an_object(&self) {
        let interface_plan = query_plan_for(GraphQLInterfaceType::new_interface()::name("Node".to_owned())::todo!("translate CallExpression at Kotlin line 1515")::build());
        let parameters = create_execution_parameters(self.default_root_value, execution_step_info_for_field(merged_field("foo".to_owned(), selection_set("id".to_owned()))), interface_plan);
        let field_resolution_result = FieldResolutionResult::new(ObjectEngineResultImpl::new_for_type(self.foo_type), vec![], CompositeLocalContext::empty, HashMap::new(), Any::new());
        todo!("translate CallExpression at Kotlin line 1531");
    }

    fn root_collection_parameters(&self, plan: QueryPlan, incremental_execution_enabled: bool) -> ExecutionParameters { create_execution_parameters(self.default_root_value, ExecutionStepInfo::new_execution_step_info()::type_(self.query_type)::path(ResultPath::root_path())::build(), plan, ContextMocks::new(self.viaduct_schema, incremental_execution_enabled)::engine_execution_context) }

    fn create_execution_parameters(&self, source: Option<KotlinAny>, execution_step_info: ExecutionStepInfo, query_plan: QueryPlan, current_object_engine_result: ObjectEngineResultImpl, local_context: CompositeLocalContext, root_value: KotlinAny, query_engine_result: ObjectEngineResultImpl, root_engine_result: ObjectEngineResultImpl, root_execution_job: Job, coroutine_context: CoroutineContext, engine_execution_context: EngineExecutionContext) -> ExecutionParameters {
        let execution_context = execution_context(root_value, local_context);
        let constants = ExecutionParameters::Constants::new(execution_context, root_engine_result, todo!("translate LambdaExpression at Kotlin line 1577"), coroutine_context, mockk());
        return ExecutionParameters::new(engine_execution_context, constants, current_object_engine_result, query_engine_result, self.empty_variables, query_plan, query_plan.index, local_context, source, execution_step_info, query_plan.selection_set, ErrorAccumulator::new());
    }

    fn root_parameters(&self, dispatcher_registry: DispatcherRegistry, missing_field_errors_enabled: bool) -> ExecutionParameters {
        let engine_execution_context = ContextMocks::new(self.viaduct_schema, dispatcher_registry, if missing_field_errors_enabled {
// REVIEW excluded engine selector:             MockFlagManager::create(FlagManager::flags::enable_resolver_output_missing_field_errors);
        } else {
            MockFlagManager::disabled;
        })::engine_execution_context;
        return create_execution_parameters(self.default_root_value, ExecutionStepInfo::new_execution_step_info()::type_(self.query_type)::path(ResultPath::root_path())::build(), query_plan_for(self.query_type), engine_execution_context);
    }

    fn execution_context(&self, root_value: Option<KotlinAny>, local_context: CompositeLocalContext) -> ExecutionContext {
        let gql_context = GraphQLContext::new_context()::of(todo!("translate ClassLiteralExpression at Kotlin line 1629").java, LegacyCoercingInputInterceptor::migrates_values())::build();
        let instrumentation = mockk(true);
        let execution_context = mockk(true);
        todo!("translate BinaryExpression at Kotlin line 1633");
        todo!("translate BinaryExpression at Kotlin line 1634");
        todo!("translate BinaryExpression at Kotlin line 1635");
        todo!("translate BinaryExpression at Kotlin line 1636");
        todo!("translate BinaryExpression at Kotlin line 1637");
        todo!("translate BinaryExpression at Kotlin line 1638");
        todo!("translate BinaryExpression at Kotlin line 1639");
        todo!("translate BinaryExpression at Kotlin line 1640");
        return execution_context;
    }

    fn query_plan_for(&self, type_: GraphQLOutputType, selection_set: SelectionSet, attribution: Option<ExecutionAttribution>, child_plans: Vec<QueryPlan>, required_selection_set_id: Option<Id>) -> QueryPlan { QueryPlan::new(selection_set, QueryPlan::fragments::empty, vec![], child_plans.todo!("translate CallExpression at Kotlin line 1656"), child_plans.todo!("translate CallExpression at Kotlin line 1657"), attribution, QueryPlanExecutionCondition::always_execute, vec![], required_selection_set_id) }

    fn query_plan_selection_set(&self, type_: GraphQLCompositeType, fields: String) -> SelectionSet { QueryPlan::SelectionSet::new(type_, fields.todo!("translate CallExpression at Kotlin line 1670")) }

    fn execution_step_info_for_field(&self, field: MergedField, field_container: GraphQLOutputType, parent: Option<ExecutionStepInfo>) -> ExecutionStepInfo {
        let container_type = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 1687");
        let field_name = field.single_field.name;
        let field_definition = todo!("translate CallExpression at Kotlin line 1689");
        let path = if parent != None {
            parent.path.segment(field_name);
        } else {
            ResultPath::root_path()::segment(field_name);
        };
        return ExecutionStepInfo::new_execution_step_info()::type_(field_definition.type_)::field_definition(field_definition)::field_container(container_type)::field(field)::path(path)::parent_info(parent)::build();
    }

    fn merged_field(&self, name: String, selection_set: Option<GJSelectionSet>, arguments: HashMap<String, String>) -> MergedField {
        let field_builder = GJField::new_field(name);
        field_builder.arguments(arguments.todo!("translate CallExpression at Kotlin line 1715"));
        todo!("translate SafeQualifiedExpression at Kotlin line 1722");
        return MergedField::new_merged_field(field_builder.build())::build();
    }

    fn selection_set(&self, fields: String) -> GJSelectionSet {
        let builder = GJSelectionSet::new_selection_set();
        fields.todo!("translate CallExpression at Kotlin line 1728");
        return builder.build();
    }

    fn collected_foo_field(&self, merged_field: MergedField, selection_set: SelectionSet) -> CollectedField { mk_collected_field(merged_field.name, selection_set, merged_field, vec![], FieldTypeChildPlans::empty, self.schema) }

    fn collected_field(&self, response_key: String, merged_field: MergedField, selection_set: Option<SelectionSet>) -> CollectedField { mk_collected_field(response_key, selection_set, merged_field, vec![], FieldTypeChildPlans::empty, self.schema) }
}
