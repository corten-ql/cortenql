//! The Rust counterpart of `java.lang.Throwable` as Viaduct uses it.
//!
//! Upstream classifies failures with marker interfaces (`PassthroughException`,
//! `TenantException`, `DataFailureException`) and walks `cause` chains with `is`
//! checks. [`ViaductException`] carries the same classification, and [`Throwable`]
//! is the cheaply clonable value stored in results, cells and error lists.
use std::any::Any;
use std::error::Error;
use std::fmt;
use std::sync::Arc;

/// An exception type. The `is_*` methods replace Kotlin's marker interfaces.
pub trait ViaductException: Error + Any + Send + Sync {
    /// Kotlin: `is PassthroughException`. Already classified, must not be re-wrapped.
    fn is_passthrough(&self) -> bool {
        false
    }
    /// Kotlin: `is TenantException`. Attributed to tenant code.
    fn is_tenant(&self) -> bool {
        false
    }
    /// Kotlin: `is DataFailureException`. Produced while resolving field data.
    fn is_data_failure(&self) -> bool {
        false
    }
    /// Kotlin: `is TenantUsageException`, including subclasses.
    fn is_tenant_usage(&self) -> bool {
        false
    }
    /// Kotlin: `is CancellationException`.
    fn is_cancellation(&self) -> bool {
        false
    }
    fn throwable_cause(&self) -> Option<&Throwable> {
        None
    }
    /// Kotlin: `javaClass.simpleName`.
    fn class_name(&self) -> &'static str {
        let full = std::any::type_name::<Self>();
        let base = full.split('<').next().unwrap_or(full);
        base.rsplit("::").next().unwrap_or(base)
    }
}

#[derive(Clone)]
pub struct Throwable(Arc<dyn ViaductException>);

impl Throwable {
    pub fn new(exception: impl ViaductException) -> Self {
        Self(Arc::new(exception))
    }

    /// Wraps any standard error that carries no Viaduct classification.
    pub fn from_error(error: impl Error + Send + Sync + 'static) -> Self {
        Self::new(ForeignException(Box::new(error)))
    }

    pub fn message(message: impl Into<String>) -> Self {
        Self::new(MessageException(message.into()))
    }

    /// Kotlin: `this as? T`.
    pub fn downcast_ref<T: ViaductException>(&self) -> Option<&T> {
        let any: &dyn Any = &*self.0;
        any.downcast_ref::<T>()
    }

    pub fn is<T: ViaductException>(&self) -> bool {
        self.downcast_ref::<T>().is_some()
    }

    /// Referential equality, Kotlin's `===`.
    pub fn same(&self, other: &Throwable) -> bool {
        std::ptr::addr_eq(Arc::as_ptr(&self.0), Arc::as_ptr(&other.0))
    }
}

impl std::ops::Deref for Throwable {
    type Target = dyn ViaductException;
    fn deref(&self) -> &Self::Target {
        &*self.0
    }
}

/// Like `Throwable.toString()`: the class name followed by the message, if any.
/// The class name is the simple Rust name, not a JVM qualified name.
impl fmt::Display for Throwable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = self.0.to_string();
        if message.is_empty() {
            f.write_str(self.0.class_name())
        } else {
            write!(f, "{}: {message}", self.0.class_name())
        }
    }
}

impl fmt::Debug for Throwable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self}")?;
        if let Some(cause) = self.0.throwable_cause() {
            write!(f, " caused by {cause:?}")?;
        }
        Ok(())
    }
}

/// Exceptions compare by identity on the JVM.
impl PartialEq for Throwable {
    fn eq(&self, other: &Self) -> bool {
        self.same(other)
    }
}
impl Eq for Throwable {}

impl<T: ViaductException> From<T> for Throwable {
    fn from(value: T) -> Self {
        Self::new(value)
    }
}

/// A plain exception with a message, such as `IllegalStateException`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MessageException(pub String);
impl fmt::Display for MessageException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
impl Error for MessageException {}
impl ViaductException for MessageException {}

/// A panic raised by tenant code, the counterpart of a thrown `java.lang.Error`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PanicException(pub String);
impl PanicException {
    pub(crate) fn from_payload(payload: Box<dyn Any + Send>) -> Throwable {
        let message = payload
            .downcast_ref::<&'static str>()
            .map(|s| (*s).to_owned())
            .or_else(|| payload.downcast_ref::<String>().cloned())
            .unwrap_or_else(|| "panic with a non-string payload".to_owned());
        Throwable::new(PanicException(message))
    }
}
impl fmt::Display for PanicException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
impl Error for PanicException {}
impl ViaductException for PanicException {}

/// Kotlin: `kotlinx.coroutines.CancellationException`.
#[derive(Debug, Clone)]
pub struct CancellationException {
    pub message: String,
    pub cause: Option<Throwable>,
}
impl CancellationException {
    pub fn new(message: impl Into<String>) -> Self {
        Self { message: message.into(), cause: None }
    }
}
impl fmt::Display for CancellationException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}
impl Error for CancellationException {}
impl ViaductException for CancellationException {
    fn is_cancellation(&self) -> bool {
        true
    }
    fn throwable_cause(&self) -> Option<&Throwable> {
        self.cause.as_ref()
    }
}

#[derive(Debug)]
struct ForeignException(Box<dyn Error + Send + Sync>);
impl fmt::Display for ForeignException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}
impl Error for ForeignException {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        self.0.source()
    }
}
impl ViaductException for ForeignException {}

macro_rules! jvm_exception {
    ($($(#[$doc:meta])* $name:ident,)*) => {
        $($(#[$doc])*
        #[derive(Debug, Clone, PartialEq, Eq)]
        pub struct $name(pub String);
        impl $name {
            pub fn new(message: impl Into<String>) -> Self {
                Self(message.into())
            }
        }
        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&self.0)
            }
        }
        impl Error for $name {}
        impl ViaductException for $name {})*
    };
}
jvm_exception! {
    /// Kotlin: a failed `require`.
    IllegalArgumentException,
    /// Kotlin: a failed `check`.
    IllegalStateException,
}
