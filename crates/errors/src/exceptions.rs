//! The error types of the framework, and the wrappers that decide who is to blame for a failure.
//!
//! Code at the border between the framework and module code runs inside one of the `handle_*` functions.
//! A failure that is already classified passes through unchanged. Any other failure is wrapped: in a
//! [`FrameworkException`] when framework code ran, or in a [`ResolverException`] when a resolver ran.
//! [`null_on_data_failure`] is for callers that treat a failed field as a missing value.
//
// Ported from core/shared/errors/src/main/kotlin/viaduct/errors/Exceptions.kt
//
// Kotlin `throw` becomes `Err(Throwable)`. Two JVM-only branches have no counterpart:
// * `isJvmSignal` (VirtualMachineError, ThreadDeath, InterruptedException). Their Rust
//   equivalents abort the process or do not exist.
// * `currentCoroutineContext().ensureActive()`. Cancelling a Rust caller drops its
//   future, so code after the await never runs and cannot misattribute the failure.
use std::borrow::Cow;
use std::fmt;
use std::future::Future;
use std::panic::{catch_unwind, AssertUnwindSafe, Location};
use std::pin::pin;
use std::task::Poll;

use serde_json::{Map, Value};

use crate::throwable::{CortenQLException, PanicException, Throwable};

/// The most characters that [`shortened`] keeps.
const LONGEST_VALUE: usize = 200;

/// A value that a client sent, for an error message. The end of a long one is left out.
///
/// Each object of a list can have its own error, so a long value would be in the response thousands of times.
pub fn shortened(value: &str) -> Cow<'_, str> {
    match value.char_indices().nth(LONGEST_VALUE) {
        Some((end, _)) => Cow::Owned(format!("{}...", &value[..end])),
        None => Cow::Borrowed(value),
    }
}

macro_rules! message_and_cause_exception {
    ($(#[$doc:meta])* $name:ident { $($marker:ident),* }) => {
        $(#[$doc])*
        #[derive(Debug, Clone)]
        pub struct $name {
            /// What went wrong.
            pub message: String,
            /// The failure that led to this one, if there is one.
            pub cause: Option<Throwable>,
        }
        impl $name {
            /// Creates the error from its message and an optional cause.
            pub fn new(message: impl Into<String>, cause: Option<Throwable>) -> Self {
                Self { message: message.into(), cause }
            }
        }
        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&self.message)
            }
        }
        impl std::error::Error for $name {}
        impl CortenQLException for $name {
            $(fn $marker(&self) -> bool { true })*
            fn throwable_cause(&self) -> Option<&Throwable> {
                self.cause.as_ref()
            }
        }
    };
}

message_and_cause_exception! {
    /// An error due to framework code that must not be attributed to module code.
    FrameworkException { is_passthrough }
}
message_and_cause_exception! {
    /// An error due to invalid usage of the module API by module code.
    UsageException { is_module_error, is_usage_error }
}

/// A mistake in the engine itself. Neither the client nor a module can do anything about it.
///
/// Its message is always `Internal error`, wherever it goes, so no part of a response can tell a client what is inside
/// of the engine. What went wrong is in the log, with the line of the code. An error reporter can ask for
/// [`detail`](Self::detail).
#[derive(Debug, Clone)]
pub struct InternalError {
    detail: String,
}
impl InternalError {
    /// Logs what went wrong, and gives the error for it. Only for what cannot happen if the engine is right.
    #[track_caller]
    pub fn new(detail: impl Into<String>) -> Self {
        let detail = detail.into();
        log::error!("Internal error at {}: {detail}", Location::caller());
        Self { detail }
    }
    /// What went wrong. Not for clients.
    pub fn detail(&self) -> &str {
        &self.detail
    }
}
impl fmt::Display for InternalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Internal error")
    }
}
impl std::error::Error for InternalError {}
/// It is nobody else's, so it is never attributed to the resolver that ran.
impl CortenQLException for InternalError {
    fn is_passthrough(&self) -> bool {
        true
    }
}

