// Draft only. Source core/shared/arbitrary/src/test/kotlin/viaduct/arbitrary/graphql/FieldResolversTest.kt
use std::collections::{HashMap, HashSet};
use crate::config::Config;
use crate::tests::kotest_property_base::KotestPropertyBase;
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::resolved_engine_object_data::ResolvedEngineObjectData;
use vd_engine_api::variables_resolver::VariablesResolver;

// Kotlin line 25
pub struct FieldResolversTest {
    schema: String,
}

impl FieldResolversTest {
    pub fn new() -> Self {
        Self { schema: todo!("translate StringTemplateExpression at Kotlin line 26").as_viaduct_schema }
    }

    pub fn arb_field_resolver_executor_simple(&self) { todo!("translate CallExpression at Kotlin line 33") }

    pub fn function_provider_preserves_independent_object_and_query_variables_with_the_same_generated_name(&self) { todo!("translate CallExpression at Kotlin line 47") }

    pub fn arb_field_resolver_executor_undefined_field(&self) {
        todo!("translate CallExpression at Kotlin line 94");
    }

    pub fn arb_field_resolver_executor_introspection_field(&self) {
        todo!("translate CallExpression at Kotlin line 101");
    }

    pub fn arb_field_resolver_executor_type_is_not_an_object(&self) {
        todo!("translate CallExpression at Kotlin line 108");
    }

    pub fn arb_field_resolver_executor_undefined_type(&self) {
        todo!("translate CallExpression at Kotlin line 115");
    }

    pub fn arb_field_resolver_executor_declared_resolver_selectivity(&self) { todo!("translate CallExpression at Kotlin line 122") }

    pub fn arb_field_resolver_executor_declared_resolver_batching(&self) { todo!("translate CallExpression at Kotlin line 146") }

    pub fn arb_field_resolver_executor_exercise_required_selections_weight(&self) { todo!("translate CallExpression at Kotlin line 159") }

    pub fn arb_field_resolver_executor_required_selection_set_weight(&self) { todo!("translate CallExpression at Kotlin line 176") }

    pub fn arb_field_resolver_executor_batching_resolver_weight(&self) { todo!("translate CallExpression at Kotlin line 196") }
}
