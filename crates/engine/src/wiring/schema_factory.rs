//! Loads the schema of an application from SDL or from files.
use std::fmt;
use std::path::Path;

use apollo_compiler::ast::Definition;
use cortenql_errors::error::{Error, Kind};
use cortenql_graphql::default_schema_factory::{add_defaults, is_default_scalar, AddDefaults};
use cortenql_graphql::graphql_schema::{GraphQLSchema, SchemaProblem};
use cortenql_graphql::schema::schema_definition_reconciler;
use cortenql_graphql::type_definition_registry::TypeDefinitionRegistry;

use crate::api::engine_schema::EngineSchema;

/// The schema could not be loaded. A schema that loads but is not valid is a [`SchemaProblem`].
#[derive(Debug, Clone)]
pub struct CortenQLSchemaLoadError {
    /// What went wrong, with the names of the files where that helps.
    pub message: String,
    /// The failure of the parser, if there was one.
    pub cause: Option<Error>,
}
impl fmt::Display for CortenQLSchemaLoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}
impl From<CortenQLSchemaLoadError> for Error {
    fn from(error: CortenQLSchemaLoadError) -> Self {
        let cause = error.cause.clone();
        Self::of_kind(Kind::Resolver, error, cause)
    }
}
/// A [`CortenQLSchemaLoadError`] as an `Error`.
fn load_error(message: String, cause: Option<Error>) -> Error {
    CortenQLSchemaLoadError { message, cause }.into()
}

/// Adds CortenQL's own definitions, such as the root types, which the SDL only extends.
pub fn from_sdl(sdl: &str) -> Result<EngineSchema, Error> {
    if sdl.trim().is_empty() {
        let message = "GraphQL schema SDL is empty or contains only whitespace. Please provide a valid GraphQL \
                       schema definition.";
        return Err(load_error(message.into(), None));
    }
    let mut registry = TypeDefinitionRegistry::parse(sdl, "schema.graphqls").map_err(|error| {
        let message = format!("Failed to parse GraphQL schema. Original error: {}", error);
        load_error(message, Some(error))
    })?;
    add_own_definitions(&mut registry)?;
    assemble(registry)
}

/// For a registry that already contains CortenQL's own definitions.
#[cfg(test)]
pub(crate) fn from_prebuilt_type_definition_registry(registry: TypeDefinitionRegistry) -> Result<EngineSchema, Error> {
    assemble(registry)
}

/// Reads the schema from files, and adds CortenQL's own definitions like [`from_sdl`].
pub fn from_files<P: AsRef<Path>>(files: &[P]) -> Result<EngineSchema, Error> {
    let read = |file: &P| {
        let path = file.as_ref();
        let content = std::fs::read_to_string(path).map_err(|error| {
            load_error(format!("Could not read GraphQL schema file {}: {error}", path.display()), None)
        })?;
        Ok((path.display().to_string(), content))
    };
    from_sources(files.iter().map(read).collect::<Result<Vec<_>, Error>>()?)
}

/// Like [`from_files`], with the name and the content of each file.
pub fn from_sources(sources: Vec<(String, String)>) -> Result<EngineSchema, Error> {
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
    let schema = schema_definition_reconciler::parse_sources(sources).and_then(|mut registry| {
        add_own_definitions(&mut registry)?;
        assemble(registry)
    });
    schema.map_err(|error| {
        if error.is::<SchemaProblem>() {
            return error;
        }
        let message = format!("Failed to parse GraphQL schema from files: {names}. Original error: {}", error);
        load_error(message, Some(error))
    })
}

/// Adds CortenQL's own definitions, such as the root types and the directives.
fn add_own_definitions(registry: &mut TypeDefinitionRegistry) -> Result<(), Error> {
    add_defaults(registry, AddDefaults::default())
        .map_err(|error| load_error("Failed to add default schema components.".into(), Some(error)))
}

/// Builds the schema. Scalars have to be known to CortenQL.
fn assemble(registry: TypeDefinitionRegistry) -> Result<EngineSchema, Error> {
    for definition in registry.type_definitions() {
        let Definition::ScalarTypeDefinition(scalar) = definition else { continue };
        if !is_default_scalar(&scalar.name) {
            let message = format!("There is no scalar implementation for the named '{}' scalar type", scalar.name);
            return Err(SchemaProblem::new(message).into());
        }
    }
    Ok(EngineSchema::new(GraphQLSchema::make_unexecutable_schema(registry)?))
}
