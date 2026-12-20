mod connection_test;
mod input_test;
mod json_test;
mod object_test;
mod scalars_test;

use std::sync::{Arc, LazyLock};

use cortenql_engine::api::global_id_codec_default::GlobalIDCodecDefault;
use cortenql_engine::api::JsonMap;
use cortenql_engine::wiring::schema_factory::from_sdl;
use serde_json::{json, Value as JsonValue};

use crate::context::Context;
use crate::Throwable;

/// The type of `Film.notes`.
#[derive(Debug, Clone, PartialEq)]
pub struct Notes(pub Vec<String>);

/// Generated from `starwars.graphqls`.
#[allow(dead_code)]
pub mod starwars {
    include!("../../../codegen/testdata/starwars.rs");
}

fn context_for(sdl: &str) -> Context {
    Context::new(from_sdl(sdl).unwrap(), Arc::new(GlobalIDCodecDefault), None)
}
const SDL: &str = include_str!("../../../codegen/testdata/starwars.graphqls");
fn context() -> Context {
    static CONTEXT: LazyLock<Context> = LazyLock::new(|| context_for(SDL));
    CONTEXT.clone()
}
fn map(value: JsonValue) -> JsonMap {
    serde_json::from_value(value).unwrap()
}

#[track_caller]
fn assert_error<T>(expected: &str, result: Result<T, Throwable>) {
    let error = result.err().expect("should fail").to_string();
    assert!(error.contains(expected), "{error}");
}
/// A mistake of the tenant, and not of the framework.
#[track_caller]
fn assert_usage_error<T>(expected: &str, result: Result<T, Throwable>) {
    let error = result.err().expect("should fail");
    assert!(error.is_tenant_usage(), "{error}");
    assert_error::<T>(expected, Err(error));
}
