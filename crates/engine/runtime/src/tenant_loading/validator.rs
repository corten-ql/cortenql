use std::sync::Arc;

use vd_shared_errors::throwable::{IllegalArgumentException, Throwable};

/// Closures implement it, and so do lists, which fail with the first error.
pub trait Validator<T>: Send + Sync {
    fn validate(&self, value: &T) -> Result<(), Throwable>;
}
impl<T, F: Fn(&T) -> Result<(), Throwable> + Send + Sync> Validator<T> for F {
    fn validate(&self, value: &T) -> Result<(), Throwable> {
        self(value)
    }
}
/// Kotlin: `Iterable<Validator<T>>.flatten()`.
impl<T> Validator<T> for Vec<Arc<dyn Validator<T>>> {
    fn validate(&self, value: &T) -> Result<(), Throwable> {
        self.iter().try_for_each(|validator| validator.validate(value))
    }
}

/// Always succeeds.
#[derive(Debug, Clone, Copy, Default)]
pub struct Unvalidated;
impl<T> Validator<T> for Unvalidated {
    fn validate(&self, _: &T) -> Result<(), Throwable> {
        Ok(())
    }
}

/// Always fails.
#[derive(Debug, Clone, Copy, Default)]
pub struct Invalid;
impl<T> Validator<T> for Invalid {
    fn validate(&self, _: &T) -> Result<(), Throwable> {
        Err(IllegalArgumentException("Always invalid".into()).into())
    }
}
