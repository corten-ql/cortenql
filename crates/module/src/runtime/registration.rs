//! Finds the resolvers that have `#[resolver]` and the fragments that have `#[fragment]`, and gives the resolvers
//! the services they need.
//!
//! `#[resolver]` adds a [`Registration`] to a list that the linker collects, `#[fragment]` adds a [`Fragments`]
//! to another and `#[provide]` a [`Provider`] to a third. [`resolvers!`](crate::resolvers!) takes the
//! entries of its Rust module. It makes each resolver with the [`Services`] that were given to the module, and
//! with what the module provides for the rest.
use std::any::{type_name, Any, TypeId};
use std::cell::RefCell;
use std::collections::HashMap;
use std::fmt;
use std::sync::Arc;

use cortenql_errors::throwable::{CortenQLException, IllegalArgumentException, Throwable};

use crate::runtime::resolvers::Resolvers;

/// Used by the macros.
#[doc(hidden)]
pub use inventory;

/// Where the code of a registration is, made by `__cortenql_registration_path!`.
///
/// Two crates of one program can have the same `path`: `src/main.rs` and `src/lib.rs` of one package, a test file with
/// the name of its package, or a library and the build of it that has its unit tests. The other fields keep them apart.
#[doc(hidden)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RustModule {
    /// The package with its version, and the path of the Rust module, such as `films@0.1.0::films::nodes`.
    pub path: &'static str,
    /// The name of the binary that the code is compiled into directly. `None` in a library.
    pub binary: Option<&'static str>,
    /// Whether the crate is compiled as a test.
    pub is_test: bool,
}
impl RustModule {
    /// Whether this is `parent` or below it, in the same crate. `app::films_extra` is not inside `app::films`.
    pub(crate) fn is_inside(&self, parent: &Self) -> bool {
        let below = self.path.strip_prefix(parent.path);
        below.is_some_and(|rest| rest.is_empty() || rest.starts_with("::"))
            && (self.binary, self.is_test) == (parent.binary, parent.is_test)
    }
}

