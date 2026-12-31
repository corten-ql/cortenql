//! Modules that bring their schema with their resolvers, and the service that is composed of them.
//!
//! Each module is normally a package in the folder `modules` of the app, with its schema in a folder `schema`, and
//! has [`module!`](crate::module!) in its `lib.rs`. The host calls [`compose`] with the modules it wants. Modules
//! can use the types of each other's schemas without depending on each other. Leaving one out removes its fields
//! and its resolvers together, and the service only starts if nothing else needs them.
use std::collections::HashSet;
use std::path::Path;

use cortenql_errors::error::InvalidArgumentError;
use cortenql_graphql::schema_files::schema_files;
use cortenql_module::runtime::registration::{check_given, register_in, CodeLocation, RequestedServices};
use cortenql_service::builder::CortenQLBuilder;

use crate::{load_modules, CortenQL, Resolvers, Result, SchemaConfiguration, Services};

/// Makes this crate a module of a service: its schema is in the folder `schema` next to its `Cargo.toml`, and its
/// resolvers are those with `#[resolver]`, in any file. Constants with `#[fragment]` are its named fragments. Goes
/// into `lib.rs`, once.
///
/// It adds two items to the crate:
///
/// - `pub mod schema`, with the Rust types of the schema. It is what [`schema!`](crate::schema!) without arguments
///   generates, so it also has the types of the other modules of the app. They exist only in
///   the compiler. To have them in a file that you can open, call [`cortenql::build`](crate::build()) in a `build.rs`.
/// - `pub fn module() -> Module`, which the host gives to [`compose`]. The name of the module is that of the
///   package.
///
/// The macro takes no arguments. What the module has itself, it declares where it is defined: a service with
/// `#[provide]` and a fragment with `#[fragment]`. What resolvers need from the host, such as a database, the host
/// gives to all modules with [`provide`](CortenQLBuilder::provide).
///
/// ```ignore
/// // modules/posts/src/lib.rs, with the schema in modules/posts/schema/
/// cortenql::module!();
///
/// // modules/films/src/lib.rs, a module with data of its own
/// cortenql::module!();
///
/// #[provide]
/// #[derive(Default)]
/// struct Films(Vec<Film>);
///
/// // src/main.rs
/// let service = compose([posts::module(), films::module()])?.provide(database).build().await?;
/// ```
#[macro_export]
macro_rules! module {
    () => {
        /// The Rust types of the schema. The compiler makes them, so there is no file to open. For one, call
        /// `cortenql::build` in a `build.rs`.
        #[allow(dead_code, missing_docs, nonstandard_style, unreachable_code, clippy::all)]
        pub mod schema {
            $crate::__module_types!();
        }

        /// The schema and the resolvers of this crate, for `cortenql::compose`.
        pub fn module() -> $crate::Module {
            $crate::Module::__of_package(
                ::core::env!("CARGO_PKG_NAME"),
                ::core::env!("CARGO_MANIFEST_DIR"),
                $crate::module::runtime::__cortenql_collected_place!(),
                schema::SDL,
                schema::SCHEMA_FILES,
            )
        }
    };
    ($($argument:tt)+) => {
        ::core::compile_error!(
            "module! takes no arguments: put #[provide] on what the module makes itself and #[fragment] on its \
             fragments, and let the app give the rest with compose(...)?.provide(...)"
        );
    };
}

/// A module that supplies its own schema and resolvers to the host.
///
/// Normally made by [`module!`](crate::module!). [`Module::new`] is for a module that is not a package of its own:
///
/// ```no_run
/// mod generated {
///     cortenql::schema!("tests/schema/characters.graphqls");
/// }
///
/// pub fn characters() -> cortenql::Result<cortenql::Module> {
///     Ok(cortenql::Module::new(generated::SDL, cortenql::resolvers!("characters")?))
/// }
/// ```
#[derive(Clone)]
pub struct Module {
    sdl: &'static str,
    resolvers: Resolvers,
    /// Where to find the resolvers. `None` if `resolvers` already has them.
    package: Option<Package>,
}

