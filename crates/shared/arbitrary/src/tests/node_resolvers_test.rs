// Draft only. Source core/shared/arbitrary/src/test/kotlin/viaduct/arbitrary/graphql/NodeResolversTest.kt
use std::collections::{HashMap, HashSet};
use crate::config::Config;
use crate::tests::kotest_property_base::KotestPropertyBase;
use vd_engine_api::engine_schema::EngineSchema;

// Kotlin line 18
pub struct NodeResolversTest {
    schema: String,
}

impl NodeResolversTest {
    pub fn new() -> Self {
        Self { schema: todo!("translate StringTemplateExpression at Kotlin line 19").as_viaduct_schema }
    }

    pub fn arb_node_resolver_executor_simple(&self) { todo!("translate CallExpression at Kotlin line 26") }

    pub fn arb_node_resolver_executor_with_typename_not_a_node(&self) {
        todo!("translate CallExpression at Kotlin line 40");
    }

    pub fn arb_node_resolver_executor_with_typename_undefined_type(&self) {
        todo!("translate CallExpression at Kotlin line 47");
    }

    pub fn arb_node_resolver_executor_instrumentation(&self) { todo!("translate CallExpression at Kotlin line 54") }

    pub fn arb_node_resolver_executor_declared_resolver_selectivity(&self) { todo!("translate CallExpression at Kotlin line 68") }

    pub fn arb_node_resolver_executor_declared_resolver_batching(&self) { todo!("translate CallExpression at Kotlin line 94") }

    pub fn arb_node_resolver_executor_batching_resolver_weight(&self) { todo!("translate CallExpression at Kotlin line 107") }
}
