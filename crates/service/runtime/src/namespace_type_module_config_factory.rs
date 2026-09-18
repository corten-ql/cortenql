// Draft only. Source core/service/runtime/src/main/kotlin/viaduct/service/runtime/builtinresolvers/NamespaceTypeModuleConfigFactory.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::module_config_factory::ModuleConfigFactory;
use vd_engine_api::module_config_source::ModuleConfigSource;

// Kotlin line 7
pub struct NamespaceTypeModuleConfigFactory {
    full_schema: EngineSchema,
}

impl NamespaceTypeModuleConfigFactory {
    pub fn new(full_schema: EngineSchema) -> Self {
        Self { full_schema }
    }

    pub fn module_config_source(&self) -> Option<ModuleConfigSource> {
        let fields = namespace_field_coordinates(self.full_schema).todo!("translate CallExpression at Kotlin line 21");
        if fields.is_empty() { return None };
        return build_builtin_module_config_source(TENANT_NAME, API_NAME, todo!("translate ClassLiteralExpression at Kotlin line 29").java.name, fields);
    }
}

pub struct NamespaceTypeModuleConfigFactory_Companion {
    pub tenant_name: String,
    pub api_name: String,
    attribution: String,
}

impl NamespaceTypeModuleConfigFactory_Companion {
    pub fn new() -> Self {
        Self { tenant_name: "viaduct.builtin.namespace_type".to_owned(), api_name: "builtin_namespace_type".to_owned(), attribution: "namespace-type-resolver".to_owned() }
    }
}
