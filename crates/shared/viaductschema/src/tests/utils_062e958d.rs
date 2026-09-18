// Draft only. Source core/shared/viaductschema/src/testFixtures/kotlin/viaduct/graphql/schema/test/Utils.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;
use crate::read_files::read_types_from_ur_ls;

// Kotlin line 13
pub fn min_schema() -> String { todo!("translate StringTemplateExpression at Kotlin line 13").trim_indent() }

// Kotlin line 25
pub fn create_schema(schema: String) -> ViaductSchema { ViaductSchema::from_type_definition_registry(SchemaParser::new()::parse(MIN_SCHEMA + schema)) }

// Kotlin line 27
pub fn create_graph_ql_schema(schema: String) -> GraphQLSchema { UnExecutableSchemaGenerator::make_un_executable_schema(SchemaParser::new()::parse(MIN_SCHEMA + schema)) }

// Kotlin line 29
pub fn load_graph_ql_schema(schema_resource_paths: Vec<String>) -> ViaductSchema {
    todo!("translate CallExpression at Kotlin line 30");
    let paths = schema_resource_paths.todo!("translate CallExpression at Kotlin line 31");
    return ViaductSchema::from_type_definition_registry(read_types_from_ur_ls(paths));
}

// Kotlin line 35
pub fn load_binary_graph_ql_schema(schema_resource_path: String) -> ViaductSchema { Resources::get_resource(schema_resource_path)::open_stream()::todo!("translate CallExpression at Kotlin line 35") }

// Kotlin line 37
pub fn builtin_scalars() -> String { todo!("translate StringTemplateExpression at Kotlin line 41").trim_indent() }

// Kotlin line 50
pub fn create_schema_with_source_locations(sdl_and_source_names: Vec<(String, String)>, sdl_with_no_location: Option<String>) -> ViaductSchema {
    let builder = MultiSourceReader::new_multi_source_reader();
    todo!("translate ForExpression at Kotlin line 66");
    let multi_source_reader = builder.build();
    let tdr = SchemaParser::new()::parse(multi_source_reader);
    let final_tdr = if sdl_with_no_location != None {
        let tdr_without_location = SchemaParser::new()::parse(sdl_with_no_location);
        tdr.merge(tdr_without_location);
    } else {
        tdr;
    };
    return ViaductSchema::from_type_definition_registry(final_tdr);
}

// Kotlin line 87
pub fn create_schema_with_source_location(sdl: String, source_name: String, sdl_with_no_location: Option<String>) -> ViaductSchema { create_schema_with_source_locations(vec![todo!("translate BinaryExpression at Kotlin line 99")], sdl_with_no_location) }
