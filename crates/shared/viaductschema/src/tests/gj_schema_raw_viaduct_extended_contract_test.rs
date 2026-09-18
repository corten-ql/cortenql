// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/graphqljava/GJSchemaRawViaductExtendedContractTest.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;
use crate::tests::viaduct_schema_contract::ViaductSchemaContract;

// Kotlin line 7
pub struct GJSchemaRawViaductExtendedContractTest {

}

impl GJSchemaRawViaductExtendedContractTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn make_schema(&self, schema: String) -> ViaductSchema { ViaductSchema::from_type_definition_registry(read_types(schema)) }
}
