// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/graphqljava/extensions/Factory.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;
use crate::gj_schema::gj_schema_from_files;
use crate::gj_schema::gj_schema_from_registry;
use crate::gj_schema::gj_schema_from_schema;
use crate::gj_schema::gj_schema_from_ur_ls;
use crate::gj_schema_raw::gj_schema_raw_from_files;
use crate::gj_schema_raw::gj_schema_raw_from_registry;
use crate::gj_schema_raw::gj_schema_raw_from_sdl;
use crate::gj_schema_raw::gj_schema_raw_from_ur_ls;
use vd_shared_utils::timer::Timer;

// Kotlin line 18
pub fn from_graph_ql_schema(receiver: Companion, input_files: Vec<URL>) -> ViaductSchema { gj_schema_from_ur_ls(input_files) }

// Kotlin line 24
pub fn from_graph_ql_schema(receiver: Companion, input_files: Vec<File>, timer: Timer) -> ViaductSchema { gj_schema_from_files(input_files, timer) }

// Kotlin line 33
pub fn from_graph_ql_schema(receiver: Companion, registry: TypeDefinitionRegistry, timer: Timer) -> ViaductSchema { gj_schema_from_registry(registry, timer) }

// Kotlin line 42
pub fn from_graph_ql_schema(receiver: Companion, schema: GraphQLSchema) -> ViaductSchema { gj_schema_from_schema(schema) }

// Kotlin line 45
pub fn from_type_definition_registry(receiver: Companion, input_files: Vec<URL>) -> ViaductSchema { gj_schema_raw_from_ur_ls(input_files) }

// Kotlin line 51
pub fn from_type_definition_registry(receiver: Companion, input_files: Vec<File>, timer: Timer) -> ViaductSchema { gj_schema_raw_from_files(input_files, timer) }

// Kotlin line 60
pub fn from_type_definition_registry(receiver: Companion, registry: TypeDefinitionRegistry, timer: Timer) -> ViaductSchema { gj_schema_raw_from_registry(registry, timer) }

// Kotlin line 68
pub fn from_type_definition_registry(receiver: Companion, sdl: String, timer: Timer) -> ViaductSchema { gj_schema_raw_from_sdl(sdl, timer) }
