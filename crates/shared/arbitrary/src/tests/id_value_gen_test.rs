// Draft only. Source core/shared/arbitrary/src/test/kotlin/viaduct/arbitrary/graphql/IDValueGenTest.kt
use std::collections::{HashMap, HashSet};
use crate::config::Config;
use crate::tests::kotest_property_base::KotestPropertyBase;
use crate::util::as_int_range;
use vd_engine_api::coordinate::Coordinate;
use vd_engine_api::coordinate::gj;
use vd_service_api::global_id_codec_default::GlobalIDCodecDefault;

// Kotlin line 24
pub struct IDValueGenTest {
    codec: Inferred,
    schema: String,
}

impl IDValueGenTest {
    pub fn new() -> Self {
        Self { codec: GlobalIDCodecDefault, schema: todo!("translate StringTemplateExpression at Kotlin line 26").as_viaduct_schema }
    }

    fn obj(&self, name: String) -> GraphQLObjectType { self.schema.schema.get_object_type(name) }

    fn input(&self, name: String) -> GraphQLInputObjectType { self.schema.schema.get_type_as(name) }

    fn field(&self, coord: Coordinate) -> GraphQLFieldDefinition { self.schema.schema.get_field_definition(coord.gj) }

    fn input_field(&self, coord: Coordinate) -> GraphQLInputObjectField { self.schema.schema.get_type_as(coord.first).get_field_definition(coord.second) }

    fn mk_params(&self, cfg: Config, rs: RandomSource) -> Params { IDValueGen::factory::Params::new(self.schema, cfg, rs) }

    pub fn arb_string_string_value_size(&self) { todo!("translate CallExpression at Kotlin line 59") }

    pub fn global_id_string_value_size(&self) { todo!("translate CallExpression at Kotlin line 85") }

    pub fn global_id_node_impl_id_field(&self) { todo!("translate CallExpression at Kotlin line 111") }

    pub fn global_id_object_id_of_field(&self) { todo!("translate CallExpression at Kotlin line 130") }

    pub fn global_id_object_list_typed_id_of(&self) { todo!("translate CallExpression at Kotlin line 149") }

    pub fn global_id_object_unconstrained_id_of(&self) { todo!("translate CallExpression at Kotlin line 168") }

    pub fn global_id_object_unconstrained_id(&self) { todo!("translate CallExpression at Kotlin line 188") }

    pub fn global_id_input_object_id_of_field(&self) { todo!("translate CallExpression at Kotlin line 214") }

    pub fn global_id_input_object_unconstrained_id_of(&self) { todo!("translate CallExpression at Kotlin line 233") }

    pub fn global_id_input_object_unconstrained_id(&self) { todo!("translate CallExpression at Kotlin line 253") }
}
