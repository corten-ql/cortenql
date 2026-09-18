// Draft only. Source core/shared/graphql/src/main/kotlin/viaduct/graphql/utils/ValueExtensions.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 36
pub fn raw_value(receiver: Value<KotlinAny>, variables: HashMap<String, Option<KotlinAny>>) -> Option<KotlinAny> { todo!("translate WhenExpression at Kotlin line 37") }

// Kotlin line 54
pub fn collect_variable_references(receiver: AbstractNode<KotlinAny>) -> HashSet<String> {
    let visitor = todo!("translate ObjectLiteralExpression at Kotlin line 55");
    Traverser::todo!("translate CallExpression at Kotlin line 65")::traverse(self, visitor);
    return visitor.variable_references;
}

// Kotlin line 70
pub fn collect_variable_references(receiver: ParsedSelections) -> HashSet<String> { selections.collect_variable_references_following_fragments(fragment_map) }

// Kotlin line 72
pub fn collect_variable_references_following_fragments(receiver: Node<KotlinAny>, fragment_map: HashMap<String, FragmentDefinition>) -> HashSet<String> {
    let references = HashSet::new();
    let visited_fragments = HashSet::new();
    todo!("translate NamedFunction at Kotlin line 77");
    visit(self);
    return references;
}

// Kotlin line 91
pub struct UnrecognizedValueTypeException {
    pub message: Option<String>,
    pub cause: Option<KotlinError>,
}

impl UnrecognizedValueTypeException {
    pub fn new(message: Option<String>, cause: Option<KotlinError>) -> Self {
        Self { message, cause }
    }
}

// Kotlin line 96
#[derive(Debug, Clone, PartialEq)]
pub struct VariableUsageInfo {
    pub type_: GraphQLInputType,
    pub has_default_value: bool,
    pub context_string: String,
}

impl VariableUsageInfo {
    pub fn new(type_: GraphQLInputType, has_default_value: bool, context_string: String) -> Self {
        Self { type_, has_default_value, context_string }
    }
}

// Kotlin line 112
pub fn collect_all_variable_usages(receiver: AbstractNode<KotlinAny>, schema: GraphQLSchema, type_name: String, fragment_definitions: HashMap<String, FragmentDefinition>) -> HashMap<String, HashSet<VariableUsageInfo>> {
    let root_parent_type = todo!("translate CallExpression at Kotlin line 124");
    let visitor = VariableUsageInfoVisitor::new(schema);
    ViaductQueryTraverser::new_query_traverser()::schema(schema)::root(todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 133"))::root_parent_type(root_parent_type)::fragments_by_name(fragment_definitions)::options(QueryTraversalOptions::default_options()::coerce_field_arguments(false))::build()::visit_post_order(visitor);
    return visitor.get_usages();
}

// Kotlin line 143
pub fn collect_variable_usages(receiver: AbstractNode<KotlinAny>, schema: GraphQLSchema, variable_name: String, type_name: String, fragment_definitions: HashMap<String, FragmentDefinition>) -> HashSet<VariableUsageInfo> { collect_all_variable_usages(schema, type_name, fragment_definitions)[variable_name].unwrap_or_else(|| HashSet::new()) }

// Kotlin line 159
pub fn collect_variable_definitions(receiver: AbstractNode<KotlinAny>, schema: GraphQLSchema, type_name: String, fragment_definitions: HashMap<String, FragmentDefinition>) -> Vec<VariableDefinition> { collect_all_variable_usages(schema, type_name, fragment_definitions).todo!("translate CallExpression at Kotlin line 173") }

// Kotlin line 182
pub fn combine_input_types(type1: GraphQLInputType, type2: GraphQLInputType) -> GraphQLInputType {
    let type1_unwrapped = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 199");
    let type2_unwrapped = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 200");
    let result_inner = todo!("translate WhenExpression at Kotlin line 202");
    return if todo!("translate IsExpression at Kotlin line 221") || todo!("translate IsExpression at Kotlin line 221") {
        GraphQLNonNull::non_null(result_inner);
    } else {
        result_inner;
    };
}

// Kotlin line 228
fn to_ast_type(receiver: GraphQLType) -> Type<KotlinAny> { todo!("translate WhenExpression at Kotlin line 232") }