/// Wraps a non-framework failure raised while executing a specific resolver.
#[derive(Debug, Clone)]
pub struct ResolverException {
    /// The failure of the resolver. A `ResolverException` here means that this resolver called another
    /// resolver, which failed.
    pub cause: Throwable,
    /// The resolver that failed, such as `User.fullName`.
    pub resolver: String,
}

impl ResolverException {
    /// Wraps `cause` as a failure of `resolver`.
    pub fn new(cause: Throwable, resolver: impl Into<String>) -> Self {
        Self { cause, resolver: resolver.into() }
    }

    /// The resolvers of the call chain, starting with the outermost.
    pub fn resolvers(&self) -> Vec<String> {
        let chain = std::iter::successors(Some(self), |exception| exception.cause.downcast_ref::<Self>());
        chain.map(|exception| exception.resolver.clone()).collect()
    }
}

/// Shows the cause, with its class name, as the message.
impl fmt::Display for ResolverException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.cause.fmt(f)
    }
}
impl std::error::Error for ResolverException {}
impl CortenQLException for ResolverException {
    fn is_passthrough(&self) -> bool {
        true
    }
    fn is_data_failure(&self) -> bool {
        true
    }
    fn throwable_cause(&self) -> Option<&Throwable> {
        Some(&self.cause)
    }
}

/// One segment of an execution path: a response key or a list index.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PathSegment {
    /// The response key of a field.
    Key(String),
    /// The position in a list.
    Index(usize),
}

/// A GraphQL field error carried by [`ErroneousFieldException`].
#[derive(Debug, Clone, PartialEq)]
pub struct FieldError {
    /// The message of the error, as the response shows it.
    pub message: String,
    /// Path segments leading to the erroneous field, if known.
    pub path: Option<Vec<PathSegment>>,
    /// Additional entries for the `extensions` of the error in the response.
    pub extensions: Map<String, Value>,
}

impl FieldError {
    /// Creates an error with a message, without a path or extensions.
    pub fn new(message: impl Into<String>) -> Self {
        Self { message: message.into(), path: None, extensions: Map::new() }
    }
}

/// Raised when a resolver reads a field that was set to an error state.
/// The field errors must never be dropped by re-wrapping this exception.
#[derive(Debug, Clone, PartialEq)]
pub struct ErroneousFieldException {
    /// The errors of the field that was read. They must reach the response unchanged.
    pub field_errors: Vec<FieldError>,
}
impl ErroneousFieldException {
    /// Creates the error from the errors of the field.
    pub fn new(field_errors: Vec<FieldError>) -> Self {
        Self { field_errors }
    }
}
/// Writes nothing: the error has no message of its own, only its field errors.
impl fmt::Display for ErroneousFieldException {
    fn fmt(&self, _: &mut fmt::Formatter<'_>) -> fmt::Result {
        Ok(())
    }
}
impl std::error::Error for ErroneousFieldException {}
impl CortenQLException for ErroneousFieldException {
    fn is_module_error(&self) -> bool {
        true
    }
    fn is_data_failure(&self) -> bool {
        true
    }
}

/// Leaves a classified error (passthrough or module) as it is, and wraps any other in a [`FrameworkException`]
/// with the message `"{message} ({e})"`.
fn attributed_to_framework(message: &str, e: Throwable) -> Throwable {
    if e.is_passthrough() || e.is_module_error() {
        e
    } else {
        FrameworkException::new(format!("{message} ({e})"), Some(e)).into()
    }
}

/// Wraps entry points into the module API. Any failure is attributed to the
/// framework unless it has already been classified.
///
/// Panics are not caught: upstream catches `Exception` here, not `Error`.
pub fn handle_framework_errors<T>(message: &str, block: impl FnOnce() -> Result<T, Throwable>) -> Result<T, Throwable> {
    block().map_err(|e| attributed_to_framework(message, e))
}

/// Framework attribution for generated accessors, where cancellation must
/// remain cancellation.
pub fn handle_accessor_errors<T>(message: &str, block: impl FnOnce() -> Result<T, Throwable>) -> Result<T, Throwable> {
    handle_framework_errors(message, block).map_err(|e| cancellation_in_passthrough_chain(&e).unwrap_or(e))
}

