//! Generates the Rust types of a schema, for use in a build script:
//!
//! ```ignore
//! // build.rs
//! let out = std::path::Path::new(&std::env::var("OUT_DIR")?).join("schema.rs");
//! crate::generate_from_files(&["src/schema.graphqls"], &out)?;
//!
//! // src/lib.rs
//! #[allow(dead_code)]
//! mod schema {
//!     include!(concat!(env!("OUT_DIR"), "/schema.rs"));
//! }
//! ```
//!
//! For a type `Film` with a field `director` there is a struct `Film`, a `FilmBuilder` and a marker
//! `film::Director` for the field. Arguments of `Query.film` are in `QueryFilmArguments`.
mod generator;
mod names;
mod schema_rules;
mod sources;

use std::collections::HashSet;
use std::path::Path;

use cortenql_errors::throwable::Throwable;
use cortenql_graphql::default_schema_factory::{add_defaults, AddDefaults};
use cortenql_graphql::graphql_schema::GraphQLSchema;
use cortenql_graphql::type_definition_registry::TypeDefinitionRegistry;

pub use cortenql_graphql::schema_files::schema_files;
pub use generator::generate;
use generator::{generate_with, ApiPath};
pub use sources::{find_sources, Source};

/// Reads a schema that does not contain CortenQL's own definitions, and writes the code to `output`.
///
/// For build scripts. The code refers to the `cortenql` crate, like the code of `cortenql::schema!`.
pub fn generate_from_files<P: AsRef<Path>>(schema_files: &[P], output: &Path) -> Result<(), Throwable> {
    let code = generate_with(
        &with_defaults(TypeDefinitionRegistry::parse_files(schema_files)?)?,
        ApiPath::Facade,
        HashSet::new(),
    )?;
    std::fs::write(output, code).map_err(Throwable::from_error)
}

/// Generates the code for schema texts that are already read, each with the name of its file.
///
/// This is what `cortenql::schema!` runs. The texts are parsed one by one, in order, so a problem is reported
/// with the name and the line of its file. The code refers to the `cortenql` crate.
pub fn generate_from_sources<N: AsRef<Path>>(sources: &[(N, &str)]) -> Result<String, Throwable> {
    generate_for_module(sources, |_| true)
}

/// Like [`generate_from_sources`], for one module of a service whose modules refer to each other's types.
///
/// `sources` are the files of all modules, and `is_own` tells which of them belong to this one. The code has all
/// types, except for the fields with backing data of the other modules: their Rust types are private to them.
pub fn generate_for_module<N: AsRef<Path>>(
    sources: &[(N, &str)],
    is_own: impl Fn(&Path) -> bool,
) -> Result<String, Throwable> {
    let mut registry = TypeDefinitionRegistry::new();
    for (name, sdl) in sources {
        registry.parse_more(sdl, name)?;
    }
    let foreign = registry.sources().iter().filter(|(_, file)| !is_own(file.path())).map(|(id, _)| *id).collect();
    generate_with(&with_defaults(registry)?, ApiPath::Facade, foreign)
}

/// The code for one schema text. It refers to `cortenql_tenant_api` directly, as the tests of the crates need it.
pub fn generate_from_sdl(sdl: &str) -> Result<String, Throwable> {
    generate(&with_defaults(TypeDefinitionRegistry::parse(sdl, "schema.graphqls")?)?)
}

fn with_defaults(mut registry: TypeDefinitionRegistry) -> Result<GraphQLSchema, Throwable> {
    add_defaults(&mut registry, AddDefaults::default())?;
    GraphQLSchema::make_unexecutable_schema(registry)
}

#[cfg(test)]
mod tests;
