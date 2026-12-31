//! Finds the resolvers that have `#[resolver]`, the access checks that have `#[access_check]` and the fragments that
//! have `#[fragment]`, and gives the resolvers and the access checks the services they need.
//!
//! `#[resolver]` and `#[access_check]` add a [`Registration`] to a list that the linker collects, `#[fragment]` adds a
//! [`Fragments`] to another and `#[provide]` a [`Provider`] to a third. [`resolvers!`](crate::resolvers!) takes the
//! entries of its Rust module. It makes each resolver with the [`Services`] that were given to the module, and
//! with what the module provides for the rest.
use std::any::{type_name, Any, TypeId};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::fmt;
use std::sync::Arc;

pub use cortenql_engine::api::services::Services;
use cortenql_errors::error::{Error, InvalidArgumentError, Kind};

use crate::runtime::resolvers::Resolvers;

/// Used by the macros.
#[doc(hidden)]
pub use inventory;

/// A place in the code of a program: a Rust module, and the crate that has it. Made by `__cortenql_code_location!`.
///
/// `module!()` takes the resolvers whose place is inside its own.
///
/// Two crates of one program can have the same `path`: `src/main.rs` and `src/lib.rs` of one package, a test file with
/// the name of its package, or a library and the build of it that has its unit tests. The other fields keep them apart.
#[doc(hidden)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CodeLocation {
    /// The package with its version, and the path of the Rust module, such as `films@0.1.0::films::nodes`.
    pub path: &'static str,
    /// The name of the binary that the code is compiled into directly. `None` in a library.
    pub binary: Option<&'static str>,
    /// Whether the crate is compiled as a test.
    pub is_test: bool,
}
impl CodeLocation {
    /// Whether this is `parent` or below it, in the same crate. `app::films_extra` is not inside `app::films`.
    pub(crate) fn is_inside(&self, parent: &Self) -> bool {
        let below = self.path.strip_prefix(parent.path);
        below.is_some_and(|rest| rest.is_empty() || rest.starts_with("::"))
            && (self.binary, self.is_test) == (parent.binary, parent.is_test)
    }
}

