// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/execution/MatHelpers.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::resolution_policy::ResolutionPolicy;
use crate::has_resolver::HasResolver;
use crate::mat_source::MatSource;
use crate::key_tree::KeyTree;
use crate::key_tree::KeyTreeFilter;
use crate::mat::Mat;
use crate::mat_result::MatResult;
use crate::object_engine_result::ObjectEngineResult;
use crate::mat_source::supplies_field;
use vd_shared_errors::exceptions::TenantException;
use vd_shared_utils::identity_keys::IdentityPair;

// Kotlin line 37
pub fn key_tree(receiver: QueryPlan, parameters: ExecutionParameters, output_selection_set_filter: KeyTreeFilter) -> KeyTree { key_tree(parameters, parameters.selection_set, parameters.current_object_engine_result.type_).filter(output_selection_set_filter).without_empty_type_branches() }

// Kotlin line 54
pub fn key_tree(receiver: QueryPlan, parameters: ExecutionParameters, field: CollectedField, output_selection_set_filter: KeyTreeFilter) -> KeyTree { todo!("translate SafeQualifiedExpression at Kotlin line 65").unwrap_or_else(|| KeyTree::empty) }

// Kotlin line 73
#[derive(Debug, Clone, PartialEq)]
pub struct ResolvedField {
    pub field_definition: GraphQLFieldDefinition,
    pub arguments: HashMap<String, Option<KotlinAny>>,
}

impl ResolvedField {
    pub fn new(field_definition: GraphQLFieldDefinition, arguments: HashMap<String, Option<KotlinAny>>) -> Self {
        Self { field_definition, arguments }
    }
}

// Kotlin line 79
pub fn resolve_field(receiver: CollectedField, parameters: ExecutionParameters, parent_type: GraphQLObjectType) -> ResolvedField { resolve_field(parameters.graph_ql_schema, parent_type, parameters.coerced_variables, parameters.execution_context.graph_ql_context, parameters.execution_context.locale) }

// Kotlin line 92
pub fn resolve_field(receiver: CollectedField, schema: GraphQLSchema, parent_type: GraphQLObjectType, variables: CoercedVariables, graph_ql_context: GraphQLContext, locale: Locale) -> ResolvedField {
    let field_definition = Introspection::get_field_def(schema, parent_type, field_name);
    return ResolvedField::new(field_definition, FieldExecutionHelpers::resolve_field_arguments(schema.code_registry, field_definition, merged_field, variables, graph_ql_context, locale));
}

// Kotlin line 116
pub fn key_tree(receiver: QueryPlan, parameters: ExecutionParameters, selection_set: SelectionSet, projection_type: Option<GraphQLObjectType>) -> KeyTree {
    let schema = parameters.engine_execution_context.active_schema;
    let builder = if todo!("translate BinaryExpression at Kotlin line 123") {
        parameters.constants.key_tree_builders.builder_for(self, schema, parameters);
    } else {
        KeyTreeBuilder::new(self, schema, QueryPlanFilterCtx::new(parameters));
    };
    return builder.build(selection_set, projection_type);
}

// Kotlin line 131
pub fn key_tree(receiver: QueryPlan, schema: EngineSchema, context: QueryPlanFilterCtx, selection_set: SelectionSet, projection_type: Option<GraphQLObjectType>) -> KeyTree { KeyTreeBuilder::new(self, schema, context)::build(selection_set, projection_type) }

// Kotlin line 139
pub struct KeyTreeBuilders {
    builders: Inferred,
}

impl KeyTreeBuilders {
    pub fn new() -> Self {
        Self { builders: ConcurrentHashMap::new() }
    }

    pub fn builder_for(&self, plan: QueryPlan, schema: EngineSchema, parameters: ExecutionParameters) -> KeyTreeBuilder {
        let context = parameters.engine_execution_context;
        let key = Key::new(plan, parameters.coerced_variables, schema, context.field_rss_origin_filtering_kill_switch_enabled, context.incremental_execution_enabled);
        todo!("translate SafeQualifiedExpression at Kotlin line 159");
        let builder = KeyTreeBuilder::new(plan, schema, QueryPlanFilterCtx::new(parameters));
        if self.builders.len() >= MAX_BUILDERS { return builder };
        return self.builders.put_if_absent(key, builder).unwrap_or_else(|| builder);
    }
}

pub struct KeyTreeBuilders_Key {
    pub plan: QueryPlan,
    pub variables: CoercedVariables,
    pub schema: EngineSchema,
    pub field_rss_origin_filtering_kill_switch_enabled: bool,
    pub incremental_execution_enabled: bool,
}

impl KeyTreeBuilders_Key {
    pub fn new(plan: QueryPlan, variables: CoercedVariables, schema: EngineSchema, field_rss_origin_filtering_kill_switch_enabled: bool, incremental_execution_enabled: bool) -> Self {
        Self { plan, variables, schema, field_rss_origin_filtering_kill_switch_enabled, incremental_execution_enabled }
    }

