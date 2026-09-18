// Draft only. Source core/shared/arbitrary/src/test/kotlin/viaduct/arbitrary/graphql/ViaductGraphQLSchemasTest.kt
use std::collections::{HashMap, HashSet};
use crate::config::CompoundingWeight;
use crate::config::Config;
use crate::tests::kotest_property_base::KotestPropertyBase;

// Kotlin line 31
pub struct ViaductGraphQLSchemasTest {
    no_shapes: Config,
    node_seeded_config: Config,
    one_node_sdl: String,
    every_shape_sdl: String,
}

impl ViaductGraphQLSchemasTest {
    pub fn new() -> Self {
        Self { no_shapes: Config::default + (todo!("translate BinaryExpression at Kotlin line 34")) + (todo!("translate BinaryExpression at Kotlin line 35")) + (todo!("translate BinaryExpression at Kotlin line 36")) + (todo!("translate BinaryExpression at Kotlin line 37")), node_seeded_config: self.no_shapes + (todo!("translate BinaryExpression at Kotlin line 45")) + (todo!("translate BinaryExpression at Kotlin line 46")) + (todo!("translate BinaryExpression at Kotlin line 47")) + (todo!("translate BinaryExpression at Kotlin line 48")) + (todo!("translate BinaryExpression at Kotlin line 49")) + (todo!("translate BinaryExpression at Kotlin line 50")), one_node_sdl: todo!("translate StringTemplateExpression at Kotlin line 52").trim_margin(), every_shape_sdl: todo!("translate StringTemplateExpression at Kotlin line 59").trim_margin() }
    }

    pub fn arb_viaduct_directive_schema(&self) { todo!("translate CallExpression at Kotlin line 68") }

    pub fn add_viaduct_directives_applies_every_viaduct_directive_shape(&self) { todo!("translate CallExpression at Kotlin line 80") }

    pub fn add_viaduct_directives_objects_still_satisfy_their_interfaces(&self) { todo!("translate CallExpression at Kotlin line 99") }

    pub fn id_of_field_weight_disabled(&self) { todo!("translate CallExpression at Kotlin line 128") }

    pub fn id_of_field_weight_enabled(&self) { todo!("translate CallExpression at Kotlin line 136") }

    pub fn id_of_field_weight_skips_fields_inherited_from_an_interface(&self) { todo!("translate CallExpression at Kotlin line 151") }

    pub fn id_of_field_weight_skips_list_of_id_fields(&self) { todo!("translate CallExpression at Kotlin line 175") }

    pub fn id_of_field_weight_no_op_without_a_node_implementor(&self) { todo!("translate CallExpression at Kotlin line 199") }

    pub fn connection_count_disabled(&self) { todo!("translate CallExpression at Kotlin line 214") }

    pub fn connection_count_enabled(&self) { todo!("translate CallExpression at Kotlin line 223") }

    pub fn connection_count_cycles_through_pagination_arguments(&self) { todo!("translate CallExpression at Kotlin line 244") }

    pub fn connection_count_never_hosts_a_connection_on_an_id_of_field(&self) { todo!("translate CallExpression at Kotlin line 263") }

    pub fn declared_resolver_weights_disabled(&self) { todo!("translate CallExpression at Kotlin line 284") }

    pub fn declared_field_resolver_weight_enabled(&self) { todo!("translate CallExpression at Kotlin line 293") }

    pub fn declared_node_resolver_weight_enabled(&self) { todo!("translate CallExpression at Kotlin line 306") }

    pub fn selective_resolver_weight_and_batching_resolver_weight_drive_the_resolver_arguments(&self) { todo!("translate CallExpression at Kotlin line 324") }

    pub fn print_as_sdl_fragment_applies_viaduct_s_directives_without_redeclaring_them(&self) { todo!("translate CallExpression at Kotlin line 348") }
}

// Kotlin line 364
pub const FIXED_SCHEMA_ITERATIONS: i32 = 20;

// Kotlin line 370
fn objects(receiver: GraphQLSchema) -> Vec<GraphQLObjectType> { all_types_as_list.filter_is_instance().todo!("translate CallExpression at Kotlin line 370") }

// Kotlin line 372
fn obj(receiver: GraphQLSchema, name: String) -> GraphQLObjectType { get_object_type(name) }

// Kotlin line 374
fn field(receiver: GraphQLSchema, obj_name: String, field_name: String) -> GraphQLFieldDefinition { obj(obj_name).get_field_definition(field_name) }

// Kotlin line 379
fn objects_with(receiver: GraphQLSchema, directive_name: String) -> Vec<GraphQLObjectType> { objects().todo!("translate CallExpression at Kotlin line 379") }

// Kotlin line 381
fn applied_directive_names(receiver: GraphQLSchema) -> HashSet<String> { objects().todo!("translate CallExpression at Kotlin line 384") }

// Kotlin line 388
fn fields_returning(receiver: GraphQLSchema, type_name: String) -> Vec<(String, GraphQLFieldDefinition)> { objects().todo!("translate CallExpression at Kotlin line 391").todo!("translate CallExpression at Kotlin line 392") }

// Kotlin line 394
fn resolver_flags(receiver: GraphQLDirectiveContainer) -> (bool, bool) {
    let applied = todo!("translate PostfixExpression at Kotlin line 395");
    return todo!("translate BinaryExpression at Kotlin line 396");
}

// Kotlin line 399
fn id_of_target(receiver: GraphQLFieldDefinition) -> Option<String> { todo!("translate SafeQualifiedExpression at Kotlin line 399") }

// Kotlin line 401
fn type_name(receiver: GraphQLType) -> Option<String> { todo!("translate SafeQualifiedExpression at Kotlin line 401") }
