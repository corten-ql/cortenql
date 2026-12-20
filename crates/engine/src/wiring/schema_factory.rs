//! Loads the schema of an application from SDL or from files.
use std::fmt;
use std::path::Path;

use apollo_compiler::ast::Definition;
use cortenql_errors::throwable::{CortenQLException, IllegalArgumentException, Throwable};
use cortenql_graphql::default_schema_factory::{add_defaults, is_default_scalar, AddDefaults};
use cortenql_graphql::graphql_schema::{GraphQLSchema, SchemaProblem};
use cortenql_graphql::schema::cortenql_schema::CortenQLSchema;
use cortenql_graphql::schema::schema_definition_reconciler;
use cortenql_graphql::schema::schema_provenance::SchemaProvenance;
use cortenql_graphql::schema::validation::type_rules::PluginScalarReferencesRule;
use cortenql_graphql::schema::validation::SchemaValidator;
use cortenql_graphql::type_definition_registry::TypeDefinitionRegistry;

use crate::api::engine_schema::EngineSchema;

/// The schema could not be loaded. A schema that loads but is not valid is a [`SchemaProblem`].
#[derive(Debug, Clone)]
pub struct CortenQLSchemaLoadException {
    /// What went wrong, with the names of the files where that helps.
    pub message: String,
    /// The failure of the parser, if there was one.
    pub cause: Option<Throwable>,
}
impl fmt::Display for CortenQLSchemaLoadException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}
impl std::error::Error for CortenQLSchemaLoadException {}
impl CortenQLException for CortenQLSchemaLoadException {
    fn throwable_cause(&self) -> Option<&Throwable> {
        self.cause.as_ref()
    }
}
/// A [`CortenQLSchemaLoadException`] as a `Throwable`.
fn load_error(message: String, cause: Option<Throwable>) -> Throwable {
    CortenQLSchemaLoadException { message, cause }.into()
}

/// Adds CortenQL's own definitions, such as the root types, which the SDL only extends.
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

/// For a registry that already contains CortenQL's own definitions.
#[cfg(test)]
pub(crate) fn from_prebuilt_type_definition_registry(
    registry: TypeDefinitionRegistry,
) -> Result<EngineSchema, Throwable> {
    assemble(registry)
}

/// Reads the schema from files, and adds CortenQL's own definitions like [`from_sdl`].
pub fn from_files<P: AsRef<Path>>(files: &[P]) -> Result<EngineSchema, Throwable> {
    let read = |file: &P| {
        let path = file.as_ref();
        let content = std::fs::read_to_string(path).map_err(|error| {
            load_error(format!("Could not read GraphQL schema file {}: {error}", path.display()), None)
        })?;
        Ok((path.display().to_string(), content))
    };
    from_sources(files.iter().map(read).collect::<Result<Vec<_>, Throwable>>()?)
}

/// Like [`from_files`], with the name and the content of each file.
///
/// A file named like `cortenql/final-schema/plugin/<plugin>/source/<file>` comes from a plugin. Its
/// scalars need no implementation, and the engine treats them like `JSON`.
pub fn from_sources(sources: Vec<(String, String)>) -> Result<EngineSchema, Throwable> {
    if sources.is_empty() {
        return Err(load_error("No GraphQL schema files were given.".into(), None));
    }
    for (name, content) in &sources {
        if content.is_empty() {
            log::warn!("Empty schema file found: {name}");
        }
    }
    let names: Vec<_> = sources.iter().map(|(name, _)| name.as_str()).collect();
    let names = names.join(", ");
    if sources.iter().all(|(_, content)| content.trim().is_empty()) {
        let message = format!(
            "All GraphQL schema files are empty. Found files: {names}. Please ensure your .graphqls files contain \
             valid GraphQL schema definitions."
        );
        return Err(load_error(message, None));
    }
    schema_definition_reconciler::parse_sources(sources).and_then(with_defaults).map_err(|error| {
        if error.is::<SchemaProblem>() {
            return error;
        }
        let message = format!("Failed to parse GraphQL schema from files: {names}. Original error: {}", &*error);
        load_error(message, Some(error))
    })
}

/// Adds CortenQL's own definitions and builds the schema.
fn with_defaults(mut registry: TypeDefinitionRegistry) -> Result<EngineSchema, Throwable> {
    add_defaults(&mut registry, AddDefaults::default())
        .map_err(|error| load_error("Failed to add default schema components.".into(), Some(error)))?;
    assemble(registry)
}

/// Scalars have to be known to CortenQL or be from a plugin. The engine treats the latter like `JSON`.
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
        let model = CortenQLSchema::from_type_definition_registry(schema.registry())?;
        let errors = SchemaValidator::new(vec![vec![Box::new(PluginScalarReferencesRule)]]).validate(&model);
        if !errors.is_empty() {
            let errors: Vec<_> = errors.iter().map(|it| format!("{}: {}", it.location, it.message)).collect();
            return Err(IllegalArgumentException::new(errors.join("\n")).into());
        }
    }
    Ok(EngineSchema::new(schema))
}
