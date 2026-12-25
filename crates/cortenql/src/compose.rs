//! Modules that bring their schema with their resolvers, and the service that is composed of them.
//!
//! Each module is normally a package in the folder `modules` of the app, with its schema in a folder `schema`, and
//! has [`module!`](crate::module!) in its `lib.rs`. The host calls [`compose`] with the modules it wants. Modules
//! can use the types of each other's schemas without depending on each other. Leaving one out removes its fields
//! and its resolvers together, and the service only starts if nothing else needs them.
use std::collections::HashSet;
use std::path::Path;
use std::sync::Arc;

use cortenql_errors::throwable::IllegalArgumentException;
use cortenql_graphql::schema_files::schema_files;
use cortenql_module::runtime::registration::{register, RustModule};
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
/// adds with [`Module::with_service`].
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
/// let modules = [posts::module().with_service(database), films::module()];
/// let service = compose(modules)?.build().await?;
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
                $crate::module::runtime::__cortenql_registration_path!(),
                schema::SDL,
                schema::SCHEMA_FILES,
            )
        }
    };
    ($($argument:tt)+) => {
        ::core::compile_error!(
            "module! takes no arguments: put #[provide] on what the module makes itself and #[fragment] on its \
             fragments, and let the app add the rest with module().with_service(...)"
        );
    };
}

/// A module that supplies its own schema and resolvers to the host.
///
/// Normally made by [`module!`](crate::module!). [`Module::new`] is for a module that is not a package of its own:
///
/// ```ignore
/// mod generated {
///     cortenql::schema!("schemas/characters.graphqls");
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
    services: Services,
}

/// The package that called [`module!`](crate::module!).
#[derive(Clone, Copy)]
struct Package {
    /// The folder of its `Cargo.toml` on the computer that built it.
    directory: &'static str,
    /// The Rust module that its resolvers are registered with.
    rust_module: RustModule,
    /// The schema files that were there when it was built, relative to `directory`.
    schema_files: &'static [&'static str],
}
impl Package {
    /// Fails if there is a schema file that the program was built without, because Cargo does not see new files in
    /// a folder. Says nothing where the sources are not there.
    fn check_schema_files(&self, name: &str) -> Result<()> {
        let files = schema_files(&Path::new(self.directory).join("schema")).unwrap_or_default();
        let files = files.into_iter().map(|file| format!("schema/{file}"));
        match files.into_iter().find(|file| !self.schema_files.contains(&&**file)) {
            Some(file) => Err(IllegalArgumentException(format!(
                "Module '{name}' was built without its schema file {file}, because Cargo does not notice new files. \
                 Save a source file of the module, such as src/lib.rs, and build again"
            ))
            .into()),
            None => Ok(()),
        }
    }
}

impl Module {
    /// Pairs the `SDL` of [`schema!`](crate::schema) with the [`Resolvers`] of [`resolvers!`](macro@crate::resolvers).
    ///
    /// The module has the name of its resolvers. [`compose`] refuses two modules with one name.
    pub fn new(sdl: &'static str, resolvers: Resolvers) -> Self {
        Self { sdl, resolvers, package: None, services: Services::default() }
    }

    /// Called by `module!`. The resolvers are made by [`compose`], so that services can still be added.
    #[doc(hidden)]
    pub fn __of_package(
        name: &str,
        directory: &'static str,
        rust_module: RustModule,
        sdl: &'static str,
        schema_files: &'static [&'static str],
    ) -> Self {
        let package = Package { directory, rust_module, schema_files };
        Self { package: Some(package), ..Self::new(sdl, Resolvers::new(name)) }
    }

    /// Adds a service that resolvers have as a parameter, such as a database. There is one of each type,
    /// see [`Services`]. Each module has its own. It is used in place of a service of the same type that the
    /// module makes with `#[provide]`.
    ///
    /// Only for what [`module!`](crate::module!) makes. [`compose`] refuses a module of [`Module::new`] with
    /// services, since its resolvers were made before.
    pub fn with_service<T: ?Sized + Send + Sync + 'static>(mut self, service: Arc<T>) -> Self {
        self.services = self.services.with(service);
        self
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

    /// Fails if the module has a mistake that shows without its resolvers.
    fn check(&self) -> Result<()> {
        match &self.package {
            Some(package) if cfg!(debug_assertions) => package.check_schema_files(self.name()),
            None if !self.services.is_empty() => {
                let message = format!(
                    "Module '{}' has its resolvers already: give its services to resolvers!, not to with_service",
                    self.name()
                );
                Err(IllegalArgumentException(message).into())
            }
            _ => Ok(()),
        }
    }

    /// The resolvers of the module, which are made now if they were not yet.
    fn into_resolvers(self) -> Result<Resolvers> {
        match self.package {
            Some(package) => register(self.resolvers, package.rust_module, &self.services),
            None => Ok(self.resolvers),
        }
    }
}

