// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/graphqljava/extensions/ViaductSchemaFactory.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;
use vd_shared_utils::timer::Timer;

// Kotlin line 10
pub struct ViaductSchemaFactory {

}

impl ViaductSchemaFactory {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn from_graph_ql_schema(&self, input_files: Vec<URL>) -> ViaductSchema { ViaductSchema::from_graph_ql_schema(input_files) }

    pub fn from_graph_ql_schema(&self, input_files: Vec<File>, timer: Timer) -> ViaductSchema { ViaductSchema::from_graph_ql_schema(input_files, timer) }

    pub fn from_graph_ql_schema(&self, registry: TypeDefinitionRegistry, timer: Timer) -> ViaductSchema { ViaductSchema::from_graph_ql_schema(registry, timer) }

    pub fn from_graph_ql_schema(&self, schema: GraphQLSchema) -> ViaductSchema { ViaductSchema::from_graph_ql_schema(schema) }

    pub fn from_type_definition_registry(&self, input_files: Vec<URL>) -> ViaductSchema { ViaductSchema::from_type_definition_registry(input_files) }

    pub fn from_type_definition_registry(&self, input_files: Vec<File>, timer: Timer) -> ViaductSchema { ViaductSchema::from_type_definition_registry(input_files, timer) }

    pub fn from_type_definition_registry(&self, registry: TypeDefinitionRegistry, timer: Timer) -> ViaductSchema { ViaductSchema::from_type_definition_registry(registry, timer) }

    pub fn from_type_definition_registry(&self, sdl: String, timer: Timer) -> ViaductSchema { ViaductSchema::from_type_definition_registry(sdl, timer) }
}
