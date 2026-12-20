//! The public API for running a Cortenql service, and the interfaces a service can implement.
//!
//! Left out: `FlagManager`, because this port has one engine and nothing to switch, and the
//! adapters that exist only for Java callers (`executeAsync`, `JavaTenantModuleInjectorFactory`).
pub mod execution_result;
pub mod viaduct;

// What callers of a service use, which the engine defines.
pub use cortenql_engine::api::{
    error_reporter, execution_input, global_id_codec, global_id_codec_default, resolver_error, resolver_error_builder,
    schema_id,
};
