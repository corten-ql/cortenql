//! The public API for running a Viaduct service, and the interfaces a service can implement.
//!
//! Left out: `FlagManager`, because this port has one engine and nothing to switch, and the
//! adapters that exist only for Java callers (`executeAsync`, `JavaTenantModuleInjectorFactory`).
pub mod code_injector;
pub mod error_builder;
pub mod error_reporter;
pub mod execution_input;
pub mod execution_result;
pub mod global_id_codec;
pub mod global_id_codec_default;
pub mod graph_ql_error;
pub mod input_stream_source;
pub mod resolver_error_builder;
pub mod schema_id;
pub mod tenant_module_injector_factory;
pub mod viaduct;

#[cfg(test)]
mod tests;
