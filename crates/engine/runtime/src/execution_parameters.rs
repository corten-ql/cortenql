// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/execution/ExecutionParameters.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::caller::Caller;
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::execution_attribution::ExecutionAttribution;
use vd_engine_api::node_engine_object_data::NodeEngineObjectData;
use vd_engine_api::resolution_policy::ResolutionPolicy;
use vd_engine_api::coordinate::gj;
use vd_engine_api::viaduct_modern_gj_instrumentation::ViaductModernGJInstrumentation;
use crate::engine_execution_context_impl::EngineExecutionContextImpl;
use crate::object_engine_result_impl::ObjectEngineResultImpl;
use crate::composite_local_context::CompositeLocalContext;
use crate::composite_local_context::skip_query_plan_cache;
use crate::execution_observability_context::ExecutionObservabilityContext;
use crate::resolver_output_context::ResolverOutputContext;
use vd_shared_utils::logger_property::logger;

// Kotlin line 47
pub trait ChildQueryPlanTarget {

}

pub struct ChildQueryPlanTarget_CurrentObjectResult {

}

impl ChildQueryPlanTarget_CurrentObjectResult {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct ChildQueryPlanTarget_CurrentQueryResult {

}

impl ChildQueryPlanTarget_CurrentQueryResult {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct ChildQueryPlanTarget_ExplicitObjectResult {
    pub result: ObjectEngineResultImpl,
}

impl ChildQueryPlanTarget_ExplicitObjectResult {
    pub fn new(result: ObjectEngineResultImpl) -> Self {
        Self { result }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ChildQueryPlanTarget_IsolatedRootResults {
    pub root_result: ObjectEngineResultImpl,
    pub query_result: ObjectEngineResultImpl,
}

impl ChildQueryPlanTarget_IsolatedRootResults {
    pub fn new(root_result: ObjectEngineResultImpl, query_result: ObjectEngineResultImpl) -> Self {
        Self { root_result, query_result }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ChildQueryPlanTarget_ResolvedFieldObjectResult {
    pub object_result: ObjectEngineResultImpl,
    pub source: Option<KotlinAny>,
}

impl ChildQueryPlanTarget_ResolvedFieldObjectResult {
    pub fn new(object_result: ObjectEngineResultImpl, source: Option<KotlinAny>) -> Self {
        Self { object_result, source }
    }
}

// Kotlin line 86
pub trait ExecutionOrigin {

}

pub struct ExecutionOrigin_Root {

}

impl ExecutionOrigin_Root {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct ExecutionOrigin_Field {
    pub parameters: ExecutionParameters,
}

impl ExecutionOrigin_Field {
    pub fn new(parameters: ExecutionParameters) -> Self {
        Self { parameters }
    }
}

pub struct ExecutionOrigin_ObjectTraversal {
    pub parameters: ExecutionParameters,
}

impl ExecutionOrigin_ObjectTraversal {
    pub fn new(parameters: ExecutionParameters) -> Self {
        Self { parameters }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ExecutionOrigin_ChildQueryPlan {
    pub parameters: ExecutionParameters,
    pub target: ChildQueryPlanTarget,
}

impl ExecutionOrigin_ChildQueryPlan {
    pub fn new(parameters: ExecutionParameters, target: ChildQueryPlanTarget) -> Self {
        Self { parameters, target }
    }
}

// Kotlin line 116
#[derive(Debug, Clone, PartialEq)]
pub struct ExecutionParameters {
    engine_execution_context: EngineExecutionContext,
    pub constants: Constants,
    pub current_object_engine_result: ObjectEngineResultImpl,
    pub query_engine_result: ObjectEngineResultImpl,
    pub coerced_variables: CoercedVariables,
    pub query_plan: QueryPlan,
    pub query_plan_index: QueryPlanIndex,
    pub local_context: CompositeLocalContext,
    pub source: Option<KotlinAny>,
    pub execution_step_info: ExecutionStepInfo,
    pub selection_set: SelectionSet,
    pub error_accumulator: ErrorAccumulator,
    pub defer_usage_set: HashSet<DeferUsage>,
    pub defer_map: DeferMap,
    pub execution_origin: ExecutionOrigin,
    pub field: Option<CollectedField>,
    pub bypass_checks_during_completion: bool,
    pub resolution_policy: ResolutionPolicy,
    pub attribution: Option<ExecutionAttribution>,
    pub mat_batch_depth: i32,
    pub is_shadow_field_execution: bool,
    pub is_child_plan: bool,
    caller: Option<Caller>,
    pub path: ResultPath,
    pub execution_context_with_local_context: ExecutionContext,
    pub execution_context: ExecutionContext,
    pub graph_ql_schema: GraphQLSchema,
    pub instrumentation: ViaductModernGJInstrumentation,
    pub root_engine_result: ObjectEngineResultImpl,
    pub gj_parameters: ExecutionStrategyParameters,
    pub engine_execution_context: EngineExecutionContext,
    own_field_resolver_caller: Option<Caller>,
    current_node_resolver_caller: Option<Caller>,
    pub caller: Option<Caller>,
}

impl ExecutionParameters {
    pub fn new(engine_execution_context: EngineExecutionContext, constants: Constants, current_object_engine_result: ObjectEngineResultImpl, query_engine_result: ObjectEngineResultImpl, coerced_variables: CoercedVariables, query_plan: QueryPlan, query_plan_index: QueryPlanIndex, local_context: CompositeLocalContext, source: Option<KotlinAny>, execution_step_info: ExecutionStepInfo, selection_set: SelectionSet, error_accumulator: ErrorAccumulator, defer_usage_set: HashSet<DeferUsage>, defer_map: DeferMap, execution_origin: ExecutionOrigin, field: Option<CollectedField>, bypass_checks_during_completion: bool, resolution_policy: ResolutionPolicy, attribution: Option<ExecutionAttribution>, mat_batch_depth: i32, is_shadow_field_execution: bool, is_child_plan: bool, caller: Option<Caller>) -> Self {
        Self { engine_execution_context, constants, current_object_engine_result, query_engine_result, coerced_variables, query_plan, query_plan_index, local_context, source, execution_step_info, selection_set, error_accumulator, defer_usage_set, defer_map, execution_origin, field, bypass_checks_during_completion, resolution_policy, attribution, mat_batch_depth, is_shadow_field_execution, is_child_plan, caller, path: execution_step_info.path, execution_context_with_local_context: todo!("derive property at Kotlin line 202"), execution_context: constants.execution_context, graph_ql_schema: constants.execution_context.graph_ql_schema, instrumentation: constants.instrumentation, root_engine_result: constants.root_engine_result, gj_parameters: ExecutionStrategyParameters::new_parameters()::fields(empty_merged_selection_set)::source(source)::local_context(local_context)::non_null_field_validator(NonNullableFieldValidator::new(self.execution_context))::execution_step_info(execution_step_info)::path(self.path)::field(todo!("translate SafeQualifiedExpression at Kotlin line 231"))::build(), engine_execution_context: todo!("derive property at Kotlin line 234"), own_field_resolver_caller: todo!("derive property at Kotlin line 252"), current_node_resolver_caller: todo!("derive property at Kotlin line 274"), caller: todo!("derive property at Kotlin line 297") }
    }

    pub fn with_caller(&self, caller: Option<Caller>) -> ExecutionParameters { if caller == None { self } else { copy(caller) } }

    pub fn with_new_defer_map(&self, defer_map: DeferMap) -> ExecutionParameters { if todo!("translate BinaryExpression at Kotlin line 250") { self } else { copy(defer_map) } }

    fn resolver_caller(&self, parent: ExecutionParameters) -> Option<Caller> {
        if todo!("translate SafeQualifiedExpression at Kotlin line 325") != ExecutionAttribution::type_::resolver {
            return None;
        };
        return parent.own_field_resolver_caller;
    }

    fn field_execution_scope_supplier(&self) -> Supplier<FieldExecutionScope> { todo!("translate CallExpression at Kotlin line 332") }

    pub fn with_query_plan_index(&self, new_query_plan_index: QueryPlanIndex) -> ExecutionParameters { if todo!("translate BinaryExpression at Kotlin line 347") {
        self;
    } else {
        copy(new_query_plan_index);
    } }

    pub fn launch_on_root_scope(&self, block: Inferred) -> Inferred { self.constants.launch_on_root_scope(block) }

    pub fn async_on_root_scope<T>(&self, block: Inferred) -> Inferred { self.constants.async_on_root_scope(block) }

    pub fn nearest_object_ancestor(&self) -> Option<ExecutionParameters> { todo!("translate WhenExpression at Kotlin line 377") }

    pub fn for_field(&self, object_type: GraphQLObjectType, field: CollectedField) -> ExecutionParameters {
        let coord = todo!("translate BinaryExpression at Kotlin line 415");
        let field_def = self.execution_context.graph_ql_schema.get_field_definition(coord.gj);
        let path = path.segment(field.response_key);
        let merged_field = field.merged_field;
        let execution_step_info = FieldExecutionHelpers::create_execution_step_info(self.graph_ql_schema.code_registry, self.execution_context, self.coerced_variables, merged_field, path, execution_step_info, field_def, object_type);
        return copy(self.current_object_engine_result, self.coerced_variables, field, execution_step_info, ExecutionOrigin::Field::new(self), self.resolution_policy);
    }

    pub fn for_field_materialization(&self, field: CollectedField, materialization_plan: QueryPlan, selection_parameters: ExecutionParameters) -> ExecutionParameters {
        todo!("translate CallExpression at Kotlin line 447");
        let original_parent_step_info = check_not_null(self.execution_step_info.parent);
        let parent_step_info = todo!("translate SafeQualifiedExpression at Kotlin line 452").unwrap_or_else(|| original_parent_step_info);
        let materialization_step_info = ExecutionStepInfo::new_execution_step_info(self.execution_step_info)::field(field.merged_field)::parent_info(parent_step_info)::build();
        return copy(selection_parameters.coerced_variables, field, materialization_plan, materialization_plan.selection_set, materialization_step_info, selection_parameters.mat_batch_depth + 1);
    }

    pub fn for_shadow_field_execution(&self, coroutine_context: CoroutineContext) -> ExecutionParameters {
        todo!("translate CallExpression at Kotlin line 491");
        todo!("translate CallExpression at Kotlin line 494");
        let shadow_root_result = ObjectEngineResultImpl::new_for_type(self.root_engine_result.type_);
        let shadow_query_result = if todo!("translate BinaryExpression at Kotlin line 500") {
            shadow_root_result;
        } else {
            ObjectEngineResultImpl::new_for_type(self.query_engine_result.type_);
        };
        let shadow_current_object_result = todo!("translate WhenExpression at Kotlin line 505");
        let shadow_context = self.engine_execution_context.as_impl().fork_for_shadow_execution();
        return copy(shadow_context, self.constants.copy(shadow_root_result, todo!("translate LambdaExpression at Kotlin line 516"), coroutine_context), shadow_current_object_result, shadow_query_result, self.local_context.add_or_update(shadow_context), ErrorAccumulator::new(), true, 0);
    }

    pub fn target_for_child_plan(&self, child_plan: QueryPlan) -> ChildQueryPlanTarget {
        let object_type = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 530").unwrap_or_else(|| todo!("map exception to Result at Kotlin line 531"));
        return if object_type == self.execution_context.graph_ql_schema.query_type {
            ChildQueryPlanTarget::current_query_result;
        } else {
            ChildQueryPlanTarget::current_object_result;
        };
    }

    pub fn child_plan_variable_resolution_target(&self, child_plan: QueryPlan, target: ChildQueryPlanTarget) -> ChildPlanExecutionTarget {
        let execution_target = child_plan_execution_target(child_plan, target);
        let variable_current_object_engine_result = todo!("translate WhenExpression at Kotlin line 550");
        return execution_target.copy(variable_current_object_engine_result);
    }

    pub fn for_child_plan(&self, child_plan: QueryPlan, variables: CoercedVariables, target: ChildQueryPlanTarget) -> ExecutionParameters {
        let execution_target = child_plan_execution_target(child_plan, target);
        let object_type = execution_target.object_type;
        let is_root_query_query_plan = execution_target.is_root_query_query_plan;
        let new_constants = todo!("translate WhenExpression at Kotlin line 568");
        let child_source = if is_root_query_query_plan {
            self.execution_context.get_root();
        } else {
            todo!("translate WhenExpression at Kotlin line 579");
        };
        let parent_step_info = todo!("translate WhenExpression at Kotlin line 585");
        return build_child_parameters(child_plan, variables, is_root_query_query_plan, object_type, execution_target.current_object_engine_result, execution_target.query_engine_result, child_source, parent_step_info, new_constants, target);
    }

    fn child_plan_execution_target(&self, child_plan: QueryPlan, target: ChildQueryPlanTarget) -> ChildPlanExecutionTarget {
        let object_type = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 609").unwrap_or_else(|| todo!("map exception to Result at Kotlin line 610"));
        let is_root_query_query_plan = object_type == self.execution_context.graph_ql_schema.query_type;
        let child_query_engine_result = todo!("translate WhenExpression at Kotlin line 613");
        let child_current_object_engine_result = todo!("translate WhenExpression at Kotlin line 618");
        return ChildPlanExecutionTarget::new(object_type, is_root_query_query_plan, child_current_object_engine_result, child_query_engine_result);
    }

    fn build_child_parameters(&self, child_plan: QueryPlan, variables: CoercedVariables, is_root_query_query_plan: bool, object_type: GraphQLObjectType, new_current_object_engine_result: ObjectEngineResultImpl, new_query_engine_result: ObjectEngineResultImpl, source: Option<KotlinAny>, parent_field_step_info: Option<ExecutionStepInfo>, new_constants: Constants, target: ChildQueryPlanTarget) -> ExecutionParameters {
        let child_execution_step_info = if is_root_query_query_plan {
            ExecutionStepInfo::new_execution_step_info()::type_(object_type)::path(ResultPath::root_path())::parent_info(None)::build();
        } else {
            todo!("translate CallExpression at Kotlin line 655");
            let esi_builder = ExecutionStepInfo::new_execution_step_info(parent_field_step_info)::type_(object_type);
            if parent_field_step_info.field != None {
                let parent_merged_field = parent_field_step_info.field;
                let parent_field_type = todo!("translate SafeQualifiedExpression at Kotlin line 661");
                let requires_inline_fragment = todo!("translate IsExpression at Kotlin line 662");
                let updated_selection_set: GJSelectionSet = if requires_inline_fragment {
                    GJSelectionSet::new_selection_set()::selection(GJInlineFragment::new_inline_fragment()::type_condition(GJTypeName::new(object_type.name))::selection_set(child_plan.selection_set.to_ast_selection_set())::build())::build();
                } else {
                    child_plan.selection_set.to_ast_selection_set();
                };
                let updated_fields = parent_merged_field.fields.todo!("translate CallExpression at Kotlin line 679");
                let updated_merged_field = MergedField::new_merged_field(updated_fields)::add_deferred_executions(parent_merged_field.deferred_executions)::build();
                esi_builder.field(updated_merged_field);
            };
            esi_builder.build();
        };
        let local_context = if is_root_query_query_plan {
            let operation_local_context = self.execution_context.get_local_context();
            if self.is_shadow_field_execution {
                operation_local_context.add_or_update(todo!("translate CallExpression at Kotlin line 697"));
            } else {
                operation_local_context;
            };
        } else {
            local_context;
        };
        let new_index = if todo!("translate BinaryExpression at Kotlin line 708") {
            self.query_plan_index + child_plan.index;
        } else {
            self.query_plan_index;
        };
        return copy(new_constants, variables, child_plan, new_index, child_plan.selection_set, HashSet::new(), HashMap::new(), ErrorAccumulator::new(), child_execution_step_info, new_current_object_engine_result, new_query_engine_result, local_context, source, None, ExecutionOrigin::ChildQueryPlan::new(self, target), child_plan.attribution, true);
    }

    pub fn for_object_traversal(&self, field: CollectedField, engine_result: ObjectEngineResultImpl, local_context: CompositeLocalContext, source: Option<KotlinAny>, resolution_policy: ResolutionPolicy) -> ExecutionParameters {
        todo!("translate CallExpression at Kotlin line 763");
        return copy(engine_result, self.coerced_variables, self.execution_step_info.change_type_with_preserved_non_null(engine_result.type_), todo!("translate SafeQualifiedExpression at Kotlin line 773").unwrap_or_else(|| local_context), source, todo!("translate CallExpression at Kotlin line 776"), ExecutionOrigin::ObjectTraversal::new(self), todo!("translate SafeQualifiedExpression at Kotlin line 778").unwrap_or_else(|| resolution_policy));
    }

    fn resolver_output_context(&self, field: CollectedField, source: Option<KotlinAny>) -> Option<ResolverOutputContext> {
        let dispatcher_registry = self.engine_execution_context.dispatcher_registry;
        let is_resolver_output = if todo!("translate IsExpression at Kotlin line 788") {
            dispatcher_registry.get_node_resolver_dispatcher(source.type_.name) != None;
        } else {
            dispatcher_registry.get_field_resolver_dispatcher(self.execution_step_info.object_type.name, field.field_name) != None;
        };
        return if is_resolver_output {
            ResolverOutputContext::new(self.engine_execution_context.resolver_output_missing_field_reporter, self.engine_execution_context.resolver_output_missing_field_errors_enabled);
        } else {
            None;
        };
    }

    pub fn for_parent_field_traversal(&self, field: CollectedField, parent_parameters: ExecutionParameters, local_context: CompositeLocalContext, resolution_policy: ResolutionPolicy) -> ExecutionParameters { copy(parent_parameters.current_object_engine_result, self.execution_step_info.change_type_with_preserved_non_null(parent_parameters.current_object_engine_result.type_), local_context, parent_parameters.source, todo!("translate CallExpression at Kotlin line 823"), parent_parameters.execution_origin, resolution_policy) }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ExecutionParameters_ChildPlanExecutionTarget {
    pub object_type: GraphQLObjectType,
    pub is_root_query_query_plan: bool,
    pub current_object_engine_result: ObjectEngineResultImpl,
    pub query_engine_result: ObjectEngineResultImpl,
}

impl ExecutionParameters_ChildPlanExecutionTarget {
    pub fn new(object_type: GraphQLObjectType, is_root_query_query_plan: bool, current_object_engine_result: ObjectEngineResultImpl, query_engine_result: ObjectEngineResultImpl) -> Self {
        Self { object_type, is_root_query_query_plan, current_object_engine_result, query_engine_result }
    }
}

pub struct ExecutionParameters_Factory {
    query_plan_factory: QueryPlanFactory,
}

impl ExecutionParameters_Factory {
    pub fn new(query_plan_factory: QueryPlanFactory) -> Self {
        Self { query_plan_factory }
    }

    pub async fn from_execution_strategy_context_and_parameters(&self, engine_execution_context: EngineExecutionContextImpl, execution_context: ExecutionContext, parameters: ExecutionStrategyParameters, root_engine_result: ObjectEngineResultImpl, query_engine_result: ObjectEngineResultImpl, supervisor_scope_factory: Box<dyn Fn(CoroutineContext) -> CoroutineScope>, field_completer: FieldCompleter) -> ExecutionParameters {
        let plan_attribution = ExecutionAttribution::from_operation(execution_context.operation_definition.name);
        todo!("translate DestructuringDeclaration at Kotlin line 867");
        log.debug(format!("Built QueryPlan in {}", duration));
        let current_coroutine_context = current_coroutine_context();
        let constants = Constants::new(execution_context, root_engine_result, supervisor_scope_factory, current_coroutine_context, field_completer, engine_execution_context.incremental_execution_enabled && !query_plan.contains_defer_directive);
        return ExecutionParameters::new(engine_execution_context, constants, root_engine_result, query_engine_result, execution_context.coerced_variables, query_plan, query_plan.index, execution_context.get_root(), execution_context.get_local_context(), parameters.execution_step_info, query_plan.selection_set, ErrorAccumulator::new(), plan_attribution);
    }
}

pub struct ExecutionParameters_Factory_Companion {
    log: Inferred,
}

impl ExecutionParameters_Factory_Companion {
    pub fn new() -> Self {
        Self { log: todo!("derive property at Kotlin line 842") }
    }
}

pub struct ExecutionParameters_Companion {
    empty_merged_selection_set: Inferred,
}

impl ExecutionParameters_Companion {
    pub fn new() -> Self {
        Self { empty_merged_selection_set: MergedSelectionSet::new_merged_selection_set()::build() }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ExecutionParameters_Constants {
    pub execution_context: ExecutionContext,
    pub root_engine_result: ObjectEngineResultImpl,
    pub supervisor_scope_factory: Box<dyn Fn(CoroutineContext) -> CoroutineScope>,
    pub root_coroutine_context: CoroutineContext,
    pub field_completer: FieldCompleter,
    pub ensure_id: EnsureID,
    pub wait_for_fields_without_defer: bool,
    pub collect_fields: CollectFields,
    pub default_collect_subfields: Inferred,
    pub cached_collect_subfields: Inferred,
    pub key_tree_builders: KeyTreeBuilders,
    pub instrumentation: ViaductModernGJInstrumentation,
}

impl ExecutionParameters_Constants {
    pub fn new(execution_context: ExecutionContext, root_engine_result: ObjectEngineResultImpl, supervisor_scope_factory: Box<dyn Fn(CoroutineContext) -> CoroutineScope>, root_coroutine_context: CoroutineContext, field_completer: FieldCompleter, ensure_id: EnsureID, wait_for_fields_without_defer: bool) -> Self {
        Self { execution_context, root_engine_result, supervisor_scope_factory, root_coroutine_context, field_completer, ensure_id, wait_for_fields_without_defer, collect_fields: CollectFields::cached(), default_collect_subfields: CollectSubfields::default(self.collect_fields), cached_collect_subfields: CollectSubfields::cached(self.default_collect_subfields), key_tree_builders: KeyTreeBuilders::new(), instrumentation: if todo!("translate IsExpression at Kotlin line 969") {
        ViaductModernGJInstrumentation::from_standard_instrumentation(execution_context.instrumentation);
    } else {
        todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 972");
    } }
    }

    pub fn launch_on_root_scope(&self, block: Inferred) -> Inferred { supervisor_scope_factory(self.root_coroutine_context).todo!("translate CallExpression at Kotlin line 958") }

    pub fn async_on_root_scope<T>(&self, block: Inferred) -> Inferred { supervisor_scope_factory(self.root_coroutine_context).async_(block) }
}
