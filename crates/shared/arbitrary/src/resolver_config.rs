// Draft only. Source core/shared/arbitrary/src/main/kotlin/viaduct/arbitrary/graphql/ResolverConfig.kt
use std::collections::{HashMap, HashSet};
use crate::config::Config;
use crate::random_source_ext::sample_weight;
use vd_engine_api::coordinate::Coordinate;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::coordinate::gj;
use vd_shared_graphql::graph_ql_oss_extensions::is_parent_field;

// Kotlin line 18
pub trait ResolverConfig {
    fn field_resolvers(&self) -> HashSet<Coordinate> { resolvers().todo!("translate CallExpression at Kotlin line 24").to_set() }
    fn node_resolvers(&self) -> HashSet<String> { resolvers().todo!("translate CallExpression at Kotlin line 28").to_set() }
    fn resolvers(&self) -> HashSet<TypeOrFieldCoordinate>;
    fn is_selective(&self, coord: TypeOrFieldCoordinate) -> bool;
    fn is_batching(&self, coord: TypeOrFieldCoordinate) -> bool;
    fn is_inhabited(&self) -> bool;
}

pub struct ResolverConfig_Companion {

}

impl ResolverConfig_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn invoke(&self, schema: EngineSchema, cfg: Config, rs: RandomSource) -> ResolverConfig { ResolverConfigImpl::new(schema, cfg, rs) }
}

// Kotlin line 93
pub struct ResolverConfigImpl {
    schema: EngineSchema,
    resolvers: HashMap<TypeOrFieldCoordinate, ResolverProperties>,
}

impl ResolverConfigImpl {
    pub fn new(schema: EngineSchema, resolvers: HashMap<TypeOrFieldCoordinate, ResolverProperties>) -> Self {
        Self { schema, resolvers }
    }

    pub fn resolvers(&self) -> HashSet<TypeOrFieldCoordinate> { self.resolvers.keys }

    pub fn is_selective(&self, coord: TypeOrFieldCoordinate) -> bool { get(coord).selective }

    pub fn is_batching(&self, coord: TypeOrFieldCoordinate) -> bool { get(coord).batching }

    pub fn is_inhabited(&self) -> bool { first_resolver_insertion_point() == None }

    fn get(&self, coord: TypeOrFieldCoordinate) -> ResolverProperties { todo!("translate CallExpression at Kotlin line 118") }

    pub fn plus(&self, other: ResolverConfigImpl) -> ResolverConfigImpl {
        assert!(todo!("translate BinaryExpression at Kotlin line 123"));
        return ResolverConfigImpl::new(self.schema, self.resolvers + other.resolvers);
    }

    pub fn field_resolver_output_selection_set(&self, coord: Coordinate) -> HashSet<Coordinate> {
        assert!(todo!("translate BinaryExpression at Kotlin line 131"));
        return build_output_selection_set(set_of(coord));
    }

    pub fn node_resolver_output_selection_set(&self, type_name: String) -> HashSet<Coordinate> {
        assert!(todo!("translate BinaryExpression at Kotlin line 136"));
        let type_ = self.schema.schema.get_type(type_name);
        assert!(todo!("translate IsExpression at Kotlin line 138"));
        return build_output_selection_set(self.schema.object_coordinates(type_).todo!("translate CallExpression at Kotlin line 141").filter_not(todo!("translate CallableReferenceExpression at Kotlin line 142")).todo!("translate CallExpression at Kotlin line 143").to_set());
    }

    pub fn contains_uninhabited_resolvers(&self) -> bool { first_resolver_insertion_point() != None }

    fn inhabited(&self) -> ResolverConfigImpl {
        todo!("translate NamedFunction at Kotlin line 152");
        return loop_(self);
    }

    fn build_output_selection_set(&self, roots: HashSet<Coordinate>) -> HashSet<Coordinate> {
        todo!("translate NamedFunction at Kotlin line 170");
        return loop_(HashSet::new(), HashSet::new(), roots);
    }