/// The asynchronous form of [`handle_framework_errors`]: awaits `block` and attributes its failure to the
/// framework unless it is already classified.
pub async fn handle_framework_errors_async<T>(
    message: &str,
    block: impl Future<Output = Result<T, Throwable>>,
) -> Result<T, Throwable> {
    block.await.map_err(|e| attributed_to_framework(message, e))
}

/// Turns data-side failures into `None`. Module bugs, framework bugs and
/// cancellation propagate.
pub fn null_on_data_failure<T>(block: impl FnOnce() -> Result<T, Throwable>) -> Result<Option<T>, Throwable> {
    match block() {
        Ok(value) => Ok(Some(value)),
        Err(e) if e.is_cancellation() || e.is_usage_error() => Err(e),
        Err(e) => match cancellation_in_passthrough_chain(&e) {
            Some(cancellation) => Err(cancellation),
            None if has_data_failure_in_passthrough_chain(&e) => Ok(None),
            None => Err(e),
        },
    }
}

/// The first cancellation in the chain of causes, looking only through passthrough errors.
fn cancellation_in_passthrough_chain(exception: &Throwable) -> Option<Throwable> {
    let mut current = Some(exception);
    while let Some(e) = current {
        if e.is_cancellation() {
            return Some(e.clone());
        }
        if !e.is_passthrough() {
            return None;
        }
        current = e.throwable_cause();
    }
    None
}

/// Whether the chain of causes reaches a data failure or module error through passthrough errors only.
/// A module usage error on the way makes it false: that is a bug, not missing data.
fn has_data_failure_in_passthrough_chain(exception: &Throwable) -> bool {
    let mut current = Some(exception);
    while let Some(e) = current {
        if e.is_usage_error() {
            return false;
        }
        if e.is_data_failure() || e.is_module_error() {
            return true;
        }
        if !e.is_passthrough() {
            return false;
        }
        current = e.throwable_cause();
    }
    false
}

/// Wraps calls into module code: awaits `block`, catches a panic at any poll, and wraps an unclassified
/// failure in a [`ResolverException`] for the resolver `op_name`.
pub async fn handle_module_errors_async<T>(
    op_name: &str,
    block: impl Future<Output = Result<T, Throwable>>,
) -> Result<T, Throwable> {
    result_of_module_call_async(block).await.map_err(|e| attributed_to_module(e, op_name))
}

/// Returns any failure of module code unchanged. A panic becomes a [`PanicException`].
pub async fn result_of_module_call_async<T>(block: impl Future<Output = Result<T, Throwable>>) -> Result<T, Throwable> {
    let mut block = pin!(block);
    std::future::poll_fn(move |cx| {
        // After a panic the future is never polled again, so no broken state is observed.
        match catch_unwind(AssertUnwindSafe(|| block.as_mut().poll(cx))) {
            Ok(poll) => poll,
            Err(payload) => Poll::Ready(Err(PanicException::from_payload(payload))),
        }
    })
    .await
}

/// Leaves a passthrough error as it is, and wraps any other in a [`ResolverException`] for `op_name`.
fn attributed_to_module(e: Throwable, op_name: &str) -> Throwable {
    if e.is_passthrough() {
        e
    } else {
        ResolverException::new(e, op_name).into()
    }
}

/// Like [`handle_module_errors_async`], but module exceptions also stay unwrapped.
pub async fn handle_module_errors_result_async<T>(
    op_name: &str,
    block: impl Future<Output = Result<T, Throwable>>,
) -> Result<T, Throwable> {
    result_of_module_call_async(block).await.map_err(|e| {
        if e.is_module_error() {
            e
        } else {
            attributed_to_module(e, op_name)
        }
    })
}

/// Upstream has no test source set in this module, so these cases are derived
/// from the documented contract of each function.
#[cfg(test)]
mod tests {
    use super::*;
    use crate::throwable::CancellationException;
    use std::task::{Context, Waker};

