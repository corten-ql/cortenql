//! Results that are either ready or pending, and the jobs that own pending work.
//!
//! `deferred` has the value that arrives later, and `deferred_extensions` the ways to create, transform
//! and combine such values. `job` is the cancellable owner of pending work, and `coroutine_context`
//! finds the owner for the code that is running. The execution in `runtime` is built on these.
pub mod coroutine_context;
pub mod deferred;
pub mod deferred_extensions;
pub mod job;

#[cfg(test)]
mod tests;
