// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/execution/CollectFields.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_schema::EngineSchema;
use crate::constraints::Constraints;
use vd_shared_graphql::value_extensions::raw_value;
use vd_shared_utils::masked_set::MaskedSet;

// Kotlin line 29
#[derive(Debug, Clone, PartialEq)]
pub struct FieldDetails {
    pub field: Field,
    pub defer_usage: Option<DeferUsage>,
}

impl FieldDetails {
    pub fn new(field: Field, defer_usage: Option<DeferUsage>) -> Self {
        Self { field, defer_usage }
    }
}

// Kotlin line 32
pub type CollectedFieldsMap = HashMap<String, CollectedField>;

// Kotlin line 35
pub struct CollectedField {
    pub occurrences: Vec<FieldDetails>,
    schema: GraphQLSchema,
    pub response_key: String,
    pub field_name: String,
    pub alias: Option<String>,
    pub source_location: SourceLocation,
    pub child_plans: Vec<FieldChildPlan>,
    pub field_type_child_plans: FieldTypeChildPlans,
    pub collected_field_metadata: Option<FieldMetadata>,
    pub merged_field: MergedField,
    pub selection_set: Option<SelectionSet>,
}

impl CollectedField {
    pub fn new(occurrences: Vec<FieldDetails>, schema: GraphQLSchema) -> Self {
        Self { occurrences, schema, response_key: todo!("derive property at Kotlin line 40"), field_name: todo!("derive property at Kotlin line 41"), alias: todo!("derive property at Kotlin line 42"), source_location: todo!("derive property at Kotlin line 43"), child_plans: todo!("derive property at Kotlin line 44"), field_type_child_plans: todo!("derive property at Kotlin line 45"), collected_field_metadata: todo!("derive property at Kotlin line 46"), merged_field: todo!("derive property at Kotlin line 48"), selection_set: todo!("derive property at Kotlin line 52") }
    }

    pub fn with_occurrences(&self, occurrences: Vec<FieldDetails>) -> CollectedField { CollectedField::new(occurrences, self.schema) }

    pub fn to_query_plan_fields(&self) -> Vec<Field> { self.occurrences.todo!("translate CallExpression at Kotlin line 72") }

    pub fn to_string(&self) -> String { AstPrinter::print_ast(self.merged_field.single_field) }
}

// Kotlin line 77
pub trait CollectFields {
    fn invoke(&self, schema: EngineSchema, selection_set: SelectionSet, variables: CoercedVariables, parent_type: GraphQLObjectType, fragments: Fragments, field_rss_origin_filtering_kill_switch_enabled: bool, incremental_execution_enabled: bool, defer_usage: Option<DeferUsage>) -> Result;
}

#[derive(Debug, Clone, PartialEq)]
pub struct CollectFields_Result {
    pub collected_fields_map: CollectedFieldsMap,
    pub new_defer_usages: Vec<DeferUsage>,
    pub enabled_defer: Option<Directive>,
    has_deferred_fields: bool,
}

impl CollectFields_Result {
    pub fn new(collected_fields_map: CollectedFieldsMap, new_defer_usages: Vec<DeferUsage>, enabled_defer: Option<Directive>) -> Self {
        Self { collected_fields_map, new_defer_usages, enabled_defer, has_deferred_fields: todo!("derive property at Kotlin line 95") }
    }

    pub fn requires_execution_plan(&self, parent_defer_usages: HashSet<DeferUsage>) -> bool { parent_defer_usages.is_not_empty() || self.new_defer_usages.is_not_empty() || self.has_deferred_fields }
}

pub struct CollectFields_Companion {
    pub default: CollectFields,
}

impl CollectFields_Companion {
    pub fn new() -> Self {
        Self { default: DefaultCollectFields }
    }

    pub fn cached(&self, underlying: CollectFields) -> CollectFields { CachedCollectFields::new(underlying) }
}

// Kotlin line 122
pub struct DefaultCollectFields {

}

impl DefaultCollectFields {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn invoke(&self, schema: EngineSchema, selection_set: SelectionSet, variables: CoercedVariables, parent_type: GraphQLObjectType, fragments: Fragments, field_rss_origin_filtering_kill_switch_enabled: bool, incremental_execution_enabled: bool, defer_usage: Option<DeferUsage>) -> Result {
        let result = collect(State::new(schema.schema, HashMap::new(), selection_set.selections, HashMap::new(), fragments, Constraints::Ctx::new(variables, MaskedSet::new(vec![parent_type])), parent_type, if incremental_execution_enabled { defer_usage } else { None }), variables, field_rss_origin_filtering_kill_switch_enabled, incremental_execution_enabled);
        return CollectFields::Result::new(result.acc, result.new_defer_usages, result.enabled_defer);
    }