    fn ready<T>(f: impl Future<Output = T>) -> T {
        match pin!(f).poll(&mut Context::from_waker(Waker::noop())) {
            Poll::Ready(v) => v,
            Poll::Pending => panic!("future was expected to be ready"),
        }
    }
    fn plain() -> Throwable {
        Throwable::message("boom")
    }
    fn usage() -> Throwable {
        UsageException::new("misuse", None).into()
    }

    #[test]
    fn framework_wraps_only_unclassified_failures() {
        let e = handle_framework_errors::<()>("ctx", || Err(plain())).unwrap_err();
        let f = e.downcast_ref::<FrameworkException>().unwrap();
        assert_eq!("ctx (MessageException: boom)", f.message);
        assert!(f.cause.is_some());
        for original in [usage(), e.clone(), ResolverException::new(plain(), "A.b").into()] {
            let out = handle_framework_errors::<()>("x", || Err(original.clone())).unwrap_err();
            assert!(out.same(&original));
        }
    }

    #[test]
    fn accessor_keeps_cancellation() {
        let c: Throwable = CancellationException::new("stop").into();
        let e = handle_accessor_errors::<()>("x", || Err(c.clone())).unwrap_err();
        assert!(e.same(&c));
        let e = handle_framework_errors::<()>("x", || Err(c)).unwrap_err();
        assert!(e.is::<FrameworkException>());
    }

    #[test]
    fn module_failures_and_panics_are_attributed() {
        let e = ready(handle_module_errors_async::<()>("A.b", async { Err(usage()) })).unwrap_err();
        assert_eq!("A.b", e.downcast_ref::<ResolverException>().unwrap().resolver);
        let e = ready(handle_module_errors_async::<()>("A.b", async { panic!("bug") })).unwrap_err();
        let t = e.downcast_ref::<ResolverException>().unwrap();
        assert_eq!("bug", t.cause.downcast_ref::<PanicException>().unwrap().0);
        let framework: Throwable = FrameworkException::new("f", None).into();
        let e = ready(handle_module_errors_async::<()>("A.b", async { Err(framework.clone()) })).unwrap_err();
        assert!(e.same(&framework));
    }

    #[test]
    fn result_variant_leaves_module_exceptions_unwrapped() {
        let original = usage();
        let e = ready(handle_module_errors_result_async::<()>("A.b", async { Err(original.clone()) }));
        assert!(e.unwrap_err().same(&original));
        let e = ready(handle_module_errors_result_async::<()>("A.b", async { Err(plain()) }));
        assert!(e.unwrap_err().is::<ResolverException>());
    }

    #[test]
    fn null_on_data_failure_distinguishes_data_from_bugs() {
        let field: Throwable = ErroneousFieldException::new(vec![FieldError::new("bad")]).into();
        assert_eq!(Ok(None), null_on_data_failure::<()>(|| Err(field.clone())));
        let wrapped: Throwable = FrameworkException::new("w", Some(field)).into();
        assert_eq!(Ok(None), null_on_data_failure::<()>(|| Err(wrapped)));
        assert_eq!(Ok(Some(1)), null_on_data_failure(|| Ok(1)));
        let wrapped_usage: Throwable = FrameworkException::new("w", Some(usage())).into();
        let stop: Throwable = CancellationException::new("stop").into();
        let cancelled: Throwable = FrameworkException::new("w", Some(stop)).into();
        assert!(null_on_data_failure::<()>(|| Err(plain())).is_err());
        assert!(null_on_data_failure::<()>(|| Err(usage())).is_err());
        assert!(null_on_data_failure::<()>(|| Err(wrapped_usage)).is_err());
        assert!(null_on_data_failure::<()>(|| Err(cancelled)).unwrap_err().is_cancellation());
    }

    #[test]
    fn resolver_call_chain_lists_outermost_first() {
        let inner = ResolverException::new(plain(), "User.firstName");
        let outer = ResolverException::new(inner.into(), "User.fullName");
        assert_eq!(["User.fullName", "User.firstName"], outer.resolvers()[..]);
    }

    #[test]
    fn long_values_are_cut_between_characters() {
        let longest = "é".repeat(LONGEST_VALUE);
        assert_eq!(longest, shortened(&longest));
        assert_eq!(format!("{longest}..."), shortened(&format!("{longest}é")));
    }
}
