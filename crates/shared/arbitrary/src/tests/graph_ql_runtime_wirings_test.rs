// Draft only. Source core/shared/arbitrary/src/test/kotlin/viaduct/arbitrary/graphql/GraphQLRuntimeWiringsTest.kt
use std::collections::{HashMap, HashSet};
use crate::config::CompoundingWeight;
use crate::config::Config;
use crate::tests::kotest_property_base::KotestPropertyBase;
use vd_engine_api::engine_schema::EngineSchema;
use vd_shared_graphql::graph_ql_oss_extensions::all_children_of_type;

// Kotlin line 30
pub struct GraphQLRuntimeWiringsTest {

}

impl GraphQLRuntimeWiringsTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn returns_the_same_data_for_the_same_query_and_same_seed(&self) { todo!("translate CallExpression at Kotlin line 33") }

    pub fn returns_different_data_for_the_same_query_and_different_seeds(&self) { todo!("translate CallExpression at Kotlin line 50") }

    pub fn can_resolve___typename(&self) { todo!("translate CallExpression at Kotlin line 85") }

    pub fn returns_the_same_value_for_fields_in_the_same_merge_group(&self) { todo!("translate CallExpression at Kotlin line 105") }

    pub fn returns_different_values_for_fields_in_different_merge_groups(&self) { todo!("translate CallExpression at Kotlin line 138") }

    pub fn type_resolvers_return_referentially_valid_types(&self) { todo!("translate CallExpression at Kotlin line 171") }

    pub fn generates_valid_list_values(&self) { todo!("translate CallExpression at Kotlin line 211") }

    pub fn null_non_nullable_weight(&self) { todo!("translate CallExpression at Kotlin line 230") }

    pub fn explicit_null_value_weight(&self) { todo!("translate CallExpression at Kotlin line 264") }

    pub fn list_value_size(&self) { todo!("translate CallExpression at Kotlin line 300") }

    pub fn resolver_exception_weight(&self) { todo!("translate CallExpression at Kotlin line 323") }

    fn mk_graph_ql(&self, sdl: String, wiring: RuntimeWiring) -> GraphQL {
        let schema = SchemaGenerator::new()::make_executable_schema(SchemaParser::new()::parse(sdl), wiring);
        return GraphQL::new_graph_ql(schema)::build();
    }
}