/// The package that called [`module!`](crate::module!).
#[derive(Clone, Copy)]
struct Package {
    /// The folder of its `Cargo.toml` on the computer that built it.
    directory: &'static str,
    /// Where `module!` was called. Its resolvers are there or inside it.
    location: CodeLocation,
    /// The schema files that were there when it was built, relative to `directory`.
    schema_files: &'static [&'static str],
}
impl Package {
    /// Fails if there is a schema file that the program was built without, because Cargo does not see new files in
    /// a folder. Says nothing where the sources are not there.
    fn check_schema_files(&self, name: &str) -> Result<()> {
        let folder = Path::new(self.directory).join("schema");
        for file in schema_files(&folder).unwrap_or_default() {
            let file = format!("schema/{file}");
            if !self.schema_files.contains(&file.as_str()) {
                return Err(InvalidArgumentError(format!(
                    "Module '{name}' was built without its schema file {file}, because Cargo does not notice new files. \
                     Save a source file of the module, such as src/lib.rs, and build again"
                ))
                .into());
            }
        }
        Ok(())
    }
}

impl Module {
    /// Pairs the `SDL` of [`schema!`](crate::schema) with the [`Resolvers`] of [`resolvers!`](macro@crate::resolvers).
    ///
    /// The module has the name of its resolvers. [`compose`] refuses two modules with one name.
    pub fn new(sdl: &'static str, resolvers: Resolvers) -> Self {
        Self { sdl, resolvers, package: None }
    }

    /// Called by `module!`. The resolvers are made when the service is built, with what the app gives.
    #[doc(hidden)]
    pub fn __of_package(
        name: &str,
        directory: &'static str,
        location: CodeLocation,
        sdl: &'static str,
        schema_files: &'static [&'static str],
    ) -> Self {
        let package = Package { directory, location, schema_files };
        Self { package: Some(package), ..Self::new(sdl, Resolvers::new(name)) }
    }

    /// Adds a document of fragments that all operations and required selections of the module can use by name.
    /// A module normally has them in constants with `#[fragment]` instead.
    pub fn with_named_fragments(mut self, document: impl Into<String>) -> Self {
        self.resolvers = self.resolvers.with_named_fragments(document);
        self
    }

    /// The name of the module: that of its package, or the one given to [`resolvers!`](macro@crate::resolvers).
    pub fn name(&self) -> &str {
        self.resolvers.name()
    }

    /// The schema of the module, without CortenQL's own definitions.
    pub fn sdl(&self) -> &'static str {
        self.sdl
    }

    /// The resolvers of the module, which are made now if they were not yet.
    fn into_resolvers(self, services: &Services, requested_services: &RequestedServices) -> Result<Resolvers> {
        match self.package {
            Some(package) => register_in(self.resolvers, package.location, services, requested_services),
            None => Ok(self.resolvers),
        }
    }
}

/// Starts a service of self-contained modules.
///
/// The schema is the SDL of the modules in the given order, and the resolvers are theirs, in
/// the same order. The result is the builder of [`CortenQL`]. Before `build()`, it can still get what the app gives to
/// all modules, with [`provide`](CortenQLBuilder::provide), and settings such as `with_scopes`. Calling
/// `with_schema_configuration` on it replaces the composed schema.
///
/// Fails if two modules have the same name, with that name in the message. Everything else is found by `build()`,
/// which makes the resolvers: a service that a resolver needs and that is not there, a definition that two modules both
/// have, a field that has two resolvers, and a field with `@resolver` that nobody resolves.
///
/// ```no_run
/// # use cortenql::prelude::*;
/// # async fn example(characters: Module, planets: Module) -> Result<()> {
/// let service = compose([characters, planets])?.build().await?;
/// # Ok(())
/// # }
/// ```
pub fn compose(modules: impl IntoIterator<Item = Module>) -> Result<CortenQLBuilder> {
    let modules: Vec<_> = modules.into_iter().collect();
    check_modules(&modules)?;
    let schema = SchemaConfiguration::from_sdl(combined_schema(&modules));
    let create_modules = move |services: &Services| load_modules(create_resolvers(&modules, services)?);
    Ok(CortenQL::builder().with_schema_configuration(schema).with_module_source(create_modules))
}

