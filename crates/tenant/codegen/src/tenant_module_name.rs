// Draft only. Source core/tenant/codegen/src/main/kotlin/viaduct/tenant/codegen/util/TenantModuleName.kt
use std::collections::{HashMap, HashSet};
use vd_shared_viaductschema::schema_provenance::SchemaProvenance;

// Kotlin line 5
pub fn tenant_module_name_from_package(tenant_package: String, tenant_package_prefix: Option<String>) -> String { SchemaProvenance::module_name_from_id(SchemaProvenance::module_id_from_package(tenant_package, tenant_package_prefix)) }