/// Adds one resolver to a module, taking its fields from the injector.
type Register = fn(Resolvers, &Injector<'_>) -> Result<Resolvers, Throwable>;

/// Made by `#[resolver]`.
#[doc(hidden)]
pub struct Registration {
    /// The Rust module that has the function.
    rust_module: RustModule,
    /// Makes the resolver and adds it to a module.
    register: Register,
}
impl Registration {
    /// Called by the code that `#[resolver]` generates.
    pub const fn new(rust_module: RustModule, register: Register) -> Self {
        Self { rust_module, register }
    }
}
inventory::collect!(Registration);

/// Made by `#[fragment]`: a document of named fragments.
#[doc(hidden)]
pub struct Fragments {
    /// The Rust module that has the constant.
    rust_module: RustModule,
    /// The value of the constant.
    document: &'static str,
}
impl Fragments {
    /// Called by the code that `#[fragment]` generates.
    pub const fn new(rust_module: RustModule, document: &'static str) -> Self {
        Self { rust_module, document }
    }
}
inventory::collect!(Fragments);

/// A service as it is kept: an `Arc<T>`.
type Service = Box<dyn Any + Send + Sync>;

/// Made by `#[provide]`: how a module makes the service of one type.
#[doc(hidden)]
pub struct Provider {
    /// The Rust module that has the struct or the function.
    rust_module: RustModule,
    /// The `T` of the `Arc<T>` that resolvers ask for.
    type_id: fn() -> TypeId,
    /// The name of that type, for messages.
    type_name: fn() -> &'static str,
    /// Makes the service. What it needs itself, it takes from the injector.
    provide: fn(&Injector<'_>) -> Result<Service, Throwable>,
}
impl Provider {
    /// Called by the code that `#[provide]` generates. `provide` must return an `Arc` of the type of `type_id`, and
    /// `type_name` is the name of the same type.
    pub const fn new(
        rust_module: RustModule,
        type_id: fn() -> TypeId,
        type_name: fn() -> &'static str,
        provide: fn(&Injector<'_>) -> Result<Service, Throwable>,
    ) -> Self {
        Self { rust_module, type_id, type_name, provide }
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
    rust_module: RustModule,
    given: &'a Services,
    /// The types that were asked for, with their names.
    needed: RefCell<HashMap<TypeId, &'static str>>,
    made: RefCell<HashMap<TypeId, Service>>,
    /// The types that are being made, outermost first. Finds services that need each other in a circle.
    making: RefCell<Vec<(TypeId, &'static str)>>,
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

    /// The error for a function with `#[provide]` that returned `cause`. Used by `#[provide]`.
    pub fn failed(&self, provider: &'static str, cause: Throwable) -> Throwable {
        ProviderFailed { provider, cause }.into()
    }

    fn find<T: ?Sized + Send + Sync + 'static>(&self, wanted_by: &str) -> Result<Arc<T>, Throwable> {
        let (id, name) = (TypeId::of::<T>(), type_name::<T>());
        self.needed.borrow_mut().insert(id, name);
        if let Some(given) = self.given.get() {
            return Ok(given);
        }
        let made = |made: &HashMap<TypeId, Service>| made.get(&id)?.downcast_ref::<Arc<T>>().cloned();
        if let Some(made) = made(&self.made.borrow()) {
            return Ok(made);
        }
        let error = |message: String| Err(IllegalArgumentException(message).into());
        let provided = || inventory::iter::<Provider>().filter(|it| it.rust_module.is_inside(&self.rust_module));
        let mut providers = provided().filter(|it| (it.type_id)() == id);
        let Some(provider) = providers.next() else {
            // Shows a service that is there as another type, such as an `Arc` of the one that is needed, or a
            // `dyn Trait` where a `dyn Trait + Send + Sync` is needed.
            let list = |what: &str, mut names: Vec<&str>| {
                names.sort_unstable();
                if names.is_empty() {
                    String::new()
                } else {
                    format!(". {what}: {}", names.join(", "))
                }
            };
            let given = list("The services are", self.given.0.values().map(|it| it.type_name).collect());
            let provided = list("It provides", provided().map(|it| (it.type_name)()).collect());
            return error(format!(
                "{wanted_by} needs a {name}, which is not in the services and which the module does not provide\
                 {provided}{given}"
            ));
        };
        if providers.next().is_some() {
            return error(format!("{wanted_by} needs a {name}, which the module provides more than once"));
        }
        // Two types can have the same name, for example in two blocks of code.
        if self.making.borrow().iter().any(|(making, _)| *making == id) {
            let circle = self.making.borrow().iter().map(|(_, name)| *name).collect::<Vec<_>>().join(" needs ");
            return error(format!("Provided services need each other in a circle: {circle} needs {name}"));
        }
        self.making.borrow_mut().push((id, name));
        let service = (provider.provide)(self);
        self.making.borrow_mut().pop();
        let service = service?;
        let Some(made) = service.downcast_ref::<Arc<T>>().cloned() else {
            return error(format!("The provider of {name} made a value of another type"));
        };
        self.made.borrow_mut().insert(id, service);
        Ok(made)
    }

    /// Fails if a service was given that nothing asked for. It is most likely there as the wrong type, and the module
    /// uses its own in its place, such as the real one in a test that gives a fake.
    fn check_given(&self, module: &str) -> Result<(), Throwable> {
        let needed = self.needed.borrow();
        let unused = self.given.0.iter().filter(|(id, _)| !needed.contains_key(id)).map(|(_, it)| it.type_name);
        let Some(name) = unused.min() else { return Ok(()) };
        let mut names: Vec<_> = needed.values().copied().collect();
        names.sort_unstable();
        let needs = if names.is_empty() { "no services".to_owned() } else { names.join(", ") };
        Err(IllegalArgumentException(format!(
            "Module '{module}' was given a {name}, which nothing in it needs. It needs: {needs}. To give it for a trait, write \
             `let service: Arc<dyn Trait> = Arc::new(..)` first"
        ))
        .into())
    }
}

/// A function with `#[provide]` returned an error.
#[derive(Debug)]
struct ProviderFailed {
    provider: &'static str,
    cause: Throwable,
}
impl fmt::Display for ProviderFailed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "The provider {} failed: {}", self.provider, self.cause)
    }
}
impl std::error::Error for ProviderFailed {}
impl CortenQLException for ProviderFailed {
    fn throwable_cause(&self) -> Option<&Throwable> {
        Some(&self.cause)
    }
}

/// What is given to the resolvers of a module from outside, such as a database or a client. There is one service
/// of each type.
///
/// A service is an `Arc<T>`, and `T` is its key. A parameter `database: &Database` or
/// `database: Arc<Database>` of a resolver gets the service that was added as an `Arc<Database>`. `T` can be a trait
/// object: add an `Arc<dyn Trait>`, and take it as `&dyn Trait`. `dyn Trait + Send + Sync` is another type than
/// `dyn Trait`, so write it in both places or in none.
///
/// What a module can make itself needs no entry here: put `#[provide]` on the struct or on the function that
/// makes it. A service that is given here is used in place of a provided one of the same type. The module does not start
/// with a service that nothing in it needs.
///
/// ```ignore
/// pub fn module() -> Result<Resolvers> {
///     let client: Arc<dyn ExternalDataClient> = Arc::new(FilmArchive);
///     let services = Services::default()
///         .with(client)
///         .with(Arc::new(Characters::default()))
///         .with(Arc::new(Cast::default()))
///         .with(Arc::new(data::films()));
///     Ok(resolvers!("filmography", services)?.with_named_fragments(FRAGMENTS))
/// }
///
/// #[resolver]
/// async fn all_characters(
///     ctx: FieldContext<query::AllCharacters>,
///     characters: &Characters,
/// ) -> FieldResult<query::AllCharacters> { ... }
/// ```
#[derive(Default)]
pub struct Services(HashMap<TypeId, Given>);
/// A service that was given, with the name of its type for messages.
struct Given {
    type_name: &'static str,
    service: Service,
}
impl Services {
    /// Adds a service. Replaces an earlier service of the same type.
    pub fn with<T: ?Sized + Send + Sync + 'static>(mut self, service: Arc<T>) -> Self {
        self.0.insert(TypeId::of::<T>(), Given { type_name: type_name::<T>(), service: Box::new(service) });
        self
    }
    /// Whether nothing was added.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    /// The service of type `T`, or `None` if none was added.
    pub fn get<T: ?Sized + Send + Sync + 'static>(&self) -> Option<Arc<T>> {
        self.0.get(&TypeId::of::<T>())?.service.downcast_ref::<Arc<T>>().cloned()
    }
}

