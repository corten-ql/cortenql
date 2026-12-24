//! Tenants that bring their schema with their resolvers, and the service that is composed of them.
//!
//! Each tenant is normally a package in the folder `modules` of the app, with its schema in a folder `schema`, and
//! has [`module!`](crate::module!) in its `lib.rs`. The host calls [`compose`] with the modules it wants. Modules
//! can use the types of each other's schemas without depending on each other. Leaving one out removes its fields
//! and its resolvers together, and the service only starts if nothing else needs them.
use std::collections::HashSet;
use std::path::Path;
use std::sync::Arc;

use cortenql_errors::throwable::IllegalArgumentException;
use cortenql_graphql::schema_files::schema_files;
use cortenql_module::runtime::registration::register;
use cortenql_service::builder::CortenQLBuilder;

use crate::{load_modules, CortenQL, Result, SchemaConfiguration, Services, TenantModule};

/// Makes this crate a module of a service: its schema is in the folder `schema` next to its `Cargo.toml`, and its
/// resolvers are those with `#[resolver]`, in any file. Constants with `#[fragment]` are its named fragments. Goes
/// into `lib.rs`, once.
///
/// It adds two items to the crate:
///
/// - `pub mod schema`, with the Rust types of the schema. It is what [`schema!`](crate::schema!) without arguments
///   generates, so it also has the types of the other modules of the app. They exist only in
///   the compiler. To have them in a file that you can open, call [`cortenql::build`](crate::build()) in a `build.rs`.
/// - `pub fn module() -> Tenant`, which the host gives to [`compose`]. The name of the tenant is that of the
///   package.
///
/// The macro takes no arguments. What the module has itself, it declares where it is defined: a service with
/// `#[provide]` and a fragment with `#[fragment]`. What resolvers need from the host, such as a database, the host
/// adds with [`Tenant::with_service`].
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
        #[allow(dead_code, missing_docs)]
        pub mod schema {
            $crate::__module_types!();
        }

        /// The schema and the resolvers of this crate, for `cortenql::compose`.
        pub fn module() -> $crate::Tenant {
            $crate::Tenant::__of_package(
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

/// A tenant that supplies its own schema and resolvers to the host.
///
/// Normally made by [`module!`](crate::module!). [`Tenant::new`] is for a tenant that is not a package of its own:
///
/// ```ignore
/// mod generated {
///     cortenql::schema!("schemas/characters.graphqls");
/// }
///
/// pub fn characters() -> cortenql::Result<cortenql::Tenant> {
///     Ok(cortenql::Tenant::new(generated::SDL, cortenql::tenant_module!("characters")?))
/// }
/// ```
pub struct Tenant {
    sdl: &'static str,
    module: TenantModule,
    /// Where to find the resolvers. `None` if `module` already has them.
    package: Option<Package>,
    services: Services,
}

/// The package that called [`module!`](crate::module!).
struct Package {
    /// The folder of its `Cargo.toml` on the computer that built it.
    directory: &'static str,
    /// The path that its resolvers are registered with.
    rust_module: &'static str,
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

impl Tenant {
    /// Pairs the `SDL` of [`schema!`](crate::schema) with the module of [`tenant_module!`](macro@crate::tenant_module).
    ///
    /// The name of the module is the identity of the tenant: [`compose`] refuses two tenants with one name.
    pub fn new(sdl: &'static str, module: TenantModule) -> Self {
        Self { sdl, module, package: None, services: Services::default() }
    }

    /// Called by `module!`. The resolvers are made by [`compose`], so that services can still be added.
    #[doc(hidden)]
    pub fn __of_package(
        name: &str,
        directory: &'static str,
        rust_module: &'static str,
        sdl: &'static str,
        schema_files: &'static [&'static str],
    ) -> Self {
        let package = Package { directory, rust_module, schema_files };
        Self { package: Some(package), ..Self::new(sdl, TenantModule::new(name)) }
    }

    /// Adds a service that resolvers have as a parameter, such as a database. There is one of each type,
    /// see [`Services`]. Each module has its own. It is used in place of a service of the same type that the
    /// module makes with `#[provide]`.
    ///
    /// For tenants of [`module!`](crate::module!). [`compose`] refuses a tenant of [`Tenant::new`] with services, since its resolvers were made before.
    pub fn with_service<T: ?Sized + Send + Sync + 'static>(mut self, service: Arc<T>) -> Self {
        self.services = self.services.with(service);
        self
    }

    /// Adds a document of fragments that all operations and required selections of the tenant can use by name.
    /// A module normally has them in constants with `#[fragment]` instead.
    pub fn with_named_fragments(mut self, document: impl Into<String>) -> Self {
        self.module = self.module.with_named_fragments(document);
        self
    }

    /// The name of the tenant, which is the name of its module.
    pub fn name(&self) -> &str {
        self.module.name()
    }

    /// The schema of the tenant, without CortenQL's own definitions.
    pub fn sdl(&self) -> &'static str {
        self.sdl
    }

    /// The module with its resolvers, which are made now if they were not yet.
    fn into_module(self) -> Result<TenantModule> {
        let Some(package) = &self.package else {
            if self.services.is_empty() {
                return Ok(self.module);
            }
            let message = format!(
                "Tenant '{}' has its resolvers already: give its services to tenant_module!, not to with_service",
                self.name()
            );
            return Err(IllegalArgumentException(message).into());
        };
        if cfg!(debug_assertions) {
            package.check_schema_files(self.name())?;
        }
        register(self.module, package.rust_module, &self.services)
    }
}

