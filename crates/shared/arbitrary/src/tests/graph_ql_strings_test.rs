// Draft only. Source core/shared/arbitrary/src/test/kotlin/viaduct/arbitrary/graphql/GraphQLStringsTest.kt
use std::collections::{HashMap, HashSet};
use crate::config::Config;
use crate::tests::kotest_property_base::KotestPropertyBase;

// Kotlin line 15
pub struct GraphQLStringsTest {

}

impl GraphQLStringsTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn arb_graph_ql_name_produces_spec_compliant_names(&self) { todo!("translate CallExpression at Kotlin line 18") }

    pub fn arb_graph_ql_name_produces_names_that_are_valid_graph_ql_type_names(&self) { todo!("translate CallExpression at Kotlin line 27") }

    pub fn arb_graph_ql_name_does_not_produce_introspection_names(&self) { todo!("translate CallExpression at Kotlin line 53") }

    pub fn arb_graph_ql_field_name_produces_names_that_are_valid_graph_ql_field_names(&self) { todo!("translate CallExpression at Kotlin line 59") }

    pub fn arb_graph_ql_field_name_does_not_produce_introspection_names(&self) { todo!("translate CallExpression at Kotlin line 89") }

    pub fn arb_graph_ql_enum_value_name_does_not_produce_invalid_names(&self) { todo!("translate CallExpression at Kotlin line 95") }

    pub fn ban_field_names(&self) { todo!("translate CallExpression at Kotlin line 106") }
}
