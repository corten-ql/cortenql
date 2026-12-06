//! Loads the schema of an application from SDL or from its resources.
use std::fmt;
use std::sync::Arc;

use apollo_compiler::ast::Definition;
use regex::Regex;
use vd_engine_api::engine_schema::EngineSchema;
use vd_shared_bootstrap::viaduct_resource_indexes::ViaductResourceIndexes;
use vd_shared_errors::throwable::{IllegalArgumentException, Throwable, ViaductException};
use vd_shared_graphql::default_schema_factory::{add_defaults, is_default_scalar, AddDefaults};
use vd_shared_graphql::graph_ql_schema::{GraphQLSchema, SchemaProblem};
use vd_shared_graphql::type_definition_registry::TypeDefinitionRegistry;
use vd_shared_utils::class_loader::ClassLoader;
use vd_shared_utils::classpath_resource_index::ClasspathResourceIndex;
use vd_shared_utils::viaduct_resource_paths::{ViaductResourceClaims, ViaductResourcePaths};
use vd_shared_viaductschema::schema_definition_reconciler;
use vd_shared_viaductschema::schema_provenance::SchemaProvenance;
use vd_shared_viaductschema::validation::type_rules::PluginScalarReferencesRule;
use vd_shared_viaductschema::validation::SchemaValidator;
use vd_shared_viaductschema::viaduct_schema::ViaductSchema;

/// The schema could not be loaded. A schema that loads but is not valid is a [`SchemaProblem`].
#[derive(Debug, Clone)]
pub struct ViaductSchemaLoadException {
    pub message: String,
    pub cause: Option<Throwable>,
}
impl fmt::Display for ViaductSchemaLoadException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}
impl std::error::Error for ViaductSchemaLoadException {}
impl ViaductException for ViaductSchemaLoadException {
    fn throwable_cause(&self) -> Option<&Throwable> {
        self.cause.as_ref()
    }
}
fn load_error(message: String, cause: Option<Throwable>) -> Throwable {
    ViaductSchemaLoadException { message, cause }.into()
}

/// Adds Viaduct's own definitions, such as the root types, which the SDL only extends.
pub fn from_sdl(sdl: &str) -> Result<EngineSchema, Throwable> {
    if sdl.trim().is_empty() {
        let message = "GraphQL schema SDL is empty or contains only whitespace. Please provide a valid GraphQL \
                       schema definition.";
        return Err(load_error(message.into(), None));
    }
    let registry = TypeDefinitionRegistry::parse(sdl, "schema.graphqls").map_err(|error| {
        let message = format!("Failed to parse GraphQL schema. Original error: {}", &*error);
        load_error(message, Some(error))
    })?;
    with_defaults(registry)
}

/// For a registry that already contains Viaduct's own definitions.
#[cfg(test)]
pub(crate) fn from_prebuilt_type_definition_registry(
    registry: TypeDefinitionRegistry,
) -> Result<EngineSchema, Throwable> {
    assemble(registry)
}

/// Which of the indexed schema files to load.
#[derive(Debug, Clone, Default)]
pub struct SchemaFiles {
    /// Only files in this package, with dots between the directories.
    pub package_prefix: Option<String>,
    /// Only files whose whole path matches. Without it, those that end with `graphqls`.
    pub included: Option<String>,
}