    pub fn equals(&self, other: Option<KotlinAny>) -> bool { todo!("translate IsExpression at Kotlin line 174") && todo!("translate BinaryExpression at Kotlin line 174") && todo!("translate BinaryExpression at Kotlin line 174") && todo!("translate BinaryExpression at Kotlin line 174") && self.field_rss_origin_filtering_kill_switch_enabled == other.field_rss_origin_filtering_kill_switch_enabled && self.incremental_execution_enabled == other.incremental_execution_enabled }

    pub fn hash_code(&self) -> i32 { 31 * System::identity_hash_code(self.plan) + System::identity_hash_code(self.variables) }
}

pub struct KeyTreeBuilders_Companion {
    pub max_builders: i32,
}

impl KeyTreeBuilders_Companion {
    pub fn new() -> Self {
        Self { max_builders: 256 }
    }
}

// Kotlin line 186
pub struct KeyTreeBuilder {
    plan: QueryPlan,
    schema: EngineSchema,
    context: QueryPlanFilterCtx,
    merged_selections: Inferred,
    built: Inferred,
}

impl KeyTreeBuilder {
    pub fn new(plan: QueryPlan, schema: EngineSchema, context: QueryPlanFilterCtx) -> Self {
        Self { plan, schema, context, merged_selections: ConcurrentHashMap::new(), built: ConcurrentHashMap::new() }
    }

    pub fn build(&self, selection_set: SelectionSet, projection_type: Option<GraphQLObjectType>) -> KeyTree {
        let key = IdentityPair::new(selection_set, projection_type.unwrap_or_else(|| selection_set.parent_type));
        todo!("translate SafeQualifiedExpression at Kotlin line 203");
        let tree = build_uncached(selection_set, projection_type);
        return self.built.put_if_absent(key, tree).unwrap_or_else(|| tree);
    }

    fn build_uncached(&self, selection_set: SelectionSet, projection_type: Option<GraphQLObjectType>) -> KeyTree {
        let composite = projection_type.unwrap_or_else(|| selection_set.parent_type);
        let fields_by_type = HashMap::new();
        todo!("translate ForExpression at Kotlin line 214");
        return KeyTree::new(fields_by_type);
    }

    fn child_selections(&self, field: CollectedField) -> Option<SelectionSet> {
        if field.occurrences.len() == 1 { return field.selection_set };
        let selections = field.occurrences.todo!("translate CallExpression at Kotlin line 228");
        if selections.is_empty() { return None };
        todo!("translate CallExpression at Kotlin line 230");
        return self.merged_selections.todo!("translate CallExpression at Kotlin line 232");
    }

    fn key_tree_for_type(&self, selection_set: SelectionSet, type_: GraphQLObjectType) -> HashMap<Key, KeyTree> {
        let collected = self.context.collect_fields(self.context.schema, selection_set, self.context.variables, type_, self.plan.fragments, self.context.field_rss_origin_filtering_kill_switch_enabled, self.context.incremental_execution_enabled, None);
        let fields = HashMap::new();
        todo!("translate ForExpression at Kotlin line 259");
        return fields;
    }
}

pub struct KeyTreeBuilder_SelectionIdentities {
    selections: Vec<SelectionSet>,
}

impl KeyTreeBuilder_SelectionIdentities {
    pub fn new(selections: Vec<SelectionSet>) -> Self {
        Self { selections }
    }

    pub fn hash_code(&self) -> i32 { self.selections.todo!("translate CallExpression at Kotlin line 237") }

    pub fn equals(&self, other: Option<KotlinAny>) -> bool { todo!("translate IsExpression at Kotlin line 240") && self.selections.len() == other.selections.len() && self.selections.indices.todo!("translate CallExpression at Kotlin line 241") }
}

// Kotlin line 275
fn has_conditionally_excluded_selection_for_type(receiver: QueryPlan, schema: EngineSchema, context: QueryPlanFilterCtx, selection_set: SelectionSet, type_: GraphQLObjectType) -> bool { ExecutionSelectionSet::create(schema, type_.name, selection_set, fragments, context.variables.to_map(), context.graph_ql_context, context.locale, self, context.field_rss_origin_filtering_kill_switch_enabled, context.collect_fields)::conditionally_excluded_result_keys()::is_not_empty() }

// Kotlin line 295
pub fn mk_embedded_mat_source(parameters: ExecutionParameters, field: CollectedField, member_type: GraphQLObjectType, member_indices: Vec<i32>, resolution_policy: ResolutionPolicy) -> Option<MatSource> {
    if !parameters.engine_execution_context.mat_resolution_enabled { return None };
    let parent_source = parameters.current_object_engine_result.mat_source.unwrap_or_else(|| return None);
    let parent_managed = parent_source.field_resolution_policy == ResolutionPolicy::parent_managed;
    if parent_managed && resolution_policy == ResolutionPolicy::standard { return None };
    let parent_type = parameters.execution_step_info.object_type;
    let dispatcher = parameters.engine_execution_context.dispatcher_registry.get_field_resolver_dispatcher(parent_type.name, field.field_name);
    if dispatcher != None && !parent_managed && !parent_source.supplies_field(parent_type, field.field_name) { return None };
    return MatSource::Embedded::new(parameters.current_object_engine_result, Segment::new(member_type, FieldExecutionHelpers::build_oer_key_for_field(parameters, field), member_indices), resolution_policy);
}

