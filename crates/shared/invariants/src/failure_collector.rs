// Ported from core/shared/invariants/src/main/kotlin/viaduct/invariants/FailureCollector.kt
use std::any::Any;
use std::collections::HashSet;
use std::fmt;
use std::hash::Hash;

use vd_shared_errors::throwable::{Throwable, ViaductException};

use crate::describe::{join, Describe, Emptiable};
use crate::message_format::MessageSpec;

/// Collects failed checks instead of stopping at the first one. Every check returns
/// whether it passed.
#[derive(Debug, Default)]
pub struct FailureCollector {
    context: Vec<String>,
    failures: Vec<Failure>,
}

impl FailureCollector {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn to_multiline_string(&self, dst: &mut String) {
        for f in &self.failures {
            f.to_multiline_string(dst);
        }
    }

    /// Kotlin: the `isEmpty` property. Named apart from the [`Self::is_empty`] check.
    pub fn has_no_failures(&self) -> bool {
        self.failures.is_empty()
    }

    /// Panics with every failure joined by `separator`, upstream's `AssertionError`.
    #[track_caller]
    pub fn assert_empty(&self, separator: &str) {
        if !self.has_no_failures() {
            let all: Vec<String> = self.failures.iter().map(ToString::to_string).collect();
            panic!("{}", all.join(separator));
        }
    }

    #[track_caller]
    pub fn assert_empty_multiline(&self, message: &str) {
        if !self.has_no_failures() {
            let mut result = message.to_owned();
            self.to_multiline_string(&mut result);
            panic!("{result}");
        }
    }

    pub fn to_list_of_errors(&self) -> Vec<String> {
        self.failures
            .iter()
            .map(|f| {
                let mut s = String::new();
                f.to_multiline_string(&mut s);
                s
            })
            .collect()
    }

    pub fn size(&self) -> usize {
        self.failures.len()
    }

