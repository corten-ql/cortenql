//! The engine that executes queries.
//!
//! This is being ported from the bottom up. The other files in this folder are drafts that are not
//! compiled yet: selective resolvers, instrumentation and incremental delivery.
pub mod access_check_runner;
pub mod cell;
pub mod chained_instrumentation;
pub mod chained_resolver_instrumentation;
pub mod collect_fields;
pub mod composite_local_context;
pub mod constraints;
pub mod data_fetcher;
pub mod data_fetcher_exception_handler;
pub mod defer;
pub mod dispatcher;
pub mod engine_execution_context;
pub mod error_accumulator;
pub mod exceptions;
pub mod execution;
pub mod execution_group;
pub mod execution_parameters;
pub mod execution_step_info;
pub mod field_completer;
pub mod field_execution_helpers;
pub mod field_predicate;
pub mod field_resolution_result;
pub mod field_resolver;
pub mod incremental_delivery;
pub mod incremental_directive_validation;
pub mod index;
pub mod instrumentation;
pub mod instrumented_dispatchers;
pub mod instrumented_engine_object_data;
pub mod introspection;
pub mod lazy_engine_object_data;
pub mod legacy_input_interceptor;
pub mod loaders;
pub mod mat;
pub mod object_engine_result;
pub mod query_plan;
pub mod request_scope;
pub mod resolver_data_fetcher;
pub mod select;
mod shadow_execution;
pub mod sync_engine_object_data;
pub mod tagged_metric_instrumentation;
pub mod tenant_loading;
pub mod value;
pub mod work_graph;

#[cfg(test)]
mod tests;
