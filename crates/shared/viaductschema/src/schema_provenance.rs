// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/SchemaProvenance.kt
use std::collections::{HashMap, HashSet};
use vd_shared_graphql::default_schema_factory::DefaultSchemaFactory;
use vd_shared_utils::viaduct_resource_paths::ViaductResourcePaths;

// Kotlin line 6
#[derive(Debug, Clone, PartialEq)]
pub struct SchemaProvenance {
    pub scope: String,
    pub owner: Option<String>,
    pub generator: Option<String>,
    pub relative_path: String,
    pub supplying_plugin: Option<String>,
    pub tenant_module: Option<String>,
}

impl SchemaProvenance {
    pub fn new(scope: String, owner: Option<String>, generator: Option<String>, relative_path: String) -> Self {
        Self { scope, owner, generator, relative_path, supplying_plugin: todo!("derive property at Kotlin line 12"), tenant_module: todo!("derive property at Kotlin line 13") }
    }
}

pub struct SchemaProvenance_Companion {
    pub plugin_directory: String,
    pub builtin_schema_file: String,
}

impl SchemaProvenance_Companion {
    pub fn new() -> Self {
        Self { plugin_directory: "viaduct/schema/plugin".to_owned(), builtin_schema_file: "viaduct/central-schema/plugin/viaduct.core/generated/viaduct.core/BUILTIN_SCHEMA.graphqls".to_owned() }
    }

    pub fn module_id_from_package(&self, tenant_package: String, tenant_package_prefix: Option<String>) -> String {
        let package_name = tenant_package.trim('.');
        let prefix = todo!("translate SafeQualifiedExpression at Kotlin line 24");
        let module_id = if prefix != None && package_name.starts_with(format!("{}.", prefix)) { package_name.remove_prefix(format!("{}.", prefix)) } else { package_name };
        require_path_segment(module_id);
        return module_id;
    }

    pub fn module_name_from_id(&self, module_id: String) -> String { module_id.replace('.', '/') }

    pub fn plugin_error(&self, plugins: Vec<String>, message: String) -> String { "Internal framework/plugin error".to_owned() + (if plugins.is_empty() { "".to_owned() } else { todo!("translate StringTemplateExpression at Kotlin line 37") }) + format!(": {}", message) }

    pub fn module_source_directory(&self, module_id: String) -> String { directory("module".to_owned(), module_id) }

    pub fn module_generated_directory(&self, module_id: String, plugin_id: String) -> String { directory("module".to_owned(), module_id, plugin_id) }

    pub fn plugin_source_directory(&self, plugin_id: String) -> String { directory("plugin".to_owned(), plugin_id) }

    pub fn plugin_generated_directory(&self, plugin_id: String, generator_id: String) -> String { directory("plugin".to_owned(), plugin_id, generator_id) }

    pub fn application_source_directory(&self, partition: String) -> String {
        require_path_segment(partition);
        return todo!("translate StringTemplateExpression at Kotlin line 55");
    }

    fn directory(&self, scope: String, owner: Option<String>, generator: Option<String>) -> String {
        todo!("translate SafeQualifiedExpression at Kotlin line 63");
        todo!("translate SafeQualifiedExpression at Kotlin line 64");
        let prefix = if scope == "plugin".to_owned() { self.plugin_directory } else { format!("viaduct/schema/{}", scope) };
        return prefix + (todo!("translate SafeQualifiedExpression at Kotlin line 66").unwrap_or_else(|| "".to_owned())) + (todo!("translate SafeQualifiedExpression at Kotlin line 66").unwrap_or_else(|| "/source".to_owned()));
    }

    fn require_path_segment(&self, value: String) -> Inferred { ViaductResourcePaths::require_id(value) }

    pub fn parse(&self, source_name: Option<String>) -> Option<SchemaProvenance> {
        if source_name == None || todo!("translate CallExpression at Kotlin line 73").is_failure { return None };
        let parts = source_name.split('/');
        let scope = parts[2];
        let origin_index = if scope == "application".to_owned() { 3 } else { 4 };
        let generator = if parts[origin_index] == "generated".to_owned() { parts[origin_index + 1] } else { None };
        return SchemaProvenance::new(scope, if scope == "application".to_owned() { None } else { parts[3] }, generator, parts.drop(origin_index + if generator == None { 1 } else { 2 }).join_to_string("/".to_owned()));
    }

    pub fn is_plugin_scalar(&self, scalar: Scalar) -> bool { is_plugin_scalar(scalar.name, todo!("translate SafeQualifiedExpression at Kotlin line 87")) }

    pub fn is_plugin_scalar(&self, name: String, source_name: Option<String>) -> bool { !DefaultSchemaFactory::is_default_scalar(name) && todo!("translate SafeQualifiedExpression at Kotlin line 92") != None }
}
