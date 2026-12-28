//! [`Throwable`], the error value of CortenQL, and [`CortenQLException`], the trait of the errors behind it.
//!
//! The framework decides what to do with a failure from its class: whether it was already attributed
//! (passthrough), whether module code is to blame, whether it is a failure of data, or a cancellation.
//! [`CortenQLException`] carries this classification as `is_*` methods, and errors form chains through
//! [`CortenQLException::throwable_cause`]. [`Throwable`] is the cheaply clonable value stored in results, cells
//! and error lists.
use std::any::Any;
use std::error::Error;
use std::fmt;
use std::sync::Arc;

/// An error type that can be held by a [`Throwable`].
///
/// The `is_*` methods classify the error, and all default to `false`. Implement the trait for your own error
/// types to give them a class name in messages; most module errors need no overrides.
///
/// ```
/// # use std::fmt;
/// # use cortenql_errors::throwable::{CortenQLException, Throwable};
/// #[derive(Debug)]
/// struct SecurityException;
/// impl fmt::Display for SecurityException {
///     fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
///         f.write_str("Insufficient permissions!")
///     }
/// }
/// impl std::error::Error for SecurityException {}
/// impl CortenQLException for SecurityException {}
///
/// let error = Throwable::new(SecurityException);
/// assert_eq!("SecurityException: Insufficient permissions!", error.to_string());
/// ```
pub trait CortenQLException: Error + Any + Send + Sync {
    /// Whether the error is already classified. The `handle_*` wrappers never wrap such an error again.
    fn is_passthrough(&self) -> bool {
        false
    }
    /// Whether the error is attributed to module code.
    fn is_module_error(&self) -> bool {
        false
    }
    /// Whether the error was produced while resolving the data of a field, as opposed to a bug.
    fn is_data_failure(&self) -> bool {
        false
    }
    /// Whether module code used the module API in an invalid way. Such an error is never turned into a null.
    fn is_usage_error(&self) -> bool {
        false
    }
    /// Whether the error means that the work was cancelled.
    fn is_cancellation(&self) -> bool {
        false
    }
    /// The error that led to this one, if there is one. `None` by default.
    fn throwable_cause(&self) -> Option<&Throwable> {
        None
    }
    /// The name of the Rust type, without its module path and type parameters. [`Throwable`] shows it before the
    /// message.
    fn class_name(&self) -> &'static str {
        let full = std::any::type_name::<Self>();
        let base = full.split('<').next().unwrap_or(full);
        base.rsplit("::").next().unwrap_or(base)
    }
}

/// The error value of CortenQL: a shared, cheaply clonable [`CortenQLException`].
///
/// Every fallible call of the framework and every resolver returns `Result<T, Throwable>`. Any type that
/// implements [`CortenQLException`] converts with `into()` or `?`. Use [`Throwable::message`] for a plain message
/// and [`Throwable::from_error`] for an error of another library. A `Throwable` dereferences to its
/// `CortenQLException`, so the classification methods can be called on it directly.
///
/// `Display` shows the class name and then the message, such as `IllegalArgumentException: bad limit`, or only
/// the class name if the message is empty. `Debug` also shows the chain of causes. Two values are equal only if
/// they are the same error, not if they look the same.
///
/// A resolver that fails with a `Throwable` fails its field, not the request. The three usual ways to make one:
///
/// ```
/// # use cortenql_errors::throwable::{IllegalArgumentException, Throwable};
/// fn parse_price(text: &str) -> Result<f64, Throwable> {
///     if text.is_empty() {
///         return Err(Throwable::message("The price is missing"));
///     }
///     // An error of another library:
///     let price = text.parse::<f64>().map_err(Throwable::from_error)?;
///     if price < 0.0 {
///         // A typed error:
///         return Err(IllegalArgumentException(format!("The price is negative: {price}")).into());
///     }
///     Ok(price)
/// }
///
/// assert_eq!("MessageException: The price is missing", parse_price("").unwrap_err().to_string());
/// assert_eq!("IllegalArgumentException: The price is negative: -1", parse_price("-1").unwrap_err().to_string());
/// ```
#[derive(Clone)]
pub struct Throwable(Arc<dyn CortenQLException>);