/// Adds one resolver or access check to a module, taking its fields from the injector.
type Register = fn(Resolvers, &Injector<'_>) -> Result<Resolvers, Error>;

/// Made by `#[resolver]` and `#[access_check]`.
#[doc(hidden)]
pub struct Registration {
    /// Where the function is.
    location: CodeLocation,
    is_access_check: bool,
    /// Makes the resolver or the access check, and adds it to a module.
    register: Register,
}
impl Registration {
    /// Called by the code that the attribute generates.
    pub const fn new(location: CodeLocation, is_access_check: bool, register: Register) -> Self {
        Self { location, is_access_check, register }
    }
}
inventory::collect!(Registration);

/// Made by `module!()` and `resolvers!`: the place whose functions they collect, and everything inside it.
#[doc(hidden)]
pub struct CollectedPlace(pub CodeLocation);
inventory::collect!(CollectedPlace);

/// Made by `#[fragment]`: a document of named fragments.
#[doc(hidden)]
pub struct Fragments {
    /// Where the constant is.
    location: CodeLocation,
    /// The value of the constant.
    document: &'static str,
}
impl Fragments {
    /// Called by the code that `#[fragment]` generates.
    pub const fn new(location: CodeLocation, document: &'static str) -> Self {
        Self { location, document }
    }
}
inventory::collect!(Fragments);

/// A service that a module made: an `Arc<T>`.
type Service = Box<dyn Any + Send + Sync>;

/// Made by `#[provide]`: how a module makes the service of one type.
#[doc(hidden)]
pub struct Provider {
    /// Where the struct or the function is.
    location: CodeLocation,
    /// The `T` of the `Arc<T>` that resolvers ask for.
    type_id: fn() -> TypeId,
    /// The name of that type, for messages.
    type_name: fn() -> &'static str,
    /// Makes the service. What it needs itself, it takes from the injector.
    provide: fn(&Injector<'_>) -> Result<Service, Error>,
}
impl Provider {
    /// Called by the code that `#[provide]` generates. `provide` must return an `Arc` of the type of `type_id`, and
    /// `type_name` is the name of the same type.
    pub const fn new(
        location: CodeLocation,
        type_id: fn() -> TypeId,
        type_name: fn() -> &'static str,
        provide: fn(&Injector<'_>) -> Result<Service, Error>,
    ) -> Self {
        Self { location, type_id, type_name, provide }
    }
}
inventory::collect!(Provider);

/// The types of the services that resolvers and providers asked for, with their names.
#[doc(hidden)]
pub type RequestedServices = RefCell<HashMap<TypeId, &'static str>>;

/// Where the resolvers of one module get their services while the module is put together: first from the
/// [`Services`] that were given to it, then from what the module provides with `#[provide]`.
///
/// A provided service is made when the first resolver or provider needs it, and once. One that nothing needs is
/// not made.
#[doc(hidden)]
pub struct Injector<'a> {
    /// Where the module is, whose providers it uses.
    location: CodeLocation,
    given: &'a Services,
    requested_services: &'a RequestedServices,
    made: RefCell<HashMap<TypeId, Service>>,
    /// The types that are being made, outermost first. Finds services that need each other in a circle.
    making: RefCell<Vec<ServiceType>>,
}
struct ServiceType {
    id: TypeId,
    name: &'static str,
}
impl Injector<'_> {
    /// The service of type `T` for the function `provider`. Used by `#[provide]`.
    pub fn require_for<T: ?Sized + Send + Sync + 'static>(&self, provider: &str) -> Result<Arc<T>, Error> {
        self.require(&format!("The provider {provider}"))
    }

    /// The error for a function with `#[provide]` that returned `cause`. Used by `#[provide]`.
    pub fn failed(&self, provider: &'static str, cause: Error) -> Error {
        ProviderFailed { provider, cause }.into()
    }

    /// The service of type `T`: the one that was given, or the one that was made before, or a new one of its provider.
    /// `wanted_by` is who needs it, for the message, such as `Resolver books`.
    pub fn require<T: ?Sized + Send + Sync + 'static>(&self, wanted_by: &str) -> Result<Arc<T>, Error> {
        let (id, name) = (TypeId::of::<T>(), type_name::<T>());
        self.requested_services.borrow_mut().insert(id, name);
        if let Some(given) = self.given.get() {
            return Ok(given);
        }
        if let Some(made) = self.already_made() {
            return Ok(made);
        }
        let providers = providers_of(&self.location);
        let Some(provider) = providers.iter().find(|provider| (provider.type_id)() == id) else {
            return Err(self.missing_service(name, wanted_by, &providers));
        };
        self.check_not_being_made(id, name)?;

        self.making.borrow_mut().push(ServiceType { id, name });
        let result = (provider.provide)(self);
        self.making.borrow_mut().pop();
        let service = result?;
        let Some(made) = service.downcast_ref::<Arc<T>>().cloned() else {
            let message = format!("The provider of {name} made a value of another type");
            return Err(InvalidArgumentError(message).into());
        };
        self.made.borrow_mut().insert(id, service);
        Ok(made)
    }

    /// The service of type `T`, if a provider has made it before.
    fn already_made<T: ?Sized + Send + Sync + 'static>(&self) -> Option<Arc<T>> {
        let made = self.made.borrow();
        let service = made.get(&TypeId::of::<T>())?;
        service.downcast_ref::<Arc<T>>().cloned()
    }

    /// Fails if the service is needed to make itself, directly or through others.
    fn check_not_being_made(&self, id: TypeId, name: &str) -> Result<(), Error> {
        let making = self.making.borrow();
        // By ID, because two types can have the same name, for example in two blocks of code.
        if !making.iter().any(|service| service.id == id) {
            return Ok(());
        }
        let names: Vec<_> = making.iter().map(|service| service.name).collect();
        let circle = names.join(" needs ");
        let message = format!("Provided services need each other in a circle: {circle} needs {name}");
        Err(InvalidArgumentError(message).into())
    }

    /// The error for a service that is neither given nor provided. It lists those that are, because the service can be
    /// there as another type, such as an `Arc` of the one that is needed, or a `dyn Trait` where a
    /// `dyn Trait + Send + Sync` is needed.
    fn missing_service(&self, name: &str, wanted_by: &str, providers: &[&Provider]) -> Error {
        let provided_names: Vec<_> = providers.iter().map(|provider| (provider.type_name)()).collect();
        let given_names: Vec<_> = self.given.types().map(|(_, name)| name).collect();
        let provided = sentence_with_names("It provides", provided_names);
        let given = sentence_with_names("The services are", given_names);
        InvalidArgumentError(format!(
            "{wanted_by} needs a {name}, which is not in the services and which the module does not provide\
             {provided}{given}"
        ))
        .into()
    }
}

/// Continues a message with another sentence, such as `. It provides: A, B`. Empty if there are no names.
fn sentence_with_names(start: &str, mut names: Vec<&str>) -> String {
    if names.is_empty() {
        return String::new();
    }
    names.sort_unstable();
    format!(". {start}: {}", names.join(", "))
}

/// The functions and structs with `#[provide]` at this place and inside it.
fn providers_of(location: &CodeLocation) -> Vec<&'static Provider> {
    inventory::iter::<Provider>().filter(|provider| provider.location.is_inside(location)).collect()
}

/// Fails if a service was given that nothing asked for. It is most likely there as the wrong type, and a module uses its
/// own in its place, such as the real one in a test that gives a fake. `given_to` starts the message.
#[doc(hidden)]
pub fn check_given(given_to: &str, given: &Services, requested_services: &RequestedServices) -> Result<(), Error> {
    let requested_services = requested_services.borrow();
    let unused = given.types().filter(|(id, _)| !requested_services.contains_key(id)).map(|(_, name)| name);
    let Some(name) = unused.min() else { return Ok(()) };
    let mut names: Vec<_> = requested_services.values().copied().collect();
    names.sort_unstable();
    let needs = if names.is_empty() { "no services".to_owned() } else { names.join(", ") };
    Err(InvalidArgumentError(format!(
        "{given_to} was given a {name}, which nothing in it needs. It needs: {needs}. To give it for a trait, write \
         `let service: Arc<dyn Trait> = Arc::new(..)` first"
    ))
    .into())
}