/// Starts a service of self-contained modules.
///
/// The schema is the SDL of the modules in the given order, and the resolvers are theirs, in
/// the same order. The result is the builder of [`CortenQL`], so settings such as
/// `with_scopes` or instrumentation can follow before `build()`. Calling `with_schema_configuration` on
/// it replaces the composed schema.
///
/// Fails if two modules have the same name, with that name in the message. Everything else is found by `build()`,
/// which makes the resolvers: a service that a resolver needs and that is not there, a definition that two modules both
/// have, a field that has two resolvers, and a field with `@resolver` that nobody resolves.
///
/// ```ignore
/// let service = compose([characters::module(), planets::module()])?.build().await?;
/// ```
pub fn compose(modules: impl IntoIterator<Item = Module>) -> Result<CortenQLBuilder> {
    let modules: Vec<_> = modules.into_iter().collect();
    let schema = combined_schema(&modules)?;
    Ok(CortenQL::builder().with_schema_configuration(SchemaConfiguration::from_sdl(schema)).with_module_source(
        move || {
            let resolvers = modules.iter().cloned().map(Module::into_resolvers);
            load_modules(resolvers.collect::<Result<Vec<_>>>()?)
        },
    ))
}

/// The schemas of the modules, in their order. Fails if two have one name.
fn combined_schema(modules: &[Module]) -> Result<String> {
    let mut schema = String::new();
    let mut names = HashSet::new();
    for module in modules {
        if !names.insert(module.name()) {
            let message = format!(
                "Module '{}' is composed more than once: each needs a name of its own, which is that of its package or in resolvers!",
                module.name()
            );
            return Err(IllegalArgumentException(message).into());
        }
        module.check()?;
        schema.push_str(module.sdl);
        schema.push('\n');
    }
    Ok(schema)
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
        assert_eq!("type B { b: Int }\n# b\ntype A { a: Int }\n", schema.unwrap());
    }

    #[test]
    fn a_module_cannot_be_there_twice() {
        let error = compose([module("films", ""), module("planets", ""), module("films", "")]).err().unwrap();
        assert!(error.to_string().contains("Module 'films' is composed more than once"), "{error}");
    }

    #[test]
    fn services_come_too_late_for_resolvers_that_are_made() {
        let error = compose([module("films", "").with_service(Arc::new(1))]).err().unwrap();
        assert!(error.to_string().contains("give its services to resolvers!"), "{error}");
    }

    #[test]
    fn a_schema_file_that_is_newer_than_the_program_is_noticed() {
        let directory = concat!(env!("CARGO_MANIFEST_DIR"), "/tests");
        let films = |directory, files| {
            let rust_module = cortenql_module::runtime::__cortenql_registration_path!();
            Module::__of_package("films", directory, rust_module, "", files)
        };
        let without = &["schema/books.graphqls", "schema/characters.graphqls", "schema/clash.graphqls"];
        let error = compose([films(directory, without)]).err().unwrap();
        assert!(error.to_string().contains("built without its schema file schema/functions.graphqls"), "{error}");
        let all = &[
            "schema/books.graphqls",
            "schema/characters.graphqls",
            "schema/clash.graphqls",
            "schema/functions.graphqls",
            "schema/names.graphqls",
            "schema/planets.graphqls",
            "schema/requirements.graphqls",
            "schema/types.graphqls",
        ];
        assert!(compose([films(directory, all)]).is_ok());
        // Where the program was not built, there are no sources.
        assert!(compose([films("/missing", &[])]).is_ok());
    }
}
