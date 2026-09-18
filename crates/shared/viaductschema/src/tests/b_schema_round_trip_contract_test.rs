// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/binary/BSchemaRoundTripContractTest.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;
use crate::tests::viaduct_schema_contract::ViaductSchemaContract;

// Kotlin line 12
pub struct BSchemaRoundTripContractTest {

}

impl BSchemaRoundTripContractTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn make_schema(&self, schema: String) -> ViaductSchema {
        let registry = SchemaParser::new()::parse(schema);
        let original = ViaductSchema::from_type_definition_registry(registry);
        let tmp = ByteArrayOutputStream::new();
        original.to_binary_file(tmp);
        return ViaductSchema::from_binary_file(ByteArrayInputStream::new(tmp.to_byte_array()), true);
    }
}