    fn collect(&self, state: State, variables: CoercedVariables, field_rss_origin_filtering_kill_switch_enabled: bool, incremental_execution_enabled: bool) -> State {
        let visited_fragments = state.spread_fragments.todo!("translate CallExpression at Kotlin line 184").to_mutable_map();
        let acc = linked_map_of();
        let new_defer_usages = vec![];
        let mut enabled_defer: Option<Directive> = None;
        let queue = ArrayDeque::new(state.pending.todo!("translate CallExpression at Kotlin line 194"));
        todo!("translate WhileExpression at Kotlin line 196");
        return state.copy(acc.todo!("translate CallExpression at Kotlin line 279"), vec![], visited_fragments, new_defer_usages, enabled_defer);
    }

    fn fragment_defer_usage(&self, directive: Option<Directive>, parent_defer_usage: Option<DeferUsage>, variables: CoercedVariables, incremental_execution_enabled: bool) -> Option<DeferUsage> {
        if !incremental_execution_enabled { return None };
        if directive == None { return parent_defer_usage };
        let label = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 296");
        return DeferUsage::new(Defer::new(label, directive), parent_defer_usage);
    }

    fn is_root_type(&self, schema: GraphQLSchema) -> Inferred { self == schema.query_type || self == schema.mutation_type || self == schema.subscription_type }
}

#[derive(Debug, Clone, PartialEq)]
pub struct DefaultCollectFields_State {
    pub schema: GraphQLSchema,
    pub acc: CollectedFieldsMap,
    pub pending: Vec<Selection>,
    pub spread_fragments: HashMap<String, HashSet<Option<Defer>>>,
    pub fragments: Fragments,
    pub constraints_ctx: Ctx,
    pub parent_type: GraphQLObjectType,
    pub defer_usage: Option<DeferUsage>,
    pub new_defer_usages: Vec<DeferUsage>,
    pub enabled_defer: Option<Directive>,
}

impl DefaultCollectFields_State {
    pub fn new(schema: GraphQLSchema, acc: CollectedFieldsMap, pending: Vec<Selection>, spread_fragments: HashMap<String, HashSet<Option<Defer>>>, fragments: Fragments, constraints_ctx: Ctx, parent_type: GraphQLObjectType, defer_usage: Option<DeferUsage>, new_defer_usages: Vec<DeferUsage>, enabled_defer: Option<Directive>) -> Self {
        Self { schema, acc, pending, spread_fragments, fragments, constraints_ctx, parent_type, defer_usage, new_defer_usages, enabled_defer }
    }

    pub fn fragment_def(&self, name: String) -> FragmentDefinition { todo!("translate CallExpression at Kotlin line 164") }

    pub fn constrained_types(&self) -> Inferred { todo!("translate SafeQualifiedExpression at Kotlin line 166") }
}

#[derive(Debug, Clone, PartialEq)]
pub struct DefaultCollectFields_PendingSelection {
    pub selection: Selection,
    pub defer_usage: Option<DeferUsage>,
}

impl DefaultCollectFields_PendingSelection {
    pub fn new(selection: Selection, defer_usage: Option<DeferUsage>) -> Self {
        Self { selection, defer_usage }
    }
}

// Kotlin line 306
fn argument_value(receiver: Directive, name: String, variables: CoercedVariables) -> Option<KotlinAny> { todo!("translate SafeQualifiedExpression at Kotlin line 309") }

// Kotlin line 311
pub struct CachedCollectFields {
    underlying: CollectFields,
    map: Inferred,
    collection_variable_names_by_selection_set: Inferred,
}

impl CachedCollectFields {
    pub fn new(underlying: CollectFields) -> Self {
        Self { underlying, map: ConcurrentHashMap::new(), collection_variable_names_by_selection_set: ConcurrentHashMap::new() }
    }

    pub fn invoke(&self, schema: EngineSchema, selection_set: SelectionSet, variables: CoercedVariables, parent_type: GraphQLObjectType, fragments: Fragments, field_rss_origin_filtering_kill_switch_enabled: bool, incremental_execution_enabled: bool, defer_usage: Option<DeferUsage>) -> Result {
        let key = CollectKey::new(parent_type, selection_set, collection_variable_values(selection_set, variables, parent_type, fragments), incremental_execution_enabled, if incremental_execution_enabled { defer_usage } else { None });
        return self.map[key].unwrap_or_else(|| self.map.todo!("translate CallExpression at Kotlin line 376"));
    }