// Kotlin line 328
pub fn is_field_mat_backed(parameters: ExecutionParameters, field: CollectedField, effective_data: Option<KotlinAny>) -> bool {
    if !parameters.engine_execution_context.mat_resolution_enabled { return false };
    let parent_policy = todo!("translate SafeQualifiedExpression at Kotlin line 334").unwrap_or_else(|| parameters.resolution_policy);
    if parent_policy == ResolutionPolicy::parent_managed { return false };
    if todo!("translate IsExpression at Kotlin line 336") { return false };
    let parent_type = parameters.execution_step_info.object_type;
    if todo!("translate SafeQualifiedExpression at Kotlin line 340") == true { return false };
    return parameters.engine_execution_context.is_field_mat_eligible(todo!("translate BinaryExpression at Kotlin line 341"));
}

// Kotlin line 344
pub fn is_node_mat_backed(parameters: ExecutionParameters, field_type: GraphQLObjectType) -> bool {
    if !parameters.engine_execution_context.mat_resolution_enabled { return false };
    let dispatcher = parameters.engine_execution_context.dispatcher_registry.get_node_resolver_dispatcher(field_type.name).unwrap_or_else(|| return false);
    return dispatcher.is_selective;
}

// Kotlin line 356
pub fn materialization_plan(selection_parameters: ExecutionParameters, key_tree: KeyTree) -> QueryPlan {
    let materialization_shape = key_tree.without_empty_type_branches();
    let plan = selection_parameters.query_plan.filter_to(materialization_shape, QueryPlanFilterCtx::new(selection_parameters), selection_parameters.selection_set, selection_parameters.current_object_engine_result.type_);
    let projected = plan.key_tree(selection_parameters, plan.selection_set, selection_parameters.current_object_engine_result.type_);
    let missing = materialization_shape - projected;
    todo!("translate CallExpression at Kotlin line 375");
    return plan.copy(vec![], vec![]);
}

// Kotlin line 386
pub fn require_materialized_not_null<T>(value: Option<T>, message: Box<dyn Fn() -> String>) -> T { value.unwrap_or_else(|| todo!("map exception to Result at Kotlin line 389")) }

// Kotlin line 391
pub fn materialization_exception(message: String, parameters: Option<ExecutionParameters>, cause: Option<KotlinError>) -> RuntimeException {
    if todo!("translate IsExpression at Kotlin line 396") { return cause };
    return InternalEngineException::wrap_with_path_and_location(IllegalStateException::new(message, cause), todo!("translate SafeQualifiedExpression at Kotlin line 400").unwrap_or_else(|| ResultPath::root_path()), todo!("translate SafeQualifiedExpression at Kotlin line 401").unwrap_or_else(|| SourceLocation::empty));
}

// Kotlin line 405
pub fn failed_result_for(receiver: Mat, key_tree: KeyTree, parameters: ExecutionParameters, cause: KotlinError) -> MatResult {
    let attributed_cause = UnwrapExceptionUtil::unwrap_exception(cause, todo!("translate CallableReferenceExpression at Kotlin line 410"));
    let unwrapped_cause = UnwrapExceptionUtil::unwrap_exception_for_error(attributed_cause);
    let failure = todo!("translate WhenExpression at Kotlin line 413");
    return MatResult::new(key_tree, Result::failure(failure));
}

// Kotlin line 436
pub struct FieldOutputSelectionSetFilter {
    pub has_resolver: HasResolver,
}

impl FieldOutputSelectionSetFilter {
    pub fn new(has_resolver: HasResolver) -> Self {
        Self { has_resolver }
    }

    pub fn invoke(&self, type_: GraphQLObjectType, key: Key, top_level: bool) -> Result { todo!("translate WhenExpression at Kotlin line 444") }
}

// Kotlin line 451
pub struct ParentManagedReadTraversalFilter {
    pub covered: KeyTree,
}

impl ParentManagedReadTraversalFilter {
    pub fn new(covered: KeyTree) -> Self {
        Self { covered }
    }

    pub fn invoke(&self, type_: GraphQLObjectType, key: Key, top_level: bool) -> Result { if top_level && self.covered.contains_key(type_, key) { KEEP_WITHOUT_CHILDREN } else { KEEP_AND_RECURSE } }
}

// Kotlin line 461
pub struct NodeOutputSelectionSetFilter {
    pub has_resolver: HasResolver,
}

impl NodeOutputSelectionSetFilter {
    pub fn new(has_resolver: HasResolver) -> Self {
        Self { has_resolver }
    }

    pub fn invoke(&self, type_: GraphQLObjectType, key: Key, top_level: bool) -> Result { todo!("translate WhenExpression at Kotlin line 469") }
}

// Kotlin line 477
pub fn node_initial_resolution_filter() -> Inferred { todo!("translate CallExpression at Kotlin line 481") }
