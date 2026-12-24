use futures_util::future::{ready, FutureExt};
use serde_json::json;

use crate::api::engine_value::EngineValue;
use crate::api::resolver_instrumentation::{
    CortenQLResolverInstrumentation, DefaultResolverInstrumentation, InstrumentExecuteResolverParameters,
};
use crate::api::resolver_metadata::ResolverMetadata;

#[tokio::test]
async fn the_default_changes_nothing() {
    let instrumentation = DefaultResolverInstrumentation;
    let expected = EngineValue::from(json!("test result"));
    let parameters = InstrumentExecuteResolverParameters {
        resolver_metadata: ResolverMetadata::for_mock("TestResolver"),
        field_coordinate: None,
        execution_path: None,
    };
    let value = expected.clone();
    let resolver = Box::new(move || ready(Ok(value)).boxed());
    let resolver = instrumentation.instrument_resolver_execution(resolver, &parameters);
    assert_eq!(Ok(expected), resolver().await);
}
