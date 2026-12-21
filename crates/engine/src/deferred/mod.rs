//! Results that are either ready or pending, and the jobs that own pending work.
//!
//! `deferred` has the value that arrives later, and `deferred_extensions` the ways to create, transform
//! and combine such values. `job` is the cancellable owner of pending work. The execution in `runtime` is built on these.
pub mod deferred;
pub mod deferred_extensions;
pub mod job;

#[cfg(test)]
mod tests;
