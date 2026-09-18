// Draft only. Source core/engine/api/src/main/kotlin/viaduct/engine/api/bootstrap/executionregistry/ModuleConfigSource.kt
use std::collections::{HashMap, HashSet};
use vd_shared_bootstrap::config_key::ConfigKey;
use vd_shared_bootstrap::execution_registry::ExecutionRegistryConfigFile;
use vd_shared_bootstrap::execution_registry::SelectionsBlockConfig;
use vd_service_api::input_stream_source::InputStreamSource;

// Kotlin line 9
#[derive(Debug, Clone, PartialEq)]
pub struct ModuleConfigSource {
    pub tenant_name: String,
    pub api_name: String,
    pub source: InputStreamSource,
    pub config: ExecutionRegistryConfigFile,
    pub key: ConfigKey,
}

impl ModuleConfigSource {
    pub fn new(tenant_name: String, api_name: String, source: InputStreamSource, config: ExecutionRegistryConfigFile) -> Self {
        Self { tenant_name, api_name, source, config, key: todo!("derive property at Kotlin line 16") }
    }
}

pub struct ModuleConfigSource_Companion {

}

impl ModuleConfigSource_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn from(&self, source: InputStreamSource) -> ModuleConfigSource {
        let config = source.open_stream().todo!("translate CallExpression at Kotlin line 30");
        let tenant_name = config.tenant_name.unwrap_or_else(|| todo!("map exception to Result at Kotlin line 32"));
        let api_name = todo!("translate SafeQualifiedExpression at Kotlin line 33").unwrap_or_else(|| todo!("map exception to Result at Kotlin line 34"));
        return ModuleConfigSource::new(tenant_name, api_name, source, config.immutable_snapshot());
    }

    pub fn require_unique_keys(&self, sources: Vec<ModuleConfigSource>) -> Vec<ModuleConfigSource> {
        let duplicates = sources.todo!("translate CallExpression at Kotlin line 60").todo!("translate CallExpression at Kotlin line 60");
        todo!("translate CallExpression at Kotlin line 61");
        return Collections::unmodifiable_list(sources.to_list());
    }

    fn immutable_snapshot(&self) -> ExecutionRegistryConfigFile { copy(Collections::unmodifiable_list(nodes.todo!("translate CallExpression at Kotlin line 72")), Collections::unmodifiable_list(fields.todo!("translate CallExpression at Kotlin line 74")), Collections::unmodifiable_list(named_fragments)) }

    fn immutable_snapshot(&self) -> SelectionsBlockConfig { copy(Collections::unmodifiable_list(variables_providers.todo!("translate CallExpression at Kotlin line 88"))) }

    fn immutable_json_map(&self) -> HashMap<String, Option<KotlinAny>> { Collections::unmodifiable_map(todo!("translate CallExpression at Kotlin line 94")) }

    fn immutable_json_value(&self, value: Option<KotlinAny>) -> Option<KotlinAny> { todo!("translate WhenExpression at Kotlin line 97") }
}
