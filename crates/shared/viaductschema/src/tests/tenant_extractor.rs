// Draft only. Source core/shared/viaductschema/src/testFixtures/kotlin/viaduct/graphql/schema/cli/TenantExtractor.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;

// Kotlin line 5
pub fn find_common_prefix(paths: Vec<String>) -> String {
    if paths.is_empty() { return "".to_owned() };
    if paths.len() == 1 {
        let last_slash = paths[0].last_index_of('/');
        return if last_slash >= 0 { paths[0].substring(0, last_slash + 1) } else { "".to_owned() };
    };
    let first = paths[0];
    let mut last_slash = -1;
    todo!("translate LabeledExpression at Kotlin line 24");
    return if last_slash >= 0 { first.substring(0, last_slash + 1) } else { "".to_owned() };
}

// Kotlin line 40
pub fn extract_tenant(source_name: Option<String>, common_prefix: String) -> String {
    if source_name != None {
        let m = MODULE_PATH_FINDER::find(source_name);
        if m != None {
            let full_path = m.group_values[1];
            return if common_prefix.is_not_empty() && full_path.starts_with(common_prefix) {
                full_path.substring(common_prefix.len());
            } else {
                full_path;
            };
        };
    };
    return NO_TENANT;
}

// Kotlin line 65
pub const NO_TENANT: &'static str = "NO_TENANT";

// Kotlin line 67
pub fn module_path_finder() -> Inferred { todo!("property initialization at Kotlin line 67") }

// Kotlin line 72
pub struct ModulePathComputer {
    pub schema: ViaductSchema,
    common_prefix: String,
}

impl ModulePathComputer {
    pub fn new(schema: ViaductSchema) -> Self {
        Self { schema, common_prefix: todo!("derive property at Kotlin line 77") }
    }

    pub fn tenant_of(&self, def: TypeDef) -> String { extract_tenant(todo!("translate SafeQualifiedExpression at Kotlin line 99"), self.common_prefix) }

    pub fn field_tenant_of(&self, field: Field) -> String { extract_tenant(todo!("translate SafeQualifiedExpression at Kotlin line 102"), self.common_prefix) }

    pub fn field_base_tenant_of(&self, field: Field) -> String { extract_tenant(todo!("translate SafeQualifiedExpression at Kotlin line 105"), self.common_prefix) }

    pub fn is_in_extension(&self, field: Field) -> bool { field_tenant_of(field) != tenant_of(field.containing_def) }

    pub fn has_external_type(&self, field: Field) -> bool { field_tenant_of(field) != field_base_tenant_of(field) }
}

// Kotlin line 114
pub fn tenant() -> String { todo!("property initialization at Kotlin line 114") }

// Kotlin line 121
pub fn field_tenant() -> String { todo!("property initialization at Kotlin line 121") }

// Kotlin line 129
pub fn in_extension() -> bool { todo!("property initialization at Kotlin line 129") }

// Kotlin line 137
pub fn has_external_type() -> bool { todo!("property initialization at Kotlin line 137") }
