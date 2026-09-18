// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/tenantloading/ExecutionRegistryConfigSourceCollectorTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_bootstrap::viaduct_resource_indexes::ViaductResourceIndexes;

// Kotlin line 16
pub struct ExecutionRegistryConfigSourceCollectorTest {
    pub temp_dir: Path,
}

impl ExecutionRegistryConfigSourceCollectorTest {
    pub fn new() -> Self {
        Self { temp_dir: todo!("derive property at Kotlin line 17") }
    }

    pub fn from_resources_loads_only_indexed_resources_within_the_package_boundary(&self) {
        let matching_path = "META-INF/viaduct/execution-manifest/module/com.example.indexed/generated/com.airbnb.viaduct.module-gradle-plugin/com.example.indexed.json".to_owned();
        let package_path = "META-INF/viaduct/execution-manifest/module/com.example/generated/com.airbnb.viaduct.module-gradle-plugin/com.example.json".to_owned();
        let lookalike_path = "META-INF/viaduct/execution-manifest/module/com.exampleish/generated/com.airbnb.viaduct.module-gradle-plugin/com.exampleish.json".to_owned();
        let unrelated_path = "META-INF/viaduct/execution-manifest/module/com.other.unrelated/generated/com.airbnb.viaduct.module-gradle-plugin/com.other.unrelated.json".to_owned();
        let paths = vec![matching_path, package_path, lookalike_path, unrelated_path].sorted();
        write_resource(ViaductResourceIndexes::execution_registry, paths.join_to_string("\n".to_owned(), "\n".to_owned()));
        write_resource(matching_path, registry_json("indexed".to_owned()));
        write_resource(package_path, registry_json("package".to_owned()));
        write_resource(lookalike_path, "not a module config".to_owned());
        write_resource(unrelated_path, "not a module config".to_owned());
        write_resource("META-INF/viaduct/execution-manifest/module/com.example.unlisted/generated/com.airbnb.viaduct.module-gradle-plugin/com.example.unlisted.json".to_owned(), "not a module config".to_owned());
        URLClassLoader::new(vec![self.temp_dir.to_uri().to_url()], None)::todo!("translate CallExpression at Kotlin line 34");
    }

    pub fn indexed_manifests_reject_portable_path_aliases_before_parsing(&self) {
        let first = "META-INF/viaduct/execution-manifest/module/catalog/generated/dev.generator/Resolvers.json".to_owned();
        let second = first.replace("Resolvers.json".to_owned(), "resolvers.json".to_owned());
        write_resource(ViaductResourceIndexes::execution_registry, format!("{}\n{}\n", first, second));
        URLClassLoader::new(vec![self.temp_dir.to_uri().to_url()], None)::todo!("translate CallExpression at Kotlin line 47");
    }

    pub fn indexed_legacy_module_paths_are_not_discovered(&self) {
        let legacy = "META-INF/viaduct/modules/com.example.legacy.json".to_owned();
        write_resource(ViaductResourceIndexes::execution_registry, format!("{}\n", legacy));
        write_resource(legacy, registry_json("legacy".to_owned()));
        URLClassLoader::new(vec![self.temp_dir.to_uri().to_url()], None)::todo!("translate CallExpression at Kotlin line 61");
    }

    pub fn a_missing_index_fails_required_discovery_and_returns_no_optional_sources(&self) {
        URLClassLoader::new(vec![self.temp_dir.to_uri().to_url()], None)::todo!("translate CallExpression at Kotlin line 68");
    }

    pub fn from_resources_returns_matching_module_config_sources(&self) {
        let tenant_names = ExecutionRegistryConfigSourceCollector::from_resources("com.example".to_owned())::todo!("translate CallExpression at Kotlin line 84")::to_set();
        assert_eq!(set_of("bootstrapped".to_owned(), "test".to_owned(), "unknown".to_owned()), tenant_names);
    }

    pub fn from_resources_without_prefix_returns_module_config_sources(&self) {
        let tenant_names = ExecutionRegistryConfigSourceCollector::from_resources()::todo!("translate CallExpression at Kotlin line 99");
        assert!(todo!("translate BinaryExpression at Kotlin line 101"));
    }

    pub fn from_resources_returns_empty_list_for_unmatched_prefix(&self) {
        assert_eq!(vec![], ExecutionRegistryConfigSourceCollector::from_resources("com.nomatch".to_owned()));
    }

    pub fn from_resource_paths_loads_exact_resources_in_path_order(&self) {
        let alpha_path = "META-INF/viaduct/execution-manifest/module/com.example.alpha/generated/com.airbnb.viaduct.module-gradle-plugin/com.example.alpha.json".to_owned();
        let beta_path = "META-INF/viaduct/execution-manifest/module/com.example.beta/generated/com.airbnb.viaduct.module-gradle-plugin/com.example.beta.json".to_owned();
        write_resource(alpha_path, registry_json("alpha".to_owned()));
        write_resource(beta_path, registry_json("beta".to_owned()));
        URLClassLoader::new(vec![self.temp_dir.to_uri().to_url()], None)::todo!("translate CallExpression at Kotlin line 116");
    }

    pub fn from_resource_paths_requires_every_resource(&self) {
        let missing_path = "META-INF/viaduct/execution-manifest/module/com.example.missing/generated/com.airbnb.viaduct.module-gradle-plugin/com.example.missing.json".to_owned();
        URLClassLoader::new(vec![self.temp_dir.to_uri().to_url()], None)::todo!("translate CallExpression at Kotlin line 130");
    }

    pub fn from_resource_paths_rejects_duplicate_classpath_resources(&self) {
        let path = "META-INF/viaduct/execution-manifest/module/com.example.duplicate/generated/com.airbnb.viaduct.module-gradle-plugin/com.example.duplicate.json".to_owned();
        let first_root = self.temp_dir.resolve("first".to_owned());
        let second_root = self.temp_dir.resolve("second".to_owned());
        write_resource(first_root, path, registry_json("first".to_owned()));
        write_resource(second_root, path, registry_json("second".to_owned()));
        URLClassLoader::new(vec![first_root.to_uri().to_url(), second_root.to_uri().to_url()], None)::todo!("translate CallExpression at Kotlin line 148");
    }

    pub fn from_resource_paths_rejects_configs_with_the_same_tenant_and_api(&self) {
        let alpha_path = "META-INF/viaduct/execution-manifest/module/com.example.alpha/generated/com.airbnb.viaduct.module-gradle-plugin/com.example.alpha.json".to_owned();
        let beta_path = "META-INF/viaduct/execution-manifest/module/com.example.beta/generated/com.airbnb.viaduct.module-gradle-plugin/com.example.beta.json".to_owned();
        write_resource(alpha_path, registry_json("duplicate".to_owned()));
        write_resource(beta_path, registry_json("duplicate".to_owned()));
        URLClassLoader::new(vec![self.temp_dir.to_uri().to_url()], None)::todo!("translate CallExpression at Kotlin line 165");
    }

    pub fn from_resource_paths_rejects_blank_and_repeated_paths(&self) {
        URLClassLoader::new(vec![self.temp_dir.to_uri().to_url()], None)::todo!("translate CallExpression at Kotlin line 176");
    }

    fn write_resource(&self, path: String, contents: String) -> Inferred { write_resource(self.temp_dir, path, contents) }

    fn write_resource(&self, root: Path, path: String, contents: String) {
        root.resolve(path).todo!("translate CallExpression at Kotlin line 201");
    }

    fn registry_json(&self, tenant_name: String) -> String { todo!("translate StringTemplateExpression at Kotlin line 208").trim_indent() }
}