/// Loads the files that the build has listed in an index.
pub fn from_resources(files: &SchemaFiles, class_loader: Arc<dyn ClassLoader>) -> Result<EngineSchema, Throwable> {
    let pattern = files.included.as_deref().unwrap_or(".*graphqls");
    let included = Regex::new(&format!("^(?:{pattern})$"));
    let included = included.map_err(|error| IllegalArgumentException::new(error.to_string()))?;
    let directory = files.package_prefix.as_ref().map(|prefix| prefix.replace('.', "/"));
    let is_in_package = |path: &str| {
        let Some(directory) = &directory else { return true };
        path.strip_prefix(&**directory).is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
    };

    let index_path = ViaductResourceIndexes::SCHEMA;
    let index = ClasspathResourceIndex::load(index_path, class_loader)?.ok_or_else(|| {
        IllegalArgumentException::new(format!(
            "No Viaduct schema resource index found at '{index_path}'. Declare the application with \
             includeViaductApplication in settings.gradle.kts and rebuild, or supply schema SDL explicitly."
        ))
    })?;
    let mut claims = ViaductResourceClaims::new();
    let (mut urls, mut contents) = (vec![], vec![]);
    for path in index.paths.iter().filter(|path| is_in_package(path) && included.is_match(path)) {
        let canonical = ViaductResourcePaths::from_archive(path)?;
        if !canonical.starts_with("viaduct/final-schema/") {
            let message = format!("Invalid indexed final-schema resource '{path}'");
            return Err(IllegalArgumentException::new(message).into());
        }
        claims.claim(&canonical, path)?;
        let resource = index.resource_url(path)?;
        let content = resource.read_text();
        if content.is_empty() {
            log::warn!("Empty schema file found: {}", resource.url);
        }
        urls.push(resource.url);
        contents.push((canonical, content));
    }
    log::debug!("Got {} resources for pattern {pattern}", urls.len());

    if urls.is_empty() {
        let prefix = files.package_prefix.as_deref().unwrap_or("null");
        let message = format!(
            "No GraphQL schema files found matching pattern '{pattern}' in package prefix '{prefix}'. Please ensure \
             your .graphqls files are available in the classpath."
        );
        return Err(load_error(message, None));
    }
    let urls = urls.join(", ");
    if contents.iter().all(|(_, content)| content.trim().is_empty()) {
        let message = format!(
            "All GraphQL schema files are empty. Found files: {urls}. Please ensure your .graphqls files contain \
             valid GraphQL schema definitions."
        );
        return Err(load_error(message, None));
    }
    schema_definition_reconciler::parse_sources(contents).and_then(with_defaults).map_err(|error| {
        if error.is::<SchemaProblem>() {
            return error;
        }
        let message = format!("Failed to parse GraphQL schema from files: {urls}. Original error: {}", &*error);
        load_error(message, Some(error))
    })
}

fn with_defaults(mut registry: TypeDefinitionRegistry) -> Result<EngineSchema, Throwable> {
    add_defaults(&mut registry, AddDefaults::default())
        .map_err(|error| load_error("Failed to add default schema components.".into(), Some(error)))?;
    assemble(registry)
}

/// Scalars have to be known to Viaduct or be from a plugin. The engine treats the latter like `JSON`.
fn assemble(registry: TypeDefinitionRegistry) -> Result<EngineSchema, Throwable> {
    let mut has_plugin_scalars = false;
    for definition in registry.type_definitions() {
        let Definition::ScalarTypeDefinition(scalar) = definition else { continue };
        let file = registry.source_location(scalar.location()).and_then(|location| location.source_name);
        if SchemaProvenance::is_plugin_scalar_name(&scalar.name, file.as_deref()) {
            has_plugin_scalars = true;
        } else if !is_default_scalar(&scalar.name) {
            let message = format!("There is no scalar implementation for the named '{}' scalar type", scalar.name);
            return Err(SchemaProblem::new(message).into());
        }
    }
    let schema = GraphQLSchema::make_unexecutable_schema(registry)?;
    if has_plugin_scalars {
        let model = ViaductSchema::from_type_definition_registry(schema.registry())?;
        let errors = SchemaValidator::new(vec![vec![Box::new(PluginScalarReferencesRule)]]).validate(&model);
        if !errors.is_empty() {
            let errors: Vec<_> = errors.iter().map(|it| format!("{}: {}", it.location, it.message)).collect();
            return Err(IllegalArgumentException::new(errors.join("\n")).into());
        }
    }
    Ok(EngineSchema::new(schema))
}
