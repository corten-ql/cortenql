// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/validation/rules/ModulePartitionPaths.kt
use std::collections::{HashMap, HashSet};
use crate::schema_provenance::SchemaProvenance;
use crate::viaduct_schema::ViaductSchema;

// Kotlin line 6
pub fn partition_match_path(receiver: SourceLocation) -> String { source_name.replace('\\', '/') }

// Kotlin line 17
pub fn is_under_module_partition(location: Option<SourceLocation>, module_path_prefix: String) -> bool { todo!("translate SafeQualifiedExpression at Kotlin line 22").unwrap_or_else(|| (todo!("translate SafeQualifiedExpression at Kotlin line 23") == true)) }

// Kotlin line 25
pub fn tenant_from_location(location: Option<SourceLocation>, module_path_prefix: String) -> Option<String> {
    let source_name = todo!("translate SafeQualifiedExpression at Kotlin line 29").unwrap_or_else(|| return None);
    todo!("translate SafeQualifiedExpression at Kotlin line 30");
    if !source_name.contains(module_path_prefix) { return None };
    return source_name.substring_after(module_path_prefix).substring_before("/".to_owned());
}
