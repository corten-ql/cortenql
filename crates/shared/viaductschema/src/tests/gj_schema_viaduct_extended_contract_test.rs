// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/graphqljava/GJSchemaViaductExtendedContractTest.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;
use crate::tests::viaduct_schema_contract::ViaductSchemaContract;

// Kotlin line 8
pub struct GJSchemaViaductExtendedContractTest {

}

impl GJSchemaViaductExtendedContractTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn make_schema(&self, schema: String) -> ViaductSchema {
        let registry = read_types(schema);
        let graph_ql_schema = UnExecutableSchemaGenerator::make_un_executable_schema(registry);
        return ViaductSchema::from_graph_ql_schema(graph_ql_schema);
    }
}
