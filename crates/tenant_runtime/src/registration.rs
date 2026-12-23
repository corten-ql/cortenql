//! Finds the resolvers that have `#[resolver]` and the fragments that have `#[fragment]`, and gives the resolvers
//! the services they need.
//!
//! `#[resolver]` adds a [`Registration`] to a list that the linker collects, and `#[fragment]` adds a [`Fragments`]
//! to another. [`tenant_module!`](crate::tenant_module!) takes the entries of its Rust module, and makes each
//! resolver with the [`Services`] of the module.
use std::any::{type_name, Any, TypeId};
use std::collections::HashMap;
use std::sync::Arc;

use cortenql_errors::throwable::{IllegalArgumentException, Throwable};

use crate::tenant_module::TenantModule;

/// Used by the macros.
#[doc(hidden)]
pub use inventory;

/// Adds one resolver to a module, taking its fields from the services.
type Register = fn(TenantModule, &Services) -> Result<TenantModule, Throwable>;

/// Made by `#[resolver]`.
#[doc(hidden)]
pub struct Registration {
    /// The path of the Rust module that has the `impl`.
    rust_module: &'static str,
    /// Makes the resolver and adds it to a module.
    register: Register,
}
impl Registration {
    /// Called by the code that `#[resolver]` generates.
    pub const fn new(rust_module: &'static str, register: Register) -> Self {
        Self { rust_module, register }
    }
}
inventory::collect!(Registration);

/// Made by `#[fragment]`: a document of named fragments.
#[doc(hidden)]
pub struct Fragments {
    /// The path of the Rust module that has the constant.
    rust_module: &'static str,
    /// The value of the constant.
    document: &'static str,
}
impl Fragments {
    /// Called by the code that `#[fragment]` generates.
    pub const fn new(rust_module: &'static str, document: &'static str) -> Self {
        Self { rust_module, document }
    }
}
inventory::collect!(Fragments);

/// What the resolvers of a module share, such as a database or a client. There is one service of each type.
///
/// A service is an `Arc<T>`, and `T` is its key. `#[inject(name)]` fills the field `name` of a resolver
/// with the service that has the type of the field, so a field `database: Arc<Database>` gets the service that
/// was added as an `Arc<Database>`. `T` can be a trait object: add an `Arc<dyn Trait>` and declare the field
/// with the same type.
///
/// ```ignore
/// pub fn module() -> Result<TenantModule> {
///     let client: Arc<dyn ExternalDataClient> = Arc::new(FilmArchive);
///     let services = Services::default()
///         .with(client)
///         .with(Arc::new(Characters::default()))
///         .with(Arc::new(Cast::default()))
///         .with(Arc::new(data::films()));
///     Ok(tenant_module!("filmography", services)?.with_named_fragments(FRAGMENTS))
/// }
///
/// struct AllCharacters {
///     characters: Arc<Characters>,
/// }
/// #[resolver]
/// #[inject(characters)]
/// impl FieldResolver<query::AllCharacters> for AllCharacters { ... }
/// ```
#[derive(Default)]
pub struct Services(HashMap<TypeId, Box<dyn Any + Send + Sync>>);
impl Services {
    /// Adds a service. Replaces an earlier service of the same type.
    pub fn with<T: ?Sized + Send + Sync + 'static>(mut self, service: Arc<T>) -> Self {
        self.0.insert(TypeId::of::<T>(), Box::new(service));
        self
    }
    /// Whether nothing was added.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    /// The service of type `T`, or `None` if none was added.
    pub fn get<T: ?Sized + Send + Sync + 'static>(&self) -> Option<Arc<T>> {
        self.0.get(&TypeId::of::<T>())?.downcast_ref::<Arc<T>>().cloned()
    }
    /// The service of type `T`. Fails with an `IllegalArgumentException` that names the resolver if none was
    /// added. Used by `#[resolver]`.
    #[doc(hidden)]
    pub fn require<T: ?Sized + Send + Sync + 'static>(&self, resolver: &str) -> Result<Arc<T>, Throwable> {
        self.get().ok_or_else(|| {
            let message = format!("Resolver {resolver} needs a {}, which is not in the services", type_name::<T>());
            IllegalArgumentException(message).into()
        })
    }
}

/// Makes a [`TenantModule`] of all resolvers with `#[resolver]` and all fragments with `#[fragment]` in the
/// Rust module it is called in and in the modules below it.
///
/// The first argument is the name of the tenant module, which appears in logs and in the attribution of
/// errors. The optional second argument has the [`Services`] that the resolvers
/// take their fields from.
///
/// Gives a `Result`, which is an error if a resolver needs a service that is not there. Resolvers in other
/// Rust modules are not part of the module, so one crate can have several tenant modules. That every field
/// with `@resolver` has a resolver is checked later, when the service is built.
///
/// Registration is scoped to the calling Cargo package, version and Rust module. For example,
/// `app::films_extra` is outside `app::films`, and linking two versions of a tenant keeps their
/// resolvers separate.
///
/// ```ignore
/// // Without services:
/// pub fn module() -> Result<TenantModule> {
///     tenant_module!("hello")
/// }
///
/// // With services:
/// pub fn module(database: Arc<Database>) -> Result<TenantModule> {
///     tenant_module!("users", Services::default().with(database))
/// }
/// ```
#[macro_export]
macro_rules! tenant_module {
    ($name:expr $(,)?) => {
        $crate::tenant_module!($name, $crate::registration::Services::default())
    };
    ($name:expr, $services:expr $(,)?) => {
        $crate::registration::register(
            $crate::tenant_module::TenantModule::new($name),
            $crate::__cortenql_registration_path!(),
            &$services,
        )
    };
}

/// Shared by the resolver attribute and tenant_module! so both use the caller's package identity.
#[doc(hidden)]
#[macro_export]
macro_rules! __cortenql_registration_path {
    () => {
        ::core::concat!(
            ::core::env!("CARGO_PKG_NAME"),
            "@",
            ::core::env!("CARGO_PKG_VERSION"),
            "::",
            ::core::module_path!()
        )
    };
}

/// Whether the Rust module `path` is `rust_module` or below it. `app::films_extra` is not inside `app::films`.
pub(crate) fn is_inside(rust_module: &str, path: &str) -> bool {
    path.strip_prefix(rust_module).is_some_and(|rest| rest.is_empty() || rest.starts_with("::"))
}

/// Adds the fragments and the registrations whose Rust module is `rust_module` or inside it to `module`. Used by
/// [`tenant_module!`] and `cortenql::module!`.
#[doc(hidden)]
pub fn register(module: TenantModule, rust_module: &str, services: &Services) -> Result<TenantModule, Throwable> {
    let fragments = inventory::iter::<Fragments>().filter(|it| is_inside(rust_module, it.rust_module));
    let module = fragments.fold(module, |module, it| module.with_named_fragments(it.document));
    let registrations = inventory::iter::<Registration>().filter(|it| is_inside(rust_module, it.rust_module));
    registrations.into_iter().try_fold(module, |module, it| (it.register)(module, services))
}
