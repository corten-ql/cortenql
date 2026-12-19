//! `@defer` and incremental delivery of results.
//!
//! - `directive_validation` checks the use of `@defer` in a document, after the normal validation.
//! - `defer` has the data model. While fields are collected, each active `@defer` becomes a `DeferUsage`. At a
//!   place in the response a usage gets a `DeliveryGroup`, and an `ExecutionPlan` says which fields of a selection
//!   set belong to the current group and which start new groups.
//! - `delivery` runs what is left after the initial result. Execution hands its deferred `Work` to a `WorkQueue`
//!   (on top of `runtime::work_graph`), which runs the tasks and reports events. The events become
//!   `IncrementalUpdate`s that go through a channel to the stream of the `IncrementalExecutionResult`.
//!
//! A request without active `@defer` never sends anything through the channel and ends with a complete result.
pub(crate) mod defer;
pub(crate) mod delivery;
pub(crate) mod directive_validation;