    pub fn iter(&self) -> std::slice::Iter<'_, Failure> {
        self.failures.iter()
    }

    pub fn push_context(&mut self, more_context: impl Into<String>) {
        self.context.push(more_context.into());
    }

    pub fn pop_context(&mut self) {
        self.context.pop().expect("No context to pop.");
    }

    pub fn with_context(&mut self, more_context: impl Into<String>, body: impl FnOnce(&mut Self)) {
        self.push_context(more_context);
        body(self);
        self.pop_context();
    }

    pub fn add_failure(&mut self, details: Option<String>, message: impl MessageSpec) {
        self.failures.push(Failure::new(self.context.join("."), message.render(), details));
    }

    /// The cause chain stands in for the JVM stack trace.
    pub fn add_exception_failure(&mut self, e: Option<&Throwable>, message: impl MessageSpec) {
        self.add_failure(Some(e.map(|e| format!("{e:?}")).unwrap_or_default()), message);
    }

    fn check(
        &mut self,
        passed: bool,
        details: impl FnOnce() -> Option<String>,
        message: impl MessageSpec,
    ) -> bool {
        if !passed {
            self.add_failure(details(), message);
        }
        passed
    }

    pub fn is_true(&mut self, actual: bool, message: impl MessageSpec) -> bool {
        self.check(actual, || None, message)
    }

    pub fn is_false(&mut self, actual: bool, message: impl MessageSpec) -> bool {
        self.check(!actual, || None, message)
    }

    pub fn is_null<T: Describe>(&mut self, actual: Option<&T>, message: impl MessageSpec) -> bool {
        let details = || Some(format!("{} was not null", actual.describe()));
        self.check(actual.is_null(), details, message)
    }

    pub fn is_not_null<T: Describe>(
        &mut self,
        actual: Option<&T>,
        message: impl MessageSpec,
    ) -> bool {
        self.check(!actual.is_null(), || Some("Actual was null".to_owned()), message)
    }

    /// Referential equality of two borrowed values.
    pub fn is_same_instance_as<T: Describe + ?Sized>(
        &mut self,
        expected: &T,
        actual: &T,
        message: impl MessageSpec,
    ) -> bool {
        let details = || {
            let (e, a) = (expected.describe(), actual.describe());
            Some(format!("{e} (expected) is not same instance as {a} (actual)"))
        };
        self.check(std::ptr::addr_eq(expected, actual), details, message)
    }

    pub fn is_not_same_instance_as<T: Describe>(
        &mut self,
        expected: Option<&T>,
        actual: Option<&T>,
        message: impl MessageSpec,
    ) -> bool {
        let same = match (expected, actual) {
            (None, None) => true,
            (Some(e), Some(a)) => std::ptr::eq(e, a),
            _ => false,
        };
        let details =
            || Some(format!("Expected and actual are same instance ({})", actual.describe()));
        self.check(!same, details, message)
    }

    pub fn is_equal_to<T: Describe + PartialEq>(
        &mut self,
        expected: T,
        actual: T,
        message: impl MessageSpec,
    ) -> bool {
        let details = || {
            let (e, a) = (expected.describe(), actual.describe());
            Some(if actual.is_null() {
                format!("actual was null and expected was {e}")
            } else if expected.is_null() {
                format!("expected was null and actual was {a}")
            } else {
                format!("{e} (expected) is not equal to {a} (actual)")
            })
        };
        self.check(expected == actual, details, message)
    }

    pub fn is_not_equal_to<T: Describe + PartialEq>(
        &mut self,
        expected: T,
        actual: T,
        message: impl MessageSpec,
    ) -> bool {
        let details = || {
            Some(if actual.is_null() && expected.is_null() {
                "actual and expected were both null".to_owned()
            } else {
                format!("Expected and actual are the same ({})", actual.describe())
            })
        };
        self.check(expected != actual, details, message)
    }

    pub fn is_empty(&mut self, actual: &(impl Emptiable + ?Sized), message: impl MessageSpec) -> bool {
        let details = || Some(format!("{} is not empty", actual.describe_contents()));
        self.check(actual.has_no_elements(), details, message)
    }

    pub fn is_not_empty(
        &mut self,
        actual: &(impl Emptiable + ?Sized),
        message: impl MessageSpec,
    ) -> bool {
        let details = || Some(format!("{} is empty", actual.describe_contents()));
        self.check(!actual.has_no_elements(), details, message)
    }

    pub fn contains<T: Describe + PartialEq>(
        &mut self,
        expected: &T,
        actual: &[T],
        message: impl MessageSpec,
    ) -> bool {
        let details =
            || Some(format!("{} does not contains {}", actual.describe(), expected.describe()));
        self.check(actual.contains(expected), details, message)
    }

    pub fn contained_by<T: Describe + PartialEq>(
        &mut self,
        expected: &[T],
        actual: &T,
        message: impl MessageSpec,
    ) -> bool {
        let details =
            || Some(format!("{} is not contained by {}", actual.describe(), expected.describe()));
        self.check(expected.contains(actual), details, message)
    }

    pub fn is_in_order<T: Describe + PartialOrd>(
        &mut self,
        actual: &[T],
        message: impl MessageSpec,
    ) -> bool {
        let bad = actual.windows(2).find(|w| w[0] > w[1]);
        let details =
            || bad.map(|w| format!("{} is not less than {}", w[0].describe(), w[1].describe()));
        self.check(bad.is_none(), details, message)
    }

    pub fn contains_no_duplicates<T: Describe + Eq + Hash>(
        &mut self,
        actual: &[T],
        message: impl MessageSpec,
    ) -> bool {
        let mut found = HashSet::new();
        let dups: Vec<&T> = actual.iter().filter(|e| !found.insert(*e)).collect();
        let details = || Some(format!("Duplicate elements: {}", join(&dups)));
        self.check(dups.is_empty(), details, message)
    }

    pub fn contains_at_least_elements_in<T: Describe + PartialEq>(
        &mut self,
        expected: &[T],
        actual: &[T],
        message: impl MessageSpec,
    ) -> bool {
        let missing = without(expected, actual);
        let details = || Some(format!("Missing elements: {}", join(&missing)));
        self.check(missing.is_empty(), details, message)
    }

    pub fn contains_at_most_elements_in<T: Describe + PartialEq>(
        &mut self,
        expected: &[T],
        actual: &[T],
        message: impl MessageSpec,
    ) -> bool {
        let extra = without(actual, expected);
        let details = || Some(format!("Extra elements: {}", join(&extra)));
        self.check(extra.is_empty(), details, message)
    }

    /// Equal as multisets. Order is ignored.
    pub fn contains_exactly_elements_in<T: Describe + PartialEq>(
        &mut self,
        expected: &[T],
        actual: &[T],
        message: impl MessageSpec,
    ) -> bool {
        if expected == actual {
            return true;
        }
        if actual.starts_with(expected) {
            let details = format!("Extra elements: {}", join(&actual[expected.len()..]));
            self.add_failure(Some(details), message);
            return false;
        }
        // Upstream reports what is left after the common prefix.
        let prefix = expected.iter().zip(actual).take_while(|(e, a)| e == a).count();
        let (expected, actual) = (&expected[prefix..], &actual[prefix..]);
        let (missing, extra) = (without(expected, actual), without(actual, expected));
        let details = || {
            Some(format!("Missing elements: {}.  Extra elements: {}", join(&missing), join(&extra)))
        };
        self.check(missing.is_empty() && extra.is_empty(), details, message)
    }

    /// Checks that `body` fails with an exception of type `T`.
    pub fn does_throw<T: ViaductException>(
        &mut self,
        message: impl MessageSpec,
        body: impl FnOnce() -> Result<(), Throwable>,
    ) -> bool {
        self.check_thrown::<T>(body(), message)
    }

    pub(crate) fn check_thrown<T: ViaductException>(
        &mut self,
        outcome: Result<(), Throwable>,
        message: impl MessageSpec,
    ) -> bool {
        let expected = std::any::type_name::<T>();
        let details = match outcome {
            Err(t) if t.is::<T>() => return true,
            Ok(()) => {
                format!("Expected exception of type {expected} but no exception was thrown.")
            }
            Err(t) => {
                format!("Expected exception of type {expected} but got {}.", t.class_name())
            }
        };
        self.add_failure(Some(details), message);
        false
    }

    pub fn does_not_throw<T>(
        &mut self,
        message: impl MessageSpec,
        body: impl FnOnce() -> Result<T, Throwable>,
    ) -> ContingentResult<T> {
        match body() {
            Ok(value) => ContingentResult(Some(value)),
            Err(e) => {
                self.add_exception_failure(Some(&e), message);
                ContingentResult(None)
            }
        }
    }

    /// Checks the dynamic type of a value. A JVM `null` passes unless the expected
    /// class is primitive. Use an `Option<T>` type parameter for a nullable one.
    pub fn is_instance_of<T: Any>(
        &mut self,
        actual_object: Option<&dyn TypedAny>,
        message: impl MessageSpec,
    ) -> bool {
        let expected = std::any::type_name::<T>();
        let details = match actual_object {
            None if is_primitive::<T>() => format!("Null passed for primitive type {expected}"),
            Some(o) if !o.as_any().is::<T>() => {
                format!("Expected instance of {expected} but got {}", o.type_name())
            }
            _ => return true,
        };
        self.add_failure(Some(details), message);
        false
    }
}

