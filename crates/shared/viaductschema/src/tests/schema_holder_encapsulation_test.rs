// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/graphqljava/SchemaHolderEncapsulationTest.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;
use vd_shared_utils::h_map::HMap;

// Kotlin line 10
pub struct SchemaHolderEncapsulationTest {
    sdl: String,
}

impl SchemaHolderEncapsulationTest {
    pub fn new() -> Self {
        Self { sdl: todo!("translate StringTemplateExpression at Kotlin line 12").trim_indent() }
    }

    pub fn implementation_data_is_not_available_through_the_default_key(&self) {
        let validated = ViaductSchema::from_graph_ql_schema(read_types(self.sdl));
        let raw = ViaductSchema::from_type_definition_registry(read_types(self.sdl));
        let filtered = validated.filter(NoopSchemaFilter::new());
        vec![validated, raw, filtered].todo!("translate CallExpression at Kotlin line 30");
    }

    fn definitions(&self) -> Vec<Def> { todo!("translate CallExpression at Kotlin line 40") }
}