    fn collection_variable_values(&self, selection_set: SelectionSet, variables: CoercedVariables, parent_type: GraphQLObjectType, fragments: Fragments) -> HashMap<String, Option<KotlinAny>> {
        let names = selection_set.collection_variable_names(parent_type, fragments);
        return if names.is_empty() { HashMap::new() } else { names.todo!("translate CallExpression at Kotlin line 397") };
    }

    fn collection_variable_names(&self, parent_type: GraphQLObjectType, fragments: Fragments) -> HashSet<String> { CollectionVariableNamesKey::new(parent_type, self, fragments)::todo!("translate CallExpression at Kotlin line 432") }

    fn find_collection_variable_names(&self, parent_type: GraphQLObjectType, fragments: Fragments) -> HashSet<String> { todo!("translate CallExpression at Kotlin line 450") }

    fn add_collection_variable_names(&self, references: Vec<SelectionVariableReference>) {
        references.todo!("translate CallExpression at Kotlin line 462");
    }

    fn for_each_variable_references_visible_to_collection(&self, parent_type: GraphQLObjectType, fragments: Fragments, visit: Box<dyn Fn(Vec<SelectionVariableReference>, Option<Directive>) -> ()>) {
        let ctx = Constraints::Ctx::new(None, MaskedSet::new(vec![parent_type]));
        let visited_fragments = HashSet::new();
        let queue = ArrayDeque::new(selections);
        todo!("translate WhileExpression at Kotlin line 478");
    }

    fn is_dropped_for(&self, ctx: Ctx) -> bool { constraints.solve(ctx) == Constraints::resolution::drop }
}

pub struct CachedCollectFields_CollectKey {
    pub parent_type: GraphQLObjectType,
    pub selection_set: SelectionSet,
    pub variables: HashMap<String, Option<KotlinAny>>,
    pub incremental_execution_enabled: bool,
    pub defer_usage: Option<DeferUsage>,
}

impl CachedCollectFields_CollectKey {
    pub fn new(parent_type: GraphQLObjectType, selection_set: SelectionSet, variables: HashMap<String, Option<KotlinAny>>, incremental_execution_enabled: bool, defer_usage: Option<DeferUsage>) -> Self {
        Self { parent_type, selection_set, variables, incremental_execution_enabled, defer_usage }
    }

    pub fn equals(&self, other: Option<KotlinAny>) -> bool {
        if todo!("translate BinaryExpression at Kotlin line 336") { return true };
        if todo!("translate IsExpression at Kotlin line 337") { return false };
        return todo!("translate BinaryExpression at Kotlin line 338") && todo!("translate BinaryExpression at Kotlin line 339") && self.variables == other.variables && self.incremental_execution_enabled == other.incremental_execution_enabled && todo!("translate BinaryExpression at Kotlin line 342");
    }

    pub fn hash_code(&self) -> i32 {
        let a = System::identity_hash_code(self.parent_type);
        let b = System::identity_hash_code(self.selection_set);
        return (((31 * a + b) * 31 + self.variables.hash_code()) * 31 + self.incremental_execution_enabled.hash_code()) * 31 + System::identity_hash_code(self.defer_usage);
    }
}

pub struct CachedCollectFields_CollectionVariableNamesKey {
    pub parent_type: GraphQLObjectType,
    pub selection_set: SelectionSet,
    pub fragments: Fragments,
}

impl CachedCollectFields_CollectionVariableNamesKey {
    pub fn new(parent_type: GraphQLObjectType, selection_set: SelectionSet, fragments: Fragments) -> Self {
        Self { parent_type, selection_set, fragments }
    }

    pub fn equals(&self, other: Option<KotlinAny>) -> bool {
        if todo!("translate BinaryExpression at Kotlin line 406") { return true };
        if todo!("translate IsExpression at Kotlin line 407") { return false };
        return todo!("translate BinaryExpression at Kotlin line 408") && todo!("translate BinaryExpression at Kotlin line 409") && todo!("translate BinaryExpression at Kotlin line 410");
    }

    pub fn hash_code(&self) -> i32 {
        let a = System::identity_hash_code(self.parent_type);
        let b = System::identity_hash_code(self.selection_set);
        let c = System::identity_hash_code(self.fragments);
        return (31 * a + b) * 31 + c;
    }
}