/// Makes a [`Resolvers`] of all resolvers with `#[resolver]` and all fragments with `#[fragment]` in the
/// Rust module it is called in and in the Rust modules below it.
///
/// The first argument is the name of the module, which appears in logs and in the attribution of
/// errors. The optional second argument has the [`Services`] that the resolvers
/// have as parameters.
///
/// Gives a `Result`, which is an error if a resolver needs a service that is not there. Resolvers in other
/// Rust modules are left out, so one crate can have several modules. That every field
/// with `@resolver` has a resolver is checked later, when the service is built.
///
/// Registration is scoped to the calling Cargo package, version, crate and Rust module. For example,
/// `app::films_extra` is outside `app::films`, and linking two versions of a module keeps their
/// resolvers separate. What `src/main.rs` or a file in `tests` registers is not part of the library of the package.
///
/// ```ignore
/// // Without services:
/// pub fn module() -> Result<Resolvers> {
///     resolvers!("hello")
/// }
///
/// // With services:
/// pub fn module(database: Arc<Database>) -> Result<Resolvers> {
///     resolvers!("users", Services::default().with(database))
/// }
/// ```
#[macro_export]
macro_rules! resolvers {
    ($name:expr $(,)?) => {
        $crate::resolvers!($name, $crate::runtime::registration::Services::default())
    };
    ($name:expr, $services:expr $(,)?) => {
        $crate::runtime::registration::register(
            $crate::runtime::resolvers::Resolvers::new($name),
            $crate::__cortenql_registration_path!(),
            &$services,
        )
    };
}

/// Shared by the resolver attribute and resolvers! so both use the caller's package identity.
#[doc(hidden)]
#[macro_export]
macro_rules! __cortenql_registration_path {
    () => {
        $crate::runtime::registration::RustModule {
            path: ::core::concat!(
                ::core::env!("CARGO_PKG_NAME"),
                "@",
                ::core::env!("CARGO_PKG_VERSION"),
                "::",
                ::core::module_path!()
            ),
            binary: ::core::option_env!("CARGO_BIN_NAME"),
            is_test: ::core::cfg!(test),
        }
    };
}

/// Adds the fragments and the registrations whose Rust module is `rust_module` or inside it to `module`. Used by
/// [`resolvers!`] and `cortenql::module!`.
#[doc(hidden)]
pub fn register(module: Resolvers, rust_module: RustModule, services: &Services) -> Result<Resolvers, Throwable> {
    let fragments = inventory::iter::<Fragments>().filter(|it| it.rust_module.is_inside(&rust_module));
    let module = fragments.fold(module, |module, it| module.with_named_fragments(it.document));
    let injector = Injector {
        rust_module,
        given: services,
        needed: RefCell::default(),
        made: RefCell::default(),
        making: RefCell::default(),
    };
    let registrations = inventory::iter::<Registration>().filter(|it| it.rust_module.is_inside(&rust_module));
    let module = registrations.into_iter().try_fold(module, |module, it| (it.register)(module, &injector))?;
    injector.check_given(module.name())?;
    Ok(module)
}
