// Draft only. Source core/service/runtime/src/main/kotlin/viaduct/service/runtime/builtinresolvers/QueryNodeModuleConfigFactory.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::module_config_factory::ModuleConfigFactory;
use vd_engine_api::module_config_source::ModuleConfigSource;

// Kotlin line 7
pub struct QueryNodeModuleConfigFactory {
    full_schema: EngineSchema,
}

impl QueryNodeModuleConfigFactory {
    pub fn new(full_schema: EngineSchema) -> Self {
        Self { full_schema }
    }

    pub fn module_config_source(&self) -> Option<ModuleConfigSource> {
        let query_type = self.full_schema.schema.query_type;
        let fields = todo!("translate CallExpression at Kotlin line 21");
        if fields.is_empty() { return None };
        return build_builtin_module_config_source(TENANT_NAME, API_NAME, todo!("translate ClassLiteralExpression at Kotlin line 30").java.name, fields);
    }
}

pub struct QueryNodeModuleConfigFactory_Companion {
    pub tenant_name: String,
    pub api_name: String,
    attribution: String,
}

impl QueryNodeModuleConfigFactory_Companion {
    pub fn new() -> Self {
        Self { tenant_name: "viaduct.builtin.query_node".to_owned(), api_name: "builtin_query_node".to_owned(), attribution: "query-node-resolver".to_owned() }
    }
}
