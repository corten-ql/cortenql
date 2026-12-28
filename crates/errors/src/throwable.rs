//! [`Throwable`], the error value of CortenQL, and its [`Kind`].
//!
//! A [`Throwable`] holds any Rust error, and next to it what the framework has to know: the kind, and the failure that
//! led to it. It is the cheaply clonable value stored in results, cells and error lists.
use std::any::Any;
use std::error::Error;
use std::fmt;
use std::sync::Arc;

/// Whose failure an error is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// The code of a module used CortenQL in a way that cannot work. Never turned into a null.
    Usage,
    /// Everything that is not of another kind. Any error that a resolver returns, such as one of a database.
    Resolver,
    /// The framework failed, not a module.
    Internal,
    /// The work was stopped, so there is no result. Nobody made a mistake.
    Cancelled,
}

/// The error value of CortenQL. Every fallible call of the framework and every resolver returns
/// `Result<T, Throwable>`.
///
/// Any Rust error becomes one with `?`, both your own types and those of other libraries. Use [`Throwable::message`] if
/// a text is enough. A resolver that fails with a `Throwable` fails its field, not the request.
///
/// Clients only read what was written for them: the text of [`Throwable::message`], and errors in
/// [`Throwable::for_clients`]. The text of any other error can have the name of a table or of a server. Clients get
/// `The field could not be loaded.` for it, and the log has the rest.
///
/// ```
/// # use std::fmt;
/// # use cortenql_errors::throwable::Throwable;
/// #[derive(Debug)]
/// struct NegativePrice(f64);
/// impl fmt::Display for NegativePrice {
///     fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
///         write!(f, "The price is negative: {}", self.0)
///     }
/// }
/// impl std::error::Error for NegativePrice {}
///
/// fn parse_price(text: &str) -> Result<f64, Throwable> {
///     if text.is_empty() {
///         return Err(Throwable::message("The price is missing"));
///     }
///     // An error of another library:
///     let price: f64 = text.parse()?;
///     if price < 0.0 {
///         // An error with a type of its own:
///         return Err(NegativePrice(price).into());
///     }
///     Ok(price)
/// }
///
/// assert_eq!("The price is missing", parse_price("").unwrap_err().to_string());
/// assert_eq!("invalid float literal", parse_price("x").unwrap_err().to_string());
/// assert_eq!("The field could not be loaded.", parse_price("x").unwrap_err().client_message().to_string());
/// let negative = parse_price("-1").unwrap_err();
/// assert_eq!("The price is negative: -1", negative.to_string());
/// assert_eq!(-1.0, negative.downcast_ref::<NegativePrice>().unwrap().0);
/// ```
///
/// `Display` shows the message. `Debug` is for logs, and also shows the name of the error type and the chain of causes. A
/// `Throwable` dereferences to its message. Two values are equal only if they are the same error, not if they look the
/// same.
#[derive(Clone)]
pub struct Throwable(Arc<Failure>);

struct Failure {
    kind: Kind,
    is_attributed: bool,
    is_for_clients: bool,
    cause: Option<ErrorOf>,
    error: Box<dyn Held>,
}

/// What a [`Throwable`] can hold.
trait Held: Send + Sync {
    fn as_any(&self) -> &dyn Any;
    fn message(&self) -> &(dyn fmt::Display + 'static);
    fn source(&self) -> Option<&(dyn Error + 'static)>;
    fn class_name(&self) -> &'static str;
}
/// Any Rust error, which knows its own source.
struct Foreign<E>(E);
impl<E: Error + Send + Sync + 'static> Held for Foreign<E> {
    fn as_any(&self) -> &dyn Any {
        &self.0
    }
    fn message(&self) -> &(dyn fmt::Display + 'static) {
        &self.0
    }
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        self.0.source()
    }
    fn class_name(&self) -> &'static str {
        class_name::<E>()
    }
}
/// An error of the framework. The cause is in the [`Failure`]. Clients can read the message, so it must not have the text
/// of its cause, only the [`client_message`](Throwable::client_message).
struct Own<T>(T);
impl<T: fmt::Display + Send + Sync + 'static> Held for Own<T> {
    fn as_any(&self) -> &dyn Any {
        &self.0
    }
    fn message(&self) -> &(dyn fmt::Display + 'static) {
        &self.0
    }
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        None
    }
    fn class_name(&self) -> &'static str {
        class_name::<T>()
    }
}
/// The name of a Rust type, without its module path and type parameters.
fn class_name<T>() -> &'static str {
    let full = std::any::type_name::<T>();
    let base = full.split('<').next().unwrap_or(full);
    base.rsplit("::").next().unwrap_or(base)
}

