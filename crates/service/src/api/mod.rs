//! The public API for running a CortenQL service, and the interfaces a service can implement.
//!
//! Left out: `FlagManager`, because this port has one engine and nothing to switch, and the
//! adapters that exist only for Java callers (`executeAsync`, `JavaTenantModuleInjectorFactory`).
pub mod cortenql_service;
pub mod execution_result;

// What callers of a service use, which the engine defines.
pub use cortenql_engine::api::{
    error_reporter, execution_input, global_id_codec, global_id_codec_default, resolver_error, resolver_error_builder,
    schema_id,
};
