use futures_util::future::{ready, FutureExt};
use serde_json::json;

use crate::api::engine_value::EngineValue;
use crate::api::resolver_metadata::ResolverMetadata;
use crate::api::viaduct_resolver_instrumentation::{
    DefaultResolverInstrumentation, InstrumentExecuteResolverParameters, InstrumentFetchSelectionParameters,
    NoState, ViaductResolverInstrumentation,
};

#[tokio::test]
async fn the_default_changes_nothing() {
    let instrumentation = DefaultResolverInstrumentation;
    let state = instrumentation.create_instrumentation_state();
    assert!((&*state as &dyn std::any::Any).is::<NoState>());

    let metadata = ResolverMetadata::for_mock("TestResolver");
    instrumentation.on_batch_resolver_dispatch(&metadata, 3, Some(&state));
    instrumentation.on_batch_resolver_invocation(&metadata, 2, None);

    let expected = EngineValue::from(json!("test result"));
    let parameters = InstrumentExecuteResolverParameters {
        resolver_metadata: metadata,
        field_coordinate: None,
        execution_path: None,
    };
    let value = expected.clone();
    let resolver = Box::new(move || ready(Ok(value)).boxed());
    let resolver = instrumentation.instrument_resolver_execution(resolver, &parameters, None);
    assert_eq!(Ok(expected.clone()), resolver().await);

    let parameters =
        InstrumentFetchSelectionParameters { selection: "x".into(), parent_type_name: None, result_path: None };
    instrumentation.begin_fetch_selection(&parameters, None)(None);
    let value = expected.clone();
    let fetch = instrumentation.instrument_read_selection(Box::new(move || Ok(value)), &parameters, Some(&state));
    assert_eq!(Ok(expected), fetch());
}