impl<'a> IntoIterator for &'a FailureCollector {
    type Item = &'a Failure;
    type IntoIter = std::slice::Iter<'a, Failure>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

/// The elements of `from` left after removing one occurrence per element of `remove`.
fn without<'a, T: PartialEq>(from: &'a [T], remove: &[T]) -> Vec<&'a T> {
    let mut left: Vec<&T> = from.iter().collect();
    for r in remove {
        if let Some(i) = left.iter().position(|l| *l == r) {
            left.remove(i);
        }
    }
    left
}

fn is_primitive<T: Any>() -> bool {
    use std::any::TypeId;
    let t = TypeId::of::<T>();
    [
        TypeId::of::<bool>(),
        TypeId::of::<i8>(),
        TypeId::of::<char>(),
        TypeId::of::<f64>(),
        TypeId::of::<f32>(),
        TypeId::of::<i32>(),
        TypeId::of::<i64>(),
        TypeId::of::<i16>(),
    ]
    .contains(&t)
}

/// `Any` that can also name its type.
pub trait TypedAny {
    fn as_any(&self) -> &dyn Any;
    fn type_name(&self) -> &'static str;
}
impl<T: Any> TypedAny for T {
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn type_name(&self) -> &'static str {
        std::any::type_name::<T>()
    }
}

/// The value of a body that may have failed.
pub struct ContingentResult<T>(Option<T>);
impl<T> ContingentResult<T> {
    pub fn if_no_throw(self, body: impl FnOnce(T)) {
        if let Some(value) = self.0 {
            body(value);
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Failure {
    pub context: String,
    pub message: String,
    pub details: Option<String>,
}

impl Failure {
    pub(crate) fn new(
        context: impl Into<String>,
        message: impl Into<String>,
        details: Option<String>,
    ) -> Self {
        Self { context: context.into(), message: message.into(), details }
    }

    /// The message up to its first colon.
    pub fn label(&self) -> &str {
        self.message.split(':').next().unwrap_or_default()
    }

    pub fn to_multiline_string(&self, dst: &mut String) {
        dst.push_str(&self.message);
        if !self.context.is_empty() {
            dst.push_str("\n    Context: ");
            dst.push_str(&self.context);
        }
        if let Some(details) = &self.details {
            dst.push_str("\n    ");
            dst.push_str(&details.replace(".  Extra", "\nExtra").replace('\n', "\n    "));
        }
        dst.push('\n');
    }
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if !self.context.is_empty() {
            write!(f, "{}: ", self.context)?;
        }
        f.write_str(&self.message)?;
        match &self.details {
            Some(details) => write!(f, " ({details})"),
            None => Ok(()),
        }
    }
}
impl Describe for Failure {
    fn describe(&self) -> String {
        self.to_string()
    }
}
