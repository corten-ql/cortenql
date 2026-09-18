// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/tenantloading/ExecutionRegistryConfigSourceCollector.kt
use std::collections::{HashMap, HashSet};
use vd_shared_bootstrap::viaduct_resource_indexes::ViaductResourceIndexes;
use vd_engine_api::module_config_source::ModuleConfigSource;
use vd_service_api::input_stream_source::InputStreamSource;
use vd_shared_utils::classpath_resource_index::ClasspathResourceIndex;
use vd_shared_utils::viaduct_resource_paths::ViaductResourceClaims;
use vd_shared_utils::viaduct_resource_paths::ViaductResourcePaths;
use vd_shared_utils::classpath_resource_index::require_resource_url;

// Kotlin line 12
pub const REGISTRY_RESOURCE_PATH: &'static str = "META-INF/${ViaductResourcePaths.MANIFEST_ROOT}";

// Kotlin line 14
pub struct ExecutionRegistryConfigSourceCollector {

}

impl ExecutionRegistryConfigSourceCollector {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn from_resources(&self, package_prefix: Option<String>) -> Vec<ModuleConfigSource> { from_resources(package_prefix, discovery_class_loader()) }

    pub fn from_resources_if_present(&self) -> Vec<ModuleConfigSource> { from_resources(None, discovery_class_loader(), false) }

    pub fn from_resources(&self, package_prefix: Option<String>, class_loader: ClassLoader, require_index: bool) -> Vec<ModuleConfigSource> {
        let prefix = format!("{}/", registry_resource_path);
        let index = ClasspathResourceIndex::load(ViaductResourceIndexes::execution_registry, class_loader);
        if index == None {
            todo!("translate CallExpression at Kotlin line 28");
            return vec![];
        };
        let claims = ViaductResourceClaims::new();
        let paths = index.paths.todo!("translate CallExpression at Kotlin line 37").todo!("translate CallExpression at Kotlin line 37");
        return from_resource_paths(paths, class_loader);
    }

    pub fn from_resource_paths(&self, paths: Vec<String>) -> Vec<ModuleConfigSource> { from_resource_paths(paths, discovery_class_loader()) }

    fn discovery_class_loader(&self) -> ClassLoader { Thread::current_thread()::context_class_loader.unwrap_or_else(|| todo!("translate ClassLiteralExpression at Kotlin line 47").java.class_loader) }

    pub fn from_resource_paths(&self, paths: Vec<String>, class_loader: ClassLoader) -> Vec<ModuleConfigSource> {
        let sorted_paths = paths.to_list().sorted();
        todo!("translate CallExpression at Kotlin line 54");
        todo!("translate CallExpression at Kotlin line 55");
        let sources = sorted_paths.todo!("translate CallExpression at Kotlin line 57");
        return ModuleConfigSource::require_unique_keys(sources);
    }
}
