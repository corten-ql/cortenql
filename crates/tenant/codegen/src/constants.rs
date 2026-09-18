// Draft only. Source core/tenant/codegen/src/main/kotlin/viaduct/tenant/codegen/cli/Constants.kt
use std::collections::{HashMap, HashSet};
use vd_shared_viaductschema::schema_provenance::SchemaProvenance;
use vd_shared_utils::viaduct_resource_paths::ViaductResourcePaths;

// Kotlin line 6
pub fn registry_resource_path(tenant_package: String, prefix: Option<String>, generator_plugin_id: String) -> String { ViaductResourcePaths::manifest(SchemaProvenance::module_id_from_package(tenant_package, prefix), generator_plugin_id, format!("{}.json", tenant_package)) }
