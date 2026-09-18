// Draft only. Source core/shared/arbitrary/src/main/kotlin/viaduct/arbitrary/graphql/ViaductGraphQLSchemas.kt
use std::collections::{HashMap, HashSet};
use crate::config::Config;
use crate::random_source_ext::sample_weight;
use vd_engine_api::coordinate::Coordinate;
use vd_shared_graphql::default_schema_factory::DefaultSchemaFactory;

// Kotlin line 41
pub fn viaduct_default_schema() -> GraphQLSchema { todo!("property initialization at Kotlin line 41") }

// Kotlin line 58
fn viaduct_directive(directive: DefaultDirective) -> GraphQLDirective { todo!("translate PostfixExpression at Kotlin line 58") }

// Kotlin line 60
pub fn viaduct_node_types() -> GraphQLTypes {
    let node_interface = (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 67")).todo!("translate CallExpression at Kotlin line 68");
    return GraphQLTypes::empty::copy(map_of(todo!("translate BinaryExpression at Kotlin line 78")));
}

// Kotlin line 81
pub fn viaduct_directive_schema(receiver: Companion, cfg: Config) -> Arb<GraphQLSchema> { todo!("translate CallExpression at Kotlin line 87") }

// Kotlin line 91
pub fn viaduct_directive_schema(receiver: Companion, gj_schema: GraphQLSchema, cfg: Config) -> Arb<GraphQLSchema> { todo!("translate CallExpression at Kotlin line 100") }

// Kotlin line 104
pub struct AddViaductDirectives {

}

impl AddViaductDirectives {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn invoke(&self, gj_schema: GraphQLSchema, cfg: Config, rs: RandomSource) -> GraphQLSchema { gj_schema.todo!("translate CallExpression at Kotlin line 111").todo!("translate CallExpression at Kotlin line 112").todo!("translate CallExpression at Kotlin line 113") }
}

// Kotlin line 116
pub trait AddIdOfDirectives {
    fn invoke(&self, gj_schema: GraphQLSchema, cfg: Config, rs: RandomSource) -> GraphQLSchema {
        let weight = cfg[IdOfFieldWeight];
        let node_names = gj_schema.node_implementor_names();
        if weight <= 0.0 || node_names.is_empty() { return gj_schema };
        let targets = HashMap::new();
        gj_schema.non_default_objects().todo!("translate CallExpression at Kotlin line 136");
        if targets.is_empty() { return gj_schema };
        let directive = viaduct_directive(DefaultDirective::id_of);
        return gj_schema.with_directive_definition(directive).todo!("translate CallExpression at Kotlin line 148");
    }
}

// Kotlin line 156
pub struct AddConnections {
    pagination_arguments: Vec<Vec<GraphQLArgument>>,
}

impl AddConnections {
    pub fn new() -> Self {
        Self { pagination_arguments: todo!("translate CallExpression at Kotlin line 254") }
    }

    pub fn invoke(&self, gj_schema: GraphQLSchema, cfg: Config, rs: RandomSource) -> GraphQLSchema {
        let count = Arb::int(cfg[ConnectionCount])::next(rs);
        if count <= 0 { return gj_schema };
        let node_names = gj_schema.node_implementor_names();
        if node_names.is_empty() { return gj_schema };
        let edge_directive = viaduct_directive(DefaultDirective::edge);
        let connection_directive = viaduct_directive(DefaultDirective::connection);
        let taken_names = gj_schema.all_types_as_list.todo!("translate CallExpression at Kotlin line 179").to_mutable_set();
        let synthetic = HashSet::new();
        let used_hosts = HashSet::new();
        let shapes = vec![];
        todo!("translate CallExpression at Kotlin line 184");
        if shapes.is_empty() { return gj_schema };
        let retyped_to = shapes.todo!("translate CallExpression at Kotlin line 239");
        return gj_schema.with_directive_definition(edge_directive).with_directive_definition(connection_directive).todo!("translate CallExpression at Kotlin line 243").todo!("translate CallExpression at Kotlin line 244");
    }

    fn unique_name(&self, base: String, taken: HashSet<String>) -> String {
        if todo!("translate BinaryExpression at Kotlin line 271") { return base };
        let mut i = 2;
        todo!("translate WhileExpression at Kotlin line 273");
        return format!("{}{}", base, i);
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct AddConnections_Shape {
    pub edge: GraphQLObjectType,
    pub connection: GraphQLObjectType,
    pub host: Coordinate,
    pub pagination_arguments: Vec<GraphQLArgument>,
}

impl AddConnections_Shape {
    pub fn new(edge: GraphQLObjectType, connection: GraphQLObjectType, host: Coordinate, pagination_arguments: Vec<GraphQLArgument>) -> Self {
        Self { edge, connection, host, pagination_arguments }
    }
}

// Kotlin line 278
pub struct AddDeclaredResolvers {

}

impl AddDeclaredResolvers {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn invoke(&self, gj_schema: GraphQLSchema, cfg: Config, rs: RandomSource) -> GraphQLSchema {
        let field_weight = cfg[DeclaredFieldResolverWeight];
        let node_weight = cfg[DeclaredNodeResolverWeight];
        if field_weight <= 0.0 && node_weight <= 0.0 { return gj_schema };
        let directive = viaduct_directive(DefaultDirective::resolver);
        todo!("translate NamedFunction at Kotlin line 296");
        let node_names = gj_schema.node_implementor_names().to_set();
        let field_targets = HashMap::new();
        let object_targets = HashMap::new();
        gj_schema.non_default_objects().todo!("translate CallExpression at Kotlin line 306");
        if field_targets.is_empty() && object_targets.is_empty() { return gj_schema };
        return gj_schema.with_directive_definition(directive).todo!("translate CallExpression at Kotlin line 322").todo!("translate CallExpression at Kotlin line 325");
    }
}

// Kotlin line 329
fn non_default_objects(receiver: GraphQLSchema) -> Vec<GraphQLObjectType> { all_types_as_list.filter_is_instance().todo!("translate CallExpression at Kotlin line 330") }

// Kotlin line 332
fn node_implementor_names(receiver: GraphQLSchema) -> Vec<String> {
    let node = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 333").unwrap_or_else(|| return vec![]);
    return get_implementations(node).todo!("translate CallExpression at Kotlin line 334").todo!("translate CallExpression at Kotlin line 334");
}

// Kotlin line 337
fn inherited_field_names(receiver: GraphQLObjectType) -> HashSet<String> { interfaces.filter_is_instance().todo!("translate CallExpression at Kotlin line 341") }

// Kotlin line 343
fn with_directive_definition(receiver: GraphQLSchema, directive: GraphQLDirective) -> GraphQLSchema { if get_directive(directive.name) != None { self } else { todo!("translate CallExpression at Kotlin line 343") } }

// Kotlin line 345
fn transform_object_fields(receiver: GraphQLSchema, change: Box<dyn Fn(String, GraphQLFieldDefinition) -> Option<GraphQLFieldDefinition>>) -> GraphQLSchema { todo!("translate CallExpression at Kotlin line 347") }

// Kotlin line 356
fn transform_objects(receiver: GraphQLSchema, change: Box<dyn Fn(GraphQLObjectType) -> Option<GraphQLObjectType>>) -> GraphQLSchema { SchemaTransformer::transform_schema(self, todo!("translate ObjectLiteralExpression at Kotlin line 360")) }

// Kotlin line 371
fn with_applied_directive(receiver: GraphQLFieldDefinition, directive: GraphQLAppliedDirective) -> GraphQLFieldDefinition { todo!("translate CallExpression at Kotlin line 371") }

// Kotlin line 373
fn is_non_list_id_scalar(receiver: GraphQLFieldDefinition) -> bool {
    todo!("translate NamedFunction at Kotlin line 375");
    return !has_list(type_) && todo!("translate SafeQualifiedExpression at Kotlin line 381") == "ID".to_owned();
}

// Kotlin line 384
fn applied_id_of(receiver: GraphQLDirective, target_type_name: String) -> GraphQLAppliedDirective {
    let type_arg = get_argument("type".to_owned()).to_applied_argument().todo!("translate CallExpression at Kotlin line 387");
    return to_applied_directive().todo!("translate CallExpression at Kotlin line 388");
}

// Kotlin line 391
fn applied_resolver(receiver: GraphQLDirective, is_selective: bool, is_batching: bool) -> GraphQLAppliedDirective {
    let selective_arg = get_argument("isSelective".to_owned()).to_applied_argument().todo!("translate CallExpression at Kotlin line 397");
    let batching_arg = get_argument("isBatching".to_owned()).to_applied_argument().todo!("translate CallExpression at Kotlin line 400");
    return to_applied_directive().todo!("translate CallExpression at Kotlin line 401");
}