/// The resolvers of the modules, with what the app gives them. Fails if it gives something that no module needs.
fn create_resolvers(modules: &[Module], services: &Services) -> Result<Vec<Resolvers>> {
    let requested_services = RequestedServices::default();
    let mut resolvers = Vec::with_capacity(modules.len());
    for module in modules {
        resolvers.push(module.clone().into_resolvers(services, &requested_services)?);
    }
    check_given("The service", services, &requested_services)?;
    Ok(resolvers)
}

/// The schemas of the modules, in their order.
fn combined_schema(modules: &[Module]) -> String {
    let mut schema = String::new();
    for module in modules {
        schema.push_str(module.sdl);
        schema.push('\n');
    }
    schema
}

/// Fails if two modules have one name, or if the program was built without a schema file of a module.
fn check_modules(modules: &[Module]) -> Result<()> {
    let mut names = HashSet::new();
    for module in modules {
        let is_new = names.insert(module.name());
        if !is_new {
            let message = format!(
                "Module '{}' is composed more than once: each needs a name of its own, which is that of its package or in resolvers!",
                module.name()
            );
            return Err(InvalidArgumentError(message).into());
        }
        if let Some(package) = module.package.filter(|_| cfg!(debug_assertions)) {
            package.check_schema_files(module.name())?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn module(name: &str, sdl: &'static str) -> Module {
        Module::new(sdl, Resolvers::new(name))
    }

    #[test]
    fn schemas_keep_the_order_of_the_modules() {
        // The first schema ends with a comment and no line break.
        let schema = combined_schema(&[module("b", "type B { b: Int }\n# b"), module("a", "type A { a: Int }")]);
        assert_eq!("type B { b: Int }\n# b\ntype A { a: Int }\n", schema);
    }

    #[test]
    fn a_module_cannot_be_there_twice() {
        let error = compose([module("films", ""), module("planets", ""), module("films", "")]).err().unwrap();
        assert!(error.to_string().contains("Module 'films' is composed more than once"), "{error}");
    }

    #[test]
    fn a_schema_file_that_is_newer_than_the_program_is_noticed() {
        let directory = concat!(env!("CARGO_MANIFEST_DIR"), "/tests");
        let films = |directory, files| {
            let location = cortenql_module::runtime::__cortenql_code_location!();
            Module::__of_package("films", directory, location, "", files)
        };
        let without = &[
            "schema/access.graphqls",
            "schema/access_of_objects.graphqls",
            "schema/books.graphqls",
            "schema/characters.graphqls",
            "schema/clash.graphqls",
        ];
        let error = compose([films(directory, without)]).err().unwrap();
        assert!(error.to_string().contains("built without its schema file schema/functions.graphqls"), "{error}");
        let all = &[
            "schema/access.graphqls",
            "schema/access_of_objects.graphqls",
            "schema/books.graphqls",
            "schema/characters.graphqls",
            "schema/clash.graphqls",
            "schema/functions.graphqls",
            "schema/names.graphqls",
            "schema/planets.graphqls",
            "schema/prices.graphqls",
            "schema/queries.graphqls",
            "schema/requirements.graphqls",
            "schema/types.graphqls",
        ];
        assert!(compose([films(directory, all)]).is_ok());
        // Where the program was not built, there are no sources.
        assert!(compose([films("/missing", &[])]).is_ok());
    }
}
