// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/graphqljava/GRSchemaRawRootTypeTests.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;

// Kotlin line 6
pub struct GRSchemaRawRootTypeTests {

}

impl GRSchemaRawRootTypeTests {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn make_schema(&self, schema: String) -> ViaductSchema { ViaductSchema::from_type_definition_registry(read_types(schema)) }
}
