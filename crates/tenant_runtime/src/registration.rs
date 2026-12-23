//! Finds the resolvers that have `#[resolver]` and the fragments that have `#[fragment]`, and gives the resolvers
//! the services they need.
//!
//! `#[resolver]` adds a [`Registration`] to a list that the linker collects, `#[fragment]` adds a [`Fragments`]
//! to another and `#[provide]` a [`Provider`] to a third. [`tenant_module!`](crate::tenant_module!) takes the
//! entries of its Rust module. It makes each resolver with the [`Services`] that were given to the module, and
//! with what the module provides for the rest.
use std::any::{type_name, Any, TypeId};
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Arc;

use cortenql_errors::throwable::{IllegalArgumentException, Throwable};

use crate::tenant_module::TenantModule;

/// Used by the macros.
#[doc(hidden)]
pub use inventory;

/// Adds one resolver to a module, taking its fields from the injector.
type Register = fn(TenantModule, &Injector<'_>) -> Result<TenantModule, Throwable>;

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

/// A service as it is kept: an `Arc<T>`.
type Service = Box<dyn Any + Send + Sync>;

/// Made by `#[provide]`: how a module makes the service of one type.
#[doc(hidden)]
pub struct Provider {
    /// The path of the Rust module that has the struct or the function.
    rust_module: &'static str,
    /// The `T` of the `Arc<T>` that resolvers ask for.
    type_id: fn() -> TypeId,
    /// Makes the service. What it needs itself, it takes from the injector.
    provide: fn(&Injector<'_>) -> Result<Service, Throwable>,
}
impl Provider {
    /// Called by the code that `#[provide]` generates. `provide` must return an `Arc` of the type of `type_id`.
    pub const fn new(
        rust_module: &'static str,
        type_id: fn() -> TypeId,
        provide: fn(&Injector<'_>) -> Result<Service, Throwable>,
    ) -> Self {
        Self { rust_module, type_id, provide }
    }
}
inventory::collect!(Provider);

/// Where the resolvers of one module get their services while the module is put together: first from the
/// [`Services`] that were given to it, then from what the module provides with `#[provide]`.
///
/// A provided service is made when the first resolver or provider needs it, and once. One that nothing needs is
/// not made.
#[doc(hidden)]
pub struct Injector<'a> {
    rust_module: &'a str,
    given: &'a Services,
    made: RefCell<HashMap<TypeId, Service>>,
    /// The types that are being made, outermost first. Finds services that need each other in a circle.
    making: RefCell<Vec<&'static str>>,
}
impl Injector<'_> {
    /// The service of type `T` for a resolver. Used by `#[resolver]`.
    pub fn require<T: ?Sized + Send + Sync + 'static>(&self, resolver: &str) -> Result<Arc<T>, Throwable> {
        self.find(&format!("Resolver {resolver}"))
    }
    /// The service of type `T` for the function `provider`. Used by `#[provide]`.
    pub fn require_for<T: ?Sized + Send + Sync + 'static>(&self, provider: &str) -> Result<Arc<T>, Throwable> {
        self.find(&format!("The provider {provider}"))
    }

    fn find<T: ?Sized + Send + Sync + 'static>(&self, wanted_by: &str) -> Result<Arc<T>, Throwable> {
        if let Some(given) = self.given.get() {
            return Ok(given);
        }
        let (id, name) = (TypeId::of::<T>(), type_name::<T>());
        let made = |made: &HashMap<TypeId, Service>| made.get(&id)?.downcast_ref::<Arc<T>>().cloned();
        if let Some(made) = made(&self.made.borrow()) {
            return Ok(made);
        }
        let error = |message: String| Err(IllegalArgumentException(message).into());
        let is_for_type = |it: &&Provider| is_inside(self.rust_module, it.rust_module) && (it.type_id)() == id;
        let mut providers = inventory::iter::<Provider>().filter(is_for_type);
        let Some(provider) = providers.next() else {
            return error(format!(
                "{wanted_by} needs a {name}, which is not in the services and which the module does not provide"
            ));
        };
        if providers.next().is_some() {
            return error(format!("{wanted_by} needs a {name}, which the module provides more than once"));
        }
        if self.making.borrow().contains(&name) {
            let circle = self.making.borrow().join(" needs ");
            return error(format!("Provided services need each other in a circle: {circle} needs {name}"));
        }
        self.making.borrow_mut().push(name);
        let service = (provider.provide)(self);
        self.making.borrow_mut().pop();
        let service = service?;
        let Some(made) = service.downcast_ref::<Arc<T>>().cloned() else {
            return error(format!("The provider of {name} made a value of another type"));
        };
        self.made.borrow_mut().insert(id, service);
        Ok(made)
    }
}

/// What is given to the resolvers of a module from outside, such as a database or a client. There is one service
/// of each type.
///
/// A service is an `Arc<T>`, and `T` is its key. `#[inject(name)]` fills the field `name` of a resolver
/// with the service that has the type of the field, so a field `database: Arc<Database>` gets the service that
/// was added as an `Arc<Database>`. `T` can be a trait object: add an `Arc<dyn Trait>` and declare the field
/// with the same type.
///
/// What a module can make itself needs no entry here: put `#[provide]` on the struct or on the function that
/// makes it. A service that is given here is used in place of a provided one of the same type.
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
    let injector = Injector { rust_module, given: services, made: RefCell::default(), making: RefCell::default() };
    let registrations = inventory::iter::<Registration>().filter(|it| is_inside(rust_module, it.rust_module));
    registrations.into_iter().try_fold(module, |module, it| (it.register)(module, &injector))
}