/// A function with `#[provide]` returned an error.
#[derive(Debug)]
struct ProviderFailed {
    provider: &'static str,
    cause: Error,
}
impl fmt::Display for ProviderFailed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "The provider {} failed: {}", self.provider, self.cause)
    }
}
impl From<ProviderFailed> for Error {
    fn from(error: ProviderFailed) -> Self {
        let cause = error.cause.clone();
        Self::of_kind(Kind::Resolver, error, cause)
    }
}

/// Makes a [`Resolvers`] of all resolvers with `#[resolver]`, all access checks with `#[access_check]` and all
/// fragments with `#[fragment]` in the Rust module it is called in and in the Rust modules below it.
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
/// ```no_run
/// # include!(concat!(env!("CARGO_MANIFEST_DIR"), "/testdata/examples.rs"));
/// // Without services:
/// fn hello() -> Result<Resolvers> {
///     resolvers!("hello")
/// }
///
/// // With services:
/// fn users(database: Arc<Database>) -> Result<Resolvers> {
///     resolvers!("users", Services::default().with(database))
/// }
/// # fn main() {}
/// ```
#[macro_export]
macro_rules! resolvers {
    ($name:expr $(,)?) => {
        $crate::resolvers!($name, $crate::runtime::registration::Services::default())
    };
    ($name:expr, $services:expr $(,)?) => {
        $crate::runtime::registration::register(
            $crate::runtime::resolvers::Resolvers::new($name),
            $crate::__cortenql_collected_place!(),
            &$services,
        )
    };
}

/// Shared by the resolver attribute and resolvers! so both use the caller's package identity.
#[doc(hidden)]
#[macro_export]
macro_rules! __cortenql_code_location {
    () => {
        $crate::runtime::registration::CodeLocation {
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

/// The code location, which is also noted as one whose functions are collected. The note is there without running the
/// code, so what it says does not depend on which modules an app uses.
#[doc(hidden)]
#[macro_export]
macro_rules! __cortenql_collected_place {
    () => {{
        const LOCATION: $crate::runtime::registration::CodeLocation = $crate::__cortenql_code_location!();
        $crate::runtime::registration::inventory::submit! {
            $crate::runtime::registration::CollectedPlace(LOCATION)
        }
        LOCATION
    }};
}

/// Adds the fragments and the registrations that are at `location` or inside it to `module`. Used by
/// [`resolvers!`].
#[doc(hidden)]
pub fn register(module: Resolvers, location: CodeLocation, services: &Services) -> Result<Resolvers, Error> {
    let requested_services = RequestedServices::default();
    let module = register_in(module, location, services, &requested_services)?;
    check_given(&format!("Module '{}'", module.name()), services, &requested_services)?;
    Ok(module)
}

/// Like [`register`], for one of several modules that are given the same services. Adds the types that it asks for to
/// `requested_services`, for [`check_given`]. Used by `compose`.
#[doc(hidden)]
pub fn register_in(
    module: Resolvers,
    location: CodeLocation,
    services: &Services,
    requested_services: &RequestedServices,
) -> Result<Resolvers, Error> {
    check_access_checks_are_collected()?;
    check_provided_once(module.name(), &location)?;

    let mut module = module;
    for fragments in inventory::iter::<Fragments>() {
        if fragments.location.is_inside(&location) {
            module = module.with_named_fragments(fragments.document);
        }
    }
    let injector = Injector {
        location,
        given: services,
        requested_services,
        made: RefCell::default(),
        making: RefCell::default(),
    };
    for registration in inventory::iter::<Registration>() {
        if registration.location.is_inside(&location) {
            module = (registration.register)(module, &injector)?;
        }
    }
    Ok(module)
}

/// Fails if an access check of the program is outside every module. It would never run, and nobody would notice that the
/// field is not guarded. A missing resolver is found when the service is built.
fn check_access_checks_are_collected() -> Result<(), Error> {
    for Registration { location, .. } in inventory::iter::<Registration>().filter(|entry| entry.is_access_check) {
        if !inventory::iter::<CollectedPlace>().any(|place| location.is_inside(&place.0)) {
            let message = format!(
                "There is a function with #[access_check] in {}, which is outside every module, so it \
                 would never run. Move it to where `module!()` or `resolvers!` is, or into a Rust module below",
                location.path
            );
            return Err(InvalidArgumentError(message).into());
        }
    }
    Ok(())
}

/// Fails if the module has two providers of one type. Also if nothing needs the service or the app gives one. Otherwise
/// a test with a fake would pass, and the app that uses the real one would not start.
fn check_provided_once(module_name: &str, location: &CodeLocation) -> Result<(), Error> {
    let mut provided = HashSet::new();
    for provider in providers_of(location) {
        let is_first = provided.insert((provider.type_id)());
        if !is_first {
            let message = format!("Module '{module_name}' provides a {} more than once", (provider.type_name)());
            return Err(InvalidArgumentError(message).into());
        }
    }
    Ok(())
}