/// Starts a service of self-contained tenants.
///
/// The schema is the SDL of the tenants in the given order, and the resolvers are those of their modules, in
/// the same order. The result is the builder of [`CortenQL`], so settings such as
/// `with_scopes` or instrumentation can follow before `build()`. Calling `with_schema_configuration` on
/// it replaces the composed schema.
///
/// Fails if two tenants have the same name, with that name in the message, if a resolver needs a service that its
/// module does not have, and if a module has two resolvers for one field or node. What needs the whole schema is
/// found by `build()`: a definition that two tenants both have, a field that two tenants both resolve, and a
/// field with `@resolver` that nobody resolves.
///
/// ```ignore
/// let service = compose([characters::module(), planets::module()])?.build().await?;
/// ```
pub fn compose(tenants: impl IntoIterator<Item = Tenant>) -> Result<CortenQLBuilder> {
    let (schema, modules) = combine(tenants)?;
    Ok(CortenQL::builder()
        .with_schema_configuration(SchemaConfiguration::from_sdl(schema))
        .with_modules(load_modules(modules)?))
}

/// The schema and the modules of the tenants, in their order.
fn combine(tenants: impl IntoIterator<Item = Tenant>) -> Result<(String, Vec<TenantModule>)> {
    let mut schema = String::new();
    let mut modules = Vec::new();
    let mut names = HashSet::new();
    for tenant in tenants {
        if !names.insert(tenant.name().to_owned()) {
            let message = format!(
                "Tenant '{}' is composed more than once: each needs a name of its own, which is that of its package or in tenant_module!",
                tenant.name()
            );
            return Err(IllegalArgumentException(message).into());
        }
        schema.push_str(tenant.sdl);
        schema.push('\n');
        modules.push(tenant.into_module()?);
    }
    Ok((schema, modules))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tenant(name: &str, sdl: &'static str) -> Tenant {
        Tenant::new(sdl, TenantModule::new(name))
    }

    #[test]
    fn schemas_and_modules_keep_the_order_of_the_tenants() {
        // The first schema ends with a comment and no line break.
        let (schema, modules) =
            combine([tenant("b", "type B { b: Int }\n# b"), tenant("a", "type A { a: Int }")]).unwrap();
        assert_eq!("type B { b: Int }\n# b\ntype A { a: Int }\n", schema);
        assert_eq!(vec!["b", "a"], modules.iter().map(TenantModule::name).collect::<Vec<_>>());
    }

    #[test]
    fn a_tenant_cannot_be_there_twice() {
        let error = combine([tenant("films", ""), tenant("planets", ""), tenant("films", "")]).err().unwrap();
        assert!(error.to_string().contains("Tenant 'films' is composed more than once"), "{error}");
        assert!(compose([tenant("films", ""), tenant("films", "")]).is_err());
    }

    #[test]
    fn services_come_too_late_for_resolvers_that_are_made() {
        let error = combine([tenant("films", "").with_service(Arc::new(1))]).err().unwrap();
        assert!(error.to_string().contains("give its services to tenant_module!"), "{error}");
    }

    #[test]
    fn a_schema_file_that_is_newer_than_the_program_is_noticed() {
        let directory = concat!(env!("CARGO_MANIFEST_DIR"), "/tests");
        let films = |files| Tenant::__of_package("films", directory, "films", "", files);
        let without = &["schema/books.graphqls", "schema/characters.graphqls", "schema/clash.graphqls"];
        let error = combine([films(without)]).err().unwrap();
        assert!(error.to_string().contains("built without its schema file schema/functions.graphqls"), "{error}");
        let all = &[
            "schema/books.graphqls",
            "schema/characters.graphqls",
            "schema/clash.graphqls",
            "schema/functions.graphqls",
            "schema/planets.graphqls",
            "schema/requirements.graphqls",
            "schema/subscriptions.graphqls",
        ];
        assert!(combine([films(all)]).is_ok());
        // Where the program was not built, there are no sources.
        assert!(combine([Tenant::__of_package("films", "/missing", "films", "", &[])]).is_ok());
    }
}
