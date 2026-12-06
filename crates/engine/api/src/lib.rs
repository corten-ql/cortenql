//! The contracts between the engine, the tenant APIs that run on it and the service around it.
//!
//! Left out because only Airbnb's own installation uses them: `EngineGraphQLJavaCompat`,
//! `CoroutineInterop` and `DerivedFieldQueryMetadata`.
//!
//! Still missing: the execution instrumentation (`IViaductInstrumentation`, its adapter and chains,
//! and shadow field execution). Its parameters are the runtime's execution types, so it is ported
//! together with those.
pub mod batch_execution_context;
pub mod caller;
pub mod checker_executor;
pub mod checker_metadata;
pub mod checker_result;
pub mod code_injector;
pub mod coordinate;
pub mod document_parser;
pub mod engine;
pub mod engine_data_reader;
pub mod engine_execution_context;
pub mod engine_object_data;
pub mod engine_schema;
pub mod engine_selection_set;
pub mod engine_value;
pub mod error_builder;
pub mod error_reporter;
pub mod exceptions;
pub mod execution_attribution;
pub mod execution_input;
pub mod execution_result;
pub mod executor_factory;
pub mod field_resolver_executor;
pub mod field_selectivity_provider;
pub mod fragment;
pub mod global_id_codec;
pub mod global_id_codec_default;
pub mod graph_ql_error;
pub mod input_stream_source;
mod input_value_reader;
pub mod materialized_field_value_reader;
pub mod module_config_source;
pub mod node_resolver_executor;
pub mod options;
mod print;
pub mod proxy_resolver_factory;
pub mod query_plan_execution_condition;
pub mod required_selection_set;
pub mod required_selection_set_support;
pub mod resolution_policy;
pub mod resolved_engine_object_data;
pub mod resolver_error;
pub mod resolver_error_builder;
pub mod resolver_metadata;
pub mod result_path;
pub mod schema_id;
pub mod selection_set_variable;
pub mod selections_parser;
pub mod shadow_field_execution;
pub mod tenant_module_injector_factory;
pub mod variable_definitions;
pub mod variables_resolver;
pub mod viaduct_data_fetching_environment;
pub mod viaduct_resolver_instrumentation;
pub mod viaduct_tenant_name_context;

#[cfg(test)]
mod tests;

/// Values by name, such as arguments, variables and completed objects.
pub type JsonMap = serde_json::Map<String, serde_json::Value>;

/// What the engine needs to execute an operation. Upstream declares an equivalent class here.
pub use crate::execution_input::ExecutionInput;
