//! How the engine creates the types that hold tenant code, such as resolvers.
//!
//! Upstream passes a `java.lang.Class` and the default injector calls its constructor through
//! reflection. Rust has none, so a [`Class`] carries its default constructor, if it has one.
use std::any::{type_name, Any, TypeId};
use std::fmt;
use std::hash::{Hash, Hasher};
use std::sync::{Arc, LazyLock};

use vd_shared_errors::throwable::{IllegalStateException, Throwable};

pub type Instance = Arc<dyn Any + Send + Sync>;

/// Creates a new instance on each call.
pub type Provider<T = Instance> = Arc<dyn Fn() -> Result<T, Throwable> + Send + Sync>;

/// Names a type at run time. Two values are equal if they name the same type.
#[derive(Clone, Copy)]
pub struct Class {
    id: TypeId,
    name: &'static str,
    constructor: Option<fn() -> Instance>,
}
impl Class {
    /// A type that only a custom injector can create.
    pub fn of<T: Any>() -> Self {
        Self { id: TypeId::of::<T>(), name: type_name::<T>(), constructor: None }
    }
    /// A type that can also be created without an injector.
    pub fn with_default<T: Any + Send + Sync + Default>() -> Self {
        Self { constructor: Some(|| Arc::new(T::default())), ..Self::of::<T>() }
    }
    pub fn name(&self) -> &'static str {
        self.name
    }
    pub fn constructor(&self) -> Option<fn() -> Instance> {
        self.constructor
    }
}
impl PartialEq for Class {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}
impl Eq for Class {}
impl Hash for Class {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.id.hash(state);
    }
}
impl fmt::Debug for Class {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "class {}", self.name)
    }
}

/// Supplies the instances that tenant code runs on. The engine asks for a new one for every call
/// of a tenant function, also when a request calls the same function several times.
pub trait CodeInjector: Send + Sync {
    /// Fails if this injector cannot create the class.
    fn get_provider(&self, class: &Class) -> Result<Provider, Throwable>;
}
impl dyn CodeInjector {
    /// The injector for services that do not configure one. Always the same object.
    pub fn naive() -> Arc<dyn CodeInjector> {
        static NAIVE: LazyLock<Arc<dyn CodeInjector>> = LazyLock::new(|| Arc::new(NaiveCodeInjector));
        NAIVE.clone()
    }
    /// Like [`get_provider`](CodeInjector::get_provider), for a type known at compile time. The
    /// provider fails if the injector returns an instance of another type.
    pub fn provider_of<T: Any + Send + Sync>(&self, class: &Class) -> Result<Provider<Arc<T>>, Throwable> {
        let provider = self.get_provider(class)?;
        Ok(Arc::new(move || {
            provider()?.downcast::<T>().map_err(|_| {
                let message = format!("The provided object is not an instance of {}", type_name::<T>());
                IllegalStateException(message).into()
            })
        }))
    }
}

/// Creates types through their default constructor. Meant for tests and very simple applications.
#[derive(Debug, Clone, Copy, Default)]
pub struct NaiveCodeInjector;
impl CodeInjector for NaiveCodeInjector {
    fn get_provider(&self, class: &Class) -> Result<Provider, Throwable> {
        match class.constructor() {
            Some(constructor) => Ok(Arc::new(move || Ok(constructor()))),
            None => Err(IllegalStateException(format!("{class:?} has no default constructor")).into()),
        }
    }
}