impl Throwable {
    /// Wraps an error type. The same as `exception.into()`.
    pub fn new(exception: impl CortenQLException) -> Self {
        Self(Arc::new(exception))
    }

    /// Wraps any standard error. It has no classification, and its class name is `ForeignException`.
    pub fn from_error(error: impl Error + Send + Sync + 'static) -> Self {
        Self::new(ForeignException(Box::new(error)))
    }

    /// An error with only a message. Its class name is `MessageException`.
    pub fn message(message: impl Into<String>) -> Self {
        Self::new(MessageException(message.into()))
    }

    /// The error as the type `T`, or `None` if it has another type. Does not look at causes.
    pub fn downcast_ref<T: CortenQLException>(&self) -> Option<&T> {
        let any: &dyn Any = &*self.0;
        any.downcast_ref::<T>()
    }

    /// Whether the error has the type `T`. Does not look at causes.
    pub fn is<T: CortenQLException>(&self) -> bool {
        self.downcast_ref::<T>().is_some()
    }

    /// Whether both values are the same error, that is, clones of one `Throwable`.
    pub fn same(&self, other: &Throwable) -> bool {
        std::ptr::addr_eq(Arc::as_ptr(&self.0), Arc::as_ptr(&other.0))
    }
}

impl std::ops::Deref for Throwable {
    type Target = dyn CortenQLException;
    fn deref(&self) -> &Self::Target {
        &*self.0
    }
}

/// The class name followed by the message, or only the class name if the message is empty.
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

/// Like `Display`, followed by ` caused by ` and each cause in turn.
impl fmt::Debug for Throwable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self}")?;
        if let Some(cause) = self.0.throwable_cause() {
            write!(f, " caused by {cause:?}")?;
        }
        Ok(())
    }
}

/// Errors compare by identity, see [`Throwable::same`].
impl PartialEq for Throwable {
    fn eq(&self, other: &Self) -> bool {
        self.same(other)
    }
}
impl Eq for Throwable {}

impl<T: CortenQLException> From<T> for Throwable {
    fn from(value: T) -> Self {
        Self::new(value)
    }
}

/// A plain error with a message and no classification. Created by [`Throwable::message`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MessageException(pub String);
impl fmt::Display for MessageException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
impl Error for MessageException {}
impl CortenQLException for MessageException {}

/// A panic in module code, caught by the wrappers for module calls. Holds the message of the panic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PanicException(pub String);
impl PanicException {
    /// Turns the payload of a caught panic into an error. A payload that is not a string gets a fixed message.
    pub fn from_payload(payload: Box<dyn Any + Send>) -> Throwable {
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
impl CortenQLException for PanicException {}

/// The work was cancelled. The wrappers keep it apart from failures where cancellation must stay visible.
#[derive(Debug, Clone)]
pub struct CancellationException {
    /// Why the work was cancelled.
    pub message: String,
    /// The failure that led to the cancellation, if there is one.
    pub cause: Option<Throwable>,
}
impl CancellationException {
    /// A cancellation with a message and no cause.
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
impl CortenQLException for CancellationException {
    fn is_cancellation(&self) -> bool {
        true
    }
    fn throwable_cause(&self) -> Option<&Throwable> {
        self.cause.as_ref()
    }
}

/// A standard error without a CortenQL classification. Created by [`Throwable::from_error`].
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
impl CortenQLException for ForeignException {}

macro_rules! jvm_exception {
    ($($(#[$doc:meta])* $name:ident,)*) => {
        $($(#[$doc])*
        #[derive(Debug, Clone, PartialEq, Eq)]
        pub struct $name(pub String);
        impl $name {
            /// Creates the error from its message.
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
        impl CortenQLException for $name {})*
    };
}
jvm_exception! {
    /// An argument or input is invalid.
    IllegalArgumentException,
    /// A value is not in the state that the call needs.
    IllegalStateException,
}