impl Throwable {
    /// Wraps any error. The same as `error.into()`, and as what `?` does.
    pub fn new(error: impl Error + Send + Sync + 'static) -> Self {
        Self::foreign(error, false)
    }

    /// Wraps an error whose message clients may read.
    pub fn for_clients(error: impl Error + Send + Sync + 'static) -> Self {
        Self::foreign(error, true)
    }

    fn foreign(error: impl Error + Send + Sync + 'static, is_for_clients: bool) -> Self {
        let error = Box::new(Foreign(error));
        Self(Arc::new(Failure { kind: Kind::Resolver, is_attributed: false, is_for_clients, cause: None, error }))
    }

    /// Wraps any error.
    #[deprecated(note = "`?` does this now, and so does `Throwable::new`")]
    pub fn from_error(error: impl Error + Send + Sync + 'static) -> Self {
        Self::new(error)
    }

    /// An error with only a message, which clients read.
    pub fn message(message: impl Into<String>) -> Self {
        Self::for_clients(MessageException(message.into()))
    }

    /// An error of the framework with a kind and a cause.
    ///
    /// For a type that does not implement [`Error`]. Such a type can have its own `From` for `Throwable`, which calls
    /// this. For all others, `From` is there already and gives them [`Kind::Resolver`].
    pub fn of_kind(
        kind: Kind,
        error: impl fmt::Display + Send + Sync + 'static,
        cause: impl Into<Option<Throwable>>,
    ) -> Self {
        Self::own(kind, kind == Kind::Internal, cause.into(), error)
    }

    /// Like [`of_kind`](Self::of_kind), for an error that already names who failed. See
    /// [`is_attributed`](Self::is_attributed).
    pub fn attributed(kind: Kind, error: impl fmt::Display + Send + Sync + 'static, cause: Throwable) -> Self {
        Self::own(kind, true, Some(cause), error)
    }

    fn own(
        kind: Kind,
        is_attributed: bool,
        cause: Option<Throwable>,
        error: impl fmt::Display + Send + Sync + 'static,
    ) -> Self {
        let error = Box::new(Own(error));
        Self(Arc::new(Failure { kind, is_attributed, is_for_clients: true, cause: cause.map(ErrorOf), error }))
    }

    /// Whose failure this is.
    pub fn kind(&self) -> Kind {
        self.0.kind
    }

    /// Whether the error already says where it comes from, so the `handle_*` wrappers leave it as it is. All
    /// [`Kind::Internal`] errors do.
    pub fn is_attributed(&self) -> bool {
        self.0.is_attributed
    }

    /// The failure of CortenQL that led to this one, if there is one.
    pub fn cause(&self) -> Option<&Throwable> {
        self.0.cause.as_ref().map(|cause| &cause.0)
    }

    /// What a client may read of the error: its message, or only that there was one.
    pub fn client_message(&self) -> &dyn fmt::Display {
        if self.0.is_for_clients {
            self.0.error.message()
        } else {
            &"The field could not be loaded."
        }
    }

    /// Whether the message of the error or of one of its causes is not for clients.
    pub fn has_hidden_message(&self) -> bool {
        let mut chain = std::iter::successors(Some(self), |error| error.cause());
        chain.any(|error| !error.0.is_for_clients)
    }

    /// The name of the Rust type of the error, without its module path and type parameters.
    pub fn class_name(&self) -> &'static str {
        self.0.error.class_name()
    }

    /// The error as the type `T`, or `None` if it has another type. Does not look at causes.
    pub fn downcast_ref<T: Any>(&self) -> Option<&T> {
        self.0.error.as_any().downcast_ref()
    }

    /// Whether the error has the type `T`. Does not look at causes.
    pub fn is<T: Any>(&self) -> bool {
        self.downcast_ref::<T>().is_some()
    }

    /// Whether both values are the same error, that is, clones of one `Throwable`.
    pub fn same(&self, other: &Throwable) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

/// The message of the error.
impl std::ops::Deref for Throwable {
    type Target = dyn fmt::Display;
    fn deref(&self) -> &Self::Target {
        self.0.error.message()
    }
}

