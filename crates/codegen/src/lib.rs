//! Generates the Rust types of a schema, for use in a build script:
//!
//! ```ignore
//! // build.rs
//! let out = std::path::Path::new(&std::env::var("OUT_DIR")?).join("schema.rs");
//! cortenql_codegen::generate_from_files(&["src/schema.graphqls"], &out)?;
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
mod build_script;
mod generator;
mod names;
mod schema_rules;
mod sources;

use std::collections::HashSet;
use std::path::Path;

use cortenql_errors::error::Error;
use cortenql_graphql::default_schema_factory::{add_defaults, AddDefaults};
use cortenql_graphql::graphql_schema::GraphQLSchema;
use cortenql_graphql::schema::validation::default_schema_validator::check_schema;
use cortenql_graphql::type_definition_registry::TypeDefinitionRegistry;

pub use build_script::build;
pub use cortenql_graphql::schema_files::schema_files;
use generator::{generate_with, ApiPath};
pub use sources::{find_sources, source_fingerprint, Source};

/// Reads a schema that does not contain CortenQL's own definitions, and writes the code to `output`.
///
/// For build scripts. The code refers to the `cortenql` crate, like the code of `cortenql::schema!`.
pub fn generate_from_files<P: AsRef<Path>>(schema_files: &[P], output: &Path) -> Result<(), Error> {
    let schema = checked(TypeDefinitionRegistry::parse_files(schema_files)?)?;
    let code = generate_with(&schema, ApiPath::Facade, HashSet::new());
    Ok(std::fs::write(output, code)?)
}

/// Generates the code for schema texts that are already read, each with the name of its file.
///
/// This is what `cortenql::schema!` runs. The texts are parsed one by one, in order, so a problem is reported
/// with the name and the line of its file. The code refers to the `cortenql` crate.
pub fn generate_from_sources<N: AsRef<Path>>(sources: &[(N, &str)]) -> Result<String, Error> {
    generate_for_module(sources, |_| true)
}

/// Like [`generate_from_sources`], for one module of a service whose modules refer to each other's types.
///
/// `sources` are the files of all modules, and `is_own` tells which of them belong to this one. The code has all
/// types, except for the fields with backing data of the other modules: their Rust types are private to them.
pub fn generate_for_module<N: AsRef<Path>>(
    sources: &[(N, &str)],
    is_own: impl Fn(&Path) -> bool,
) -> Result<String, Error> {
    let mut registry = TypeDefinitionRegistry::new();
    for (name, sdl) in sources {
        registry.parse_more(sdl, name)?;
    }
    let schema_sources = registry.sources();
    let mut foreign = HashSet::new();
    for (id, file) in schema_sources.iter() {
        if !is_own(file.path()) {
            foreign.insert(*id);
        }
    }
    let schema = checked(registry)?;
    Ok(generate_with(&schema, ApiPath::Facade, foreign))
}

/// The code for a package with its schema in the folder `schema`: what `cortenql::schema!()` generates without files.
///
/// It is that of [`generate_with_sdl`] for the files that [`find_sources`] finds, and `SCHEMA_FILES` with the paths of
/// the package's own. Fails if it has none.
pub fn generate_package(manifest_dir: &Path) -> Result<String, String> {
    let sources = find_sources(manifest_dir)?;
    let own: Vec<_> = sources.iter().filter(|source| source.is_own).map(|source| &source.path).collect();
    if own.is_empty() {
        return Err(format!(
            "there are no schema files: put them into the folder `schema` next to the Cargo.toml of this package \
             ({}), with names that end with .graphqls",
            manifest_dir.display()
        ));
    }
    let code = generate_with_sdl(&sources)?;
    Ok(format!(
        "{code}\n\
         /// The files that `SDL` is made of. The start of the service compares them with the folder.\n\
         #[doc(hidden)]\n\
         pub const SCHEMA_FILES: &[&str] = &{own:?};\n"
    ))
}

/// The types of all sources, and the text of the package's own as the constant `SDL`.
///
/// The types come from the texts as they were read. Every file is also in an `include_str!`, because that is how
/// stable Rust learns that a crate depends on it: the compiler cannot see what a macro reads.
pub fn generate_with_sdl(sources: &[Source]) -> Result<String, String> {
    let mut texts = vec![];
    let mut own_paths = HashSet::new();
    for source in sources {
        let path = Path::new(&source.path);
        texts.push((path, source.text.as_str()));
        if source.is_own {
            own_paths.insert(path);
        }
    }
    let generated_code = generate_for_module(&texts, |path| own_paths.contains(path))
        .map_err(|error| format!("the schema is not valid: {error}"))?;

    let mut own_schema_files = String::new();
    // Unused constants. Without them, a change of these files would not build this module again.
    let mut watched_files_of_other_modules = String::new();
    for source in sources {
        let path = &source.path;
        let include =
            format!("::core::include_str!(::core::concat!(::core::env!(\"CARGO_MANIFEST_DIR\"), \"/\", {path:?}))");
        if source.is_own {
            own_schema_files += &format!("    {include},\n    \"\\n\",\n");
        } else {
            watched_files_of_other_modules += &format!("const _: &str = {include};\n");
        }
    }
    Ok(format!(
        "{generated_code}\n\
         /// The text of the schema files of this module in their order, each followed by a newline.\n\
         pub const SDL: &str = ::core::concat!(\n{own_schema_files});\n\
         {watched_files_of_other_modules}"
    ))
}

/// Generates the code for all types of a schema, as one string that refers to `cortenql_module` directly.
///
/// The schema must already include CortenQL's defaults. Fails if it breaks one of the rules of [`check_schema`]. For
/// application code, use [`generate_from_sources`] or [`generate_from_files`].
pub fn generate(schema: &GraphQLSchema) -> Result<String, Error> {
    check_schema(schema)?;
    Ok(generate_with(schema, ApiPath::Internal, HashSet::new()))
}

/// The code for one schema text. It refers to `cortenql_module` directly, as the tests of the crates need it.
pub fn generate_from_sdl(sdl: &str) -> Result<String, Error> {
    let mut registry = TypeDefinitionRegistry::parse(sdl, "schema.graphqls")?;
    add_defaults(&mut registry, AddDefaults::default())?;
    generate(&GraphQLSchema::make_unexecutable_schema(registry)?)
}

/// Adds CortenQL's own definitions, builds the schema, and checks the rules that schemas have to follow beyond those of
/// GraphQL, such as that the arguments of a connection can be left out.
fn checked(mut registry: TypeDefinitionRegistry) -> Result<GraphQLSchema, Error> {
    add_defaults(&mut registry, AddDefaults::default())?;
    let schema = GraphQLSchema::make_unexecutable_schema(registry)?;
    check_schema(&schema)?;
    Ok(schema)
}

#[cfg(test)]
mod tests;
