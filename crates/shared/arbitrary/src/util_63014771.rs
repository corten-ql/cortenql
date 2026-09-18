// Draft only. Source core/shared/arbitrary/src/main/kotlin/viaduct/arbitrary/graphql/util.kt
use std::collections::{HashMap, HashSet};
use crate::config::Config;
use crate::config::ConfigKey;
use crate::random_source_ext::sample_weight;
use vd_engine_wiring::schema_factory::SchemaFactory;
use vd_engine_api::coordinate::Coordinate;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::coordinate::gj;
use vd_shared_graphql::graph_ql_oss_extensions::all_children;

// Kotlin line 44
pub fn non_conflicting(receiver: HashSet<GraphQLInterfaceType>) -> HashSet<GraphQLInterfaceType> {
    todo!("translate NamedFunction at Kotlin line 45");
    let sets = loop_(HashMap::new(), HashMap::new(), self);
    let non_overlapping = sets.todo!("translate CallExpression at Kotlin line 107");
    return non_overlapping.values.to_set();
}

// Kotlin line 118
pub fn builtin_scalars() -> HashMap<String, GraphQLScalarType> { vec![Scalars::graph_ql_boolean, Scalars::graph_qlid, Scalars::graph_ql_int, Scalars::graph_ql_float, Scalars::graph_ql_string].todo!("translate CallExpression at Kotlin line 125") }

// Kotlin line 127
pub fn builtin_scalar_names() -> HashSet<String> { builtin_scalars.keys }

// Kotlin line 130
pub fn builtin_directives() -> HashMap<String, GraphQLDirective> { vec![Directives::defer_directive, Directives::deprecated_directive, Directives::experimental_disable_error_propagation_directive, Directives::include_directive, Directives::one_of_directive, Directives::skip_directive, Directives::specified_by_directive].todo!("translate CallExpression at Kotlin line 139") }

// Kotlin line 141
pub fn builtin_directive_names() -> HashSet<String> { builtin_directives.keys }

// Kotlin line 144
pub fn viaduct_default_names() -> HashSet<String> { set_of("Node".to_owned()) + DefaultDirective::values()::todo!("translate CallExpression at Kotlin line 145") }

// Kotlin line 147
pub fn is_non_default_name(receiver: String) -> bool { !starts_with("__".to_owned()) && todo!("translate BinaryExpression at Kotlin line 147") }

// Kotlin line 149
pub fn as_schema_type(receiver: Type<KotlinAny>, schema: EngineSchema) -> GraphQLType { as_schema_type(schema.schema) }

// Kotlin line 152
pub fn as_schema_type(receiver: Type<KotlinAny>, schema: GraphQLSchema) -> GraphQLType { todo!("translate WhenExpression at Kotlin line 154") }

// Kotlin line 162
pub fn as_ast_type(receiver: GraphQLType) -> Type<KotlinAny> { todo!("translate WhenExpression at Kotlin line 164") }

// Kotlin line 174
pub fn as_viaduct_schema() -> EngineSchema { todo!("property initialization at Kotlin line 174") }

// Kotlin line 178
pub fn as_schema() -> GraphQLSchema { todo!("property initialization at Kotlin line 178") }

// Kotlin line 181
pub fn as_document() -> Document { todo!("property initialization at Kotlin line 181") }

// Kotlin line 192
pub fn execution_input_comparator() -> Comparator<ExecutionInput> { Comparator::todo!("translate CallExpression at Kotlin line 200") }

// Kotlin line 202
pub fn document_comparator() -> Comparator<Document> { Comparator::todo!("translate CallExpression at Kotlin line 204") }

// Kotlin line 206
pub fn maybe_throw_resolver_exception(cfg: Config, key: ConfigKey<f64>, rs: RandomSource) {
    if rs.sample_weight(cfg[key]) {
        todo!("map exception to Result at Kotlin line 213");
    };
}

// Kotlin line 217
pub fn objects() -> Vec<GraphQLObjectType> { todo!("property initialization at Kotlin line 217") }

// Kotlin line 228
pub fn object_coordinates() -> HashSet<Coordinate> { todo!("property initialization at Kotlin line 228") }

// Kotlin line 232
pub fn composite_type_names() -> HashSet<TypeOrFieldCoordinate> { todo!("property initialization at Kotlin line 232") }

// Kotlin line 243
pub fn object_coordinates(receiver: EngineSchema, type_: GraphQLCompositeType) -> HashSet<Coordinate> { rels.possible_object_types(type_).flat_map(todo!("translate CallableReferenceExpression at Kotlin line 246")).to_set() }

// Kotlin line 249
pub fn object_coordinates() -> HashSet<Coordinate> { todo!("property initialization at Kotlin line 249") }

// Kotlin line 252
pub fn node_impls() -> HashSet<String> { todo!("property initialization at Kotlin line 252") }

// Kotlin line 263
pub fn supports_subselections(receiver: Coordinate, schema: EngineSchema) -> bool { todo!("translate IsExpression at Kotlin line 263") }

// Kotlin line 265
pub struct ResolverException {
    pub key: ConfigKey<KotlinAny>,
    pub message: String,
}

impl ResolverException {
    pub fn new(key: ConfigKey<KotlinAny>) -> Self {
        Self { key, message: todo!("translate StringTemplateExpression at Kotlin line 267") }
    }
}

// Kotlin line 270
pub type TypeOrFieldCoordinate = (String, Option<String>);