/// The message of the error, without the name of its type.
impl fmt::Display for Throwable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        (**self).fmt(f)
    }
}

/// The class name and the message, followed by ` caused by ` and each cause in turn.
impl fmt::Debug for Throwable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {self}", self.class_name())?;
        if let Some(cause) = self.cause() {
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

/// This is what makes `?` work on any error. It is also why `Throwable` is not an [`Error`] itself: Rust has a
/// conversion of each type into itself, and this one must not be a second one.
impl<E: Error + Send + Sync + 'static> From<E> for Throwable {
    fn from(error: E) -> Self {
        Self::new(error)
    }
}

/// A [`Throwable`] where Rust wants an [`Error`].
struct ErrorOf(Throwable);
impl fmt::Display for ErrorOf {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.0, f)
    }
}
impl fmt::Debug for ErrorOf {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&self.0, f)
    }
}
impl Error for ErrorOf {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        let Failure { cause, error, .. } = &*self.0 .0;
        cause.as_ref().map(|cause| cause as &(dyn Error + 'static)).or_else(|| error.source())
    }
}
/// For `?` in a function that returns Rust's general error type, such as `main`.
impl From<Throwable> for Box<dyn Error + Send + Sync> {
    fn from(throwable: Throwable) -> Self {
        Box::new(ErrorOf(throwable))
    }
}
impl From<Throwable> for Box<dyn Error> {
    fn from(throwable: Throwable) -> Self {
        Box::new(ErrorOf(throwable))
    }
}

/// Lets errors of the framework become a [`Throwable`] whose message clients may read. These types do not implement
/// [`Error`], because then they would be errors like those of any library.
#[doc(hidden)]
#[macro_export]
macro_rules! errors_for_clients {
    ($($name:ty),* $(,)?) => {
        $(impl From<$name> for $crate::throwable::Throwable {
            fn from(error: $name) -> Self {
                Self::of_kind($crate::throwable::Kind::Resolver, error, None)
            }
        })*
    };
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
impl From<CancellationException> for Throwable {
    fn from(error: CancellationException) -> Self {
        let cause = error.cause.clone();
        Self::of_kind(Kind::Cancelled, error, cause)
    }
}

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
        errors_for_clients!($name);)*
    };
}
jvm_exception! {
    /// An argument or input is invalid.
    IllegalArgumentException,
    /// A value is not in the state that the call needs.
    IllegalStateException,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::exceptions::UsageException;

    #[test]
    fn any_error_becomes_one() {
        let number = |text: &str| -> Result<i32, Throwable> { Ok(text.parse::<i32>()?) };
        let error = number("x").unwrap_err();
        assert_eq!((Kind::Resolver, false), (error.kind(), error.is_attributed()));
        assert!(error.is::<std::num::ParseIntError>());
        assert_eq!("invalid digit found in string", error.to_string());
        assert_eq!("ParseIntError: invalid digit found in string", format!("{error:?}"));

        let usage: Throwable = UsageException::new("misuse", Some(error.clone())).into();
        assert_eq!(Kind::Usage, usage.kind());
        assert!(usage.cause().unwrap().same(&error));
    }

    #[test]
    fn clients_only_read_what_is_for_them() {
        let secret = || Throwable::from(std::io::Error::other("secret"));
        assert_eq!("The field could not be loaded.", secret().client_message().to_string());
        assert_eq!("secret", secret().to_string());
        let own = Throwable::for_clients(std::io::Error::other("sold out"));
        assert_eq!(("sold out", false), (&*own.client_message().to_string(), own.has_hidden_message()));

        // The framework adds a message of its own. The log still has the reason.
        let usage: Throwable = UsageException::new("misuse", Some(secret())).into();
        assert_eq!(("misuse", true), (&*usage.client_message().to_string(), usage.has_hidden_message()));
        assert!(format!("{usage:?}").contains("secret"));
    }

    #[test]
    fn it_becomes_any_error_with_its_sources() {
        let io = std::io::Error::other(MessageException("disk".into()));
        let top: Throwable = UsageException::new("misuse", Some(io.into())).into();
        let main = || -> Result<(), Box<dyn Error>> { Err(top)? };
        let error = main().unwrap_err();
        let chain = std::iter::successors(Some(&*error), |error| (*error).source());
        let texts: Vec<_> = chain.map(|error| error.to_string()).collect();
        assert_eq!(["misuse", "disk"], texts[..2]);
    }
}
