//! Finds the resolvers that have `#[resolver]`.
use std::any::{type_name, Any, TypeId};
use std::collections::HashMap;
use std::sync::Arc;

use vd_shared_errors::throwable::{IllegalArgumentException, Throwable};

use crate::tenant_module::TenantModule;

/// Used by the macros.
#[doc(hidden)]
pub use inventory;

type Register = fn(TenantModule, &Services) -> Result<TenantModule, Throwable>;

/// Made by `#[resolver]`.
#[doc(hidden)]
pub struct Registration {
    rust_module: &'static str,
    register: Register,
}
impl Registration {
    pub const fn new(rust_module: &'static str, register: Register) -> Self {
        Self { rust_module, register }
    }
}
inventory::collect!(Registration);

/// What resolvers share, such as a database. There is one service of each type.
#[derive(Default)]
pub struct Services(HashMap<TypeId, Box<dyn Any + Send + Sync>>);
impl Services {
    /// Replaces an earlier service of the same type.
    pub fn with<T: ?Sized + Send + Sync + 'static>(mut self, service: Arc<T>) -> Self {
        self.0.insert(TypeId::of::<T>(), Box::new(service));
        self
    }
    pub fn get<T: ?Sized + Send + Sync + 'static>(&self) -> Option<Arc<T>> {
        self.0.get(&TypeId::of::<T>())?.downcast_ref::<Arc<T>>().cloned()
    }
    /// Used by `#[resolver]`.
    #[doc(hidden)]
    pub fn require<T: ?Sized + Send + Sync + 'static>(&self, resolver: &str) -> Result<Arc<T>, Throwable> {
        self.get().ok_or_else(|| {
            let message = format!("Resolver {resolver} needs a {}, which is not in the services", type_name::<T>());
            IllegalArgumentException(message).into()
        })
    }
}

/// Makes a module of all resolvers with `#[resolver]` in this Rust module and the ones below it.
/// Gives a `Result`, which is an error if a service is missing.
///
/// ```ignore
/// tenant_module!("books", Services::default().with(database))?
/// ```
#[macro_export]
macro_rules! tenant_module {
    ($name:expr $(,)?) => {
        $crate::tenant_module!($name, $crate::registration::Services::default())
    };
    ($name:expr, $services:expr $(,)?) => {
        $crate::registration::collect($name, module_path!(), &$services)
    };
}

/// Used by [`tenant_module!`].
#[doc(hidden)]
pub fn collect(name: &str, rust_module: &str, services: &Services) -> Result<TenantModule, Throwable> {
    let is_inside = |path: &str| {
        path.strip_prefix(rust_module).is_some_and(|rest| rest.is_empty() || rest.starts_with("::"))
    };
    let registrations = inventory::iter::<Registration>().filter(|it| is_inside(it.rust_module));
    registrations.into_iter().try_fold(TenantModule::new(name), |module, it| (it.register)(module, services))
}
