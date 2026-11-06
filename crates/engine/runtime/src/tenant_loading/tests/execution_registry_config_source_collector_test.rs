// Ported from ExecutionRegistryConfigSourceCollectorTest.kt
use std::io;
use std::sync::Arc;

use vd_engine_api::module_config_source::ModuleConfigSource;
use vd_shared_bootstrap::viaduct_resource_indexes::ViaductResourceIndexes;
use vd_shared_errors::throwable::{IllegalArgumentException, Throwable};
use vd_shared_utils::class_loader::{ClassLoader, Resource};

use crate::tenant_loading::execution_registry_config_source_collector::{
    from_resource_paths, from_resources, from_resources_if_present,
};

/// Resources by their paths. A path can occur more than once.
struct Resources(Vec<(String, String)>);
impl ClassLoader for Resources {
    fn get_resources(&self, path: &str) -> io::Result<Vec<Resource>> {
        let found = self.0.iter().enumerate().filter(|(_, (name, _))| name == path);
        let resource = |(index, (name, content)): (usize, &(String, String))| Resource {
            url: format!("test:{index}/{name}"),
            content: content.clone().into_bytes().into(),
        };
        Ok(found.map(resource).collect())
    }
}
fn resources(files: &[(&str, &str)]) -> Resources {
    Resources(files.iter().map(|(path, content)| (path.to_string(), content.to_string())).collect())
}
/// All files that are given are in the index.
fn indexed(files: &[(&str, &str)]) -> Resources {
    let mut paths: Vec<_> = files.iter().map(|(path, _)| *path).collect();
    paths.sort_unstable();
    let mut all = resources(files);
    all.0.push((ViaductResourceIndexes::EXECUTION_REGISTRY.into(), paths.join("\n") + "\n"));
    all
}

fn path(package: &str) -> String {
    let generator = "com.airbnb.viaduct.module-gradle-plugin";
    format!("META-INF/viaduct/execution-manifest/module/{package}/generated/{generator}/{package}.json")
}
fn config(tenant_name: &str) -> String {
    format!(
        r#"{{ "version": "1", "executorFactory": "com.example.ExecutorFactory", "tenantName": "{tenant_name}",
            "apiName": "kotlin", "nodes": [], "fields": [] }}"#
    )
}
fn tenants(sources: Result<Vec<ModuleConfigSource>, Throwable>) -> Vec<String> {
    sources.unwrap().iter().map(|source| source.tenant_name().to_owned()).collect()
}
#[track_caller]
fn assert_refused(sources: Result<Vec<ModuleConfigSource>, Throwable>, parts: &[&str]) {
    let error = sources.unwrap_err();
    assert!(error.is::<IllegalArgumentException>());
    parts.iter().for_each(|part| assert!(error.to_string().contains(part), "{part} in {error}"));
}

#[test]
fn only_indexed_resources_of_the_package_are_read() {
    let [inner, package, similar, other, unlisted] =
        ["com.example.indexed", "com.example", "com.exampleish", "com.other", "com.example.unlisted"].map(path);
    let (first, second) = (config("indexed"), config("package"));
    let mut loader = indexed(&[(&inner, &first), (&package, &second), (&similar, "no config"), (&other, "nor this")]);
    loader.0.push((unlisted, "nor this".into()));
    let loader = Arc::new(loader);
    assert_eq!(["indexed", "package"], tenants(from_resources(Some("com.example"), loader.clone()))[..]);
    assert!(tenants(from_resources(Some("com.nomatch"), loader.clone())).is_empty());
    // Without a prefix the others are read too, and the error names the first one.
    let similar = format!("manifest '{similar}': ");
    assert_refused(from_resources(None, loader.clone()), &[&similar]);
    assert_refused(from_resources_if_present(loader), &[&similar]);

    let loader = Arc::new(indexed(&[(&inner, &first), (&package, &second)]));
    assert_eq!(["indexed", "package"], tenants(from_resources(None, loader.clone()))[..]);
    assert_eq!(["indexed", "package"], tenants(from_resources_if_present(loader))[..]);
}

#[test]
fn paths_that_are_the_same_on_some_systems_are_refused() {
    let first = "META-INF/viaduct/execution-manifest/module/catalog/generated/dev.generator/Resolvers.json";
    let second = first.replace("Resolvers", "resolvers");
    let loader = indexed(&[(first, ""), (&second, "")]);
    assert_refused(from_resources(None, Arc::new(loader)), &[first, &second]);
}

#[test]
fn old_paths_are_ignored() {
    let loader = indexed(&[("META-INF/viaduct/modules/com.example.legacy.json", &config("legacy"))]);
    assert!(tenants(from_resources(None, Arc::new(loader))).is_empty());
}

#[test]
fn the_index_can_be_optional() {
    let empty = || Arc::new(resources(&[]));
    let parts = [
        "includeViaductApplication in settings.gradle.kts",
        "supply module config sources explicitly",
        "plugins compatible with this runtime",
        "Replace legacy META-INF/viaduct/modules manifests",
    ];
    assert_refused(from_resources(None, empty()), &parts);
    assert!(tenants(from_resources_if_present(empty())).is_empty());
}

#[test]
fn exact_paths() {
    let (alpha, beta) = (path("com.example.alpha"), path("com.example.beta"));
    let loader = resources(&[(&alpha, &config("alpha")), (&beta, &config("beta"))]);
    assert_eq!(["alpha", "beta"], tenants(from_resource_paths([&*beta, &alpha], &loader))[..]);
    assert_refused(from_resource_paths([""], &loader), &["must not be blank"]);
    assert_refused(from_resource_paths([&*alpha, &alpha], &loader), &["must be unique"]);

    let missing = path("com.example.missing");
    assert_refused(from_resource_paths([&*missing], &loader), &[&missing, "found 0"]);
    let twice = resources(&[(&alpha, &config("first")), (&alpha, &config("second"))]);
    assert_refused(from_resource_paths([&*alpha], &twice), &[&alpha, "found 2"]);
    let same_tenant = resources(&[(&alpha, &config("duplicate")), (&beta, &config("duplicate"))]);
    assert_refused(from_resource_paths([&*alpha, &beta], &same_tenant), &["duplicate"]);
}
