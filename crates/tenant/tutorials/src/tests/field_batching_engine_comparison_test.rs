// Draft only. Source core/tenant/tutorials/src/test/kotlin/viaduct/tenant/tutorial07/FieldBatchingEngineComparisonTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::resolver_metadata::ResolverMetadata;
use vd_engine_api::viaduct_resolver_instrumentation::ViaductResolverInstrumentation;
use vd_service_api::execution_input::ExecutionInput;
use vd_service_api::schema_id::SchemaId;

// Kotlin line 21
pub struct FieldBatchingEngineComparisonTest {

}

impl FieldBatchingEngineComparisonTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn engines_preserve_tenant_responses_while_field_batching_combines_department_lookups(&self) -> Inferred { todo!("translate CallExpression at Kotlin line 24") }
}

#[derive(Debug, Clone, PartialEq)]
pub struct FieldBatchingEngineComparisonTest_QueryCase {
    pub name: String,
    pub query: String,
    pub variables: HashMap<String, Option<KotlinAny>>,
}

impl FieldBatchingEngineComparisonTest_QueryCase {
    pub fn new(name: String, query: String, variables: HashMap<String, Option<KotlinAny>>) -> Self {
        Self { name, query, variables }
    }
}
