//! Finds the configs of the modules of an application in its resources.
use std::sync::Arc;

use vd_engine_api::module_config_source::ModuleConfigSource;
use vd_service_api::input_stream_source::InputStreamSource;
use vd_shared_bootstrap::viaduct_resource_indexes::ViaductResourceIndexes;
use vd_shared_errors::throwable::{IllegalArgumentException, Throwable};
use vd_shared_utils::class_loader::ClassLoader;
use vd_shared_utils::classpath_resource_index::{require_resource_url, ClasspathResourceIndex};
use vd_shared_utils::viaduct_resource_paths::{ViaductResourceClaims, ViaductResourcePaths};

/// Loads the configs that the build has listed in an index, only those of a package if there is a prefix.
/// Fails if there is no index, or if two of them are for the same tenant and API.
pub fn from_resources(
    package_prefix: Option<&str>,
    class_loader: Arc<dyn ClassLoader>,
) -> Result<Vec<ModuleConfigSource>, Throwable> {
    from_index(package_prefix, class_loader)?.ok_or_else(|| {
        illegal_argument(format!(
            "No Viaduct execution-registry resource index found at '{}'. Declare the application with \
             includeViaductApplication in settings.gradle.kts and rebuild, or supply module config sources \
             explicitly. Use settings and module language plugins compatible with this runtime. Replace legacy \
             META-INF/viaduct/modules manifests with indexed manifest resources.",
            ViaductResourceIndexes::EXECUTION_REGISTRY
        ))
    })
}

/// Like `from_resources`, but nothing is found if there is no index.
pub fn from_resources_if_present(class_loader: Arc<dyn ClassLoader>) -> Result<Vec<ModuleConfigSource>, Throwable> {
    Ok(from_index(None, class_loader)?.unwrap_or_default())
}

fn from_index(
    package_prefix: Option<&str>,
    class_loader: Arc<dyn ClassLoader>,
) -> Result<Option<Vec<ModuleConfigSource>>, Throwable> {
    let index = ClasspathResourceIndex::load(ViaductResourceIndexes::EXECUTION_REGISTRY, class_loader.clone())?;
    let Some(index) = index else { return Ok(None) };
    let directory = format!("META-INF/{}/", ViaductResourcePaths::MANIFEST_ROOT);
    let mut claims = ViaductResourceClaims::new();
    let mut paths = Vec::new();
    for path in index.paths.iter().filter(|path| path.starts_with(&directory) && path.ends_with(".json")) {
        let canonical = ViaductResourcePaths::from_archive(path)?;
        claims.claim(&canonical, path)?;
        if ViaductResourcePaths::matches_package(&ViaductResourcePaths::manifest_package(&canonical)?, package_prefix) {
            paths.push(path.as_str());
        }
    }
    from_resource_paths(paths, &*class_loader).map(Some)
}

/// Loads exactly these resources, in the order of their paths.
pub fn from_resource_paths<'a>(
    paths: impl IntoIterator<Item = &'a str>,
    class_loader: &dyn ClassLoader,
) -> Result<Vec<ModuleConfigSource>, Throwable> {
    let mut paths: Vec<_> = paths.into_iter().collect();
    paths.sort_unstable();
    if paths.iter().any(|path| path.trim().is_empty()) {
        return Err(illegal_argument("Execution registry resource paths must not be blank"));
    }
    if paths.windows(2).any(|pair| pair[0] == pair[1]) {
        return Err(illegal_argument("Execution registry resource paths must be unique"));
    }
    let load = |path| {
        let source = InputStreamSource::from_resource(require_resource_url(class_loader, path)?);
        // The errors of the parser do not always say where they come from.
        ModuleConfigSource::from(source).map_err(|error| {
            let problem = match error.is::<IllegalArgumentException>() {
                true => "Invalid execution registry manifest",
                false => "Could not read execution registry manifest",
            };
            illegal_argument(format!("{problem} '{path}': {}", &*error))
        })
    };
    let sources = paths.into_iter().map(load).collect::<Result<Vec<_>, Throwable>>()?;
    ModuleConfigSource::require_unique_keys(&sources)?;
    Ok(sources)
}

fn illegal_argument(message: impl Into<String>) -> Throwable {
    IllegalArgumentException(message.into()).into()
}