    fn first_resolver_insertion_point(&self) -> Option<Coordinate> {
        field_resolvers.sorted_with(compare_by(todo!("translate LambdaExpression at Kotlin line 204"), todo!("translate LambdaExpression at Kotlin line 204"))).todo!("translate CallExpression at Kotlin line 204");
        node_resolvers.sorted().todo!("translate CallExpression at Kotlin line 209");
        return None;
    }

    fn find_insertion_point_for_object(&self, type_: GraphQLObjectType, seen: HashSet<GraphQLObjectType>) -> Option<Coordinate> {
        let next_seen = seen + type_;
        type_.object_coordinates.sorted_with(compare_by(todo!("translate LambdaExpression at Kotlin line 224"), todo!("translate LambdaExpression at Kotlin line 224"))).todo!("translate CallExpression at Kotlin line 225").filter_not(todo!("translate CallableReferenceExpression at Kotlin line 226")).todo!("translate CallExpression at Kotlin line 227");
        return None;
    }

    fn find_insertion_point_for_field(&self, coord: Coordinate, seen: HashSet<GraphQLObjectType>) -> Option<Coordinate> {
        let field_type = self.schema.schema.get_field_definition(coord.gj).type_;
        let unwrapped = (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 238")).unwrap_or_else(|| return None);
        self.schema.rels.possible_object_types(unwrapped).todo!("translate CallExpression at Kotlin line 241").todo!("translate CallExpression at Kotlin line 242");
        return None;
    }
}

pub struct ResolverConfigImpl_Companion {

}

impl ResolverConfigImpl_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn invoke(&self, schema: EngineSchema, cfg: Config, rs: RandomSource) -> ResolverConfigImpl {
        let config = ResolverConfigImpl::new(schema, initial_resolvers(schema, cfg, rs));
        let result = if cfg[IncludeRequiredResolvers] {
            config.inhabited();
        } else {
            config;
        };
        todo!("translate CallExpression at Kotlin line 266");
        return result;
    }

    fn initial_resolvers(&self, schema: EngineSchema, cfg: Config, rs: RandomSource) -> HashMap<TypeOrFieldCoordinate, ResolverProperties> {
        let resolvers = HashMap::new();
        schema.object_coordinates.sorted_with(compare_by(todo!("translate LambdaExpression at Kotlin line 280"), todo!("translate LambdaExpression at Kotlin line 280"))).filter_not(todo!("translate CallableReferenceExpression at Kotlin line 281")).todo!("translate CallExpression at Kotlin line 282");
        schema.node_impls.sorted().todo!("translate CallExpression at Kotlin line 304");
        return resolvers;
    }
}

// Kotlin line 325
#[derive(Debug, Clone, PartialEq)]
pub struct ResolverProperties {
    pub selective: bool,
    pub batching: bool,
}

impl ResolverProperties {
    pub fn new(selective: bool, batching: bool) -> Self {
        Self { selective, batching }
    }
}

// Kotlin line 327
fn returns_namespace_type(receiver: GraphQLFieldDefinition) -> bool { todo!("translate SafeQualifiedExpression at Kotlin line 328").unwrap_or_else(|| false) }

// Kotlin line 332
fn declared_resolver(receiver: GraphQLDirectiveContainer) -> Option<ResolverProperties> {
    let dir = applied_directives.todo!("translate CallExpression at Kotlin line 333").unwrap_or_else(|| return None);
    todo!("translate NamedFunction at Kotlin line 335");
    return ResolverProperties::new(boolean_argument("isSelective".to_owned()), boolean_argument("isBatching".to_owned()));
}

// Kotlin line 354
fn resolvable_root_field(receiver: EngineSchema, coord: Coordinate) -> bool {
    if schema.get_field_definition(coord.gj).returns_namespace_type() {
        return false;
    };
    return todo!("translate WhenExpression at Kotlin line 359");
}

// Kotlin line 368
pub fn is_parent_field(receiver: EngineSchema, coord: Coordinate) -> bool { schema.get_field_definition(coord.gj).is_parent_field() }
