// Ported from ChainedResolverInstrumentationTest.kt
use std::any::Any;
use std::sync::{Arc, Mutex};

use futures_util::future::FutureExt;
use serde_json::json;

use super::execution_test_helpers::error;
use crate::api::resolver_metadata::ResolverMetadata;
use crate::api::viaduct_resolver_instrumentation::{
    FetchSelectionInstrumentation, InstrumentExecuteResolverParameters, InstrumentFetchSelectionParameters,
    InstrumentationState, ResolverFunction, SyncFetchFunction, ViaductResolverInstrumentation,
};
use crate::runtime::instrumentation::chained_resolver::ChainedResolverInstrumentation;

type Events = Arc<Mutex<Vec<String>>>;
type State<'a> = Option<&'a Arc<dyn InstrumentationState>>;

/// Writes down what happens, with the number of the instrumentation.
struct Recording {
    number: usize,
    events: Events,
}
struct Numbered(usize);
impl InstrumentationState for Numbered {}
impl Recording {
    fn record(&self, event: &str, state: State<'_>) {
        // Every instrumentation gets the state that it created.
        let state = (&**state.unwrap() as &dyn Any).downcast_ref::<Numbered>().unwrap();
        assert_eq!(self.number, state.0);
        self.events.lock().unwrap().push(format!("{event} {}", self.number));
    }
}
impl ViaductResolverInstrumentation for Recording {
    fn create_instrumentation_state(&self) -> Arc<dyn InstrumentationState> {
        Arc::new(Numbered(self.number))
    }
    fn on_batch_resolver_dispatch(&self, metadata: &ResolverMetadata, batch_size: usize, state: State<'_>) {
        self.record(&format!("dispatch {} {batch_size}", metadata.name), state);
    }
    fn on_batch_resolver_invocation(&self, metadata: &ResolverMetadata, batch_size: usize, state: State<'_>) {
        self.record(&format!("invocation {} {batch_size}", metadata.name), state);
    }
    fn instrument_resolver_execution<'a>(
        &'a self,
        resolver: ResolverFunction<'a>,
        _: &'a InstrumentExecuteResolverParameters,
        state: State<'a>,
    ) -> ResolverFunction<'a> {
        Box::new(move || {
            self.record("start", state);
            let running = resolver();
            async move {
                let result = running.await;
                self.record("end", state);
                result
            }
            .boxed()
        })
    }
    fn begin_fetch_selection(
        &self,
        parameters: &InstrumentFetchSelectionParameters,
        state: State<'_>,
    ) -> FetchSelectionInstrumentation {
        self.record(&format!("begin {}", parameters.selection), state);
        let (number, events) = (self.number, self.events.clone());
        Box::new(move |failure| {
            let failure = failure.map(|failure| (**failure).to_string());
            events.lock().unwrap().push(format!("finish {failure:?} {number}"));
        })
    }
    fn instrument_read_selection<'a>(
        &'a self,
        fetch: SyncFetchFunction<'a>,
        _: &'a InstrumentFetchSelectionParameters,
        state: State<'a>,
    ) -> SyncFetchFunction<'a> {
        Box::new(move || {
            self.record("read", state);
            fetch()
        })
    }
}

fn chain(numbers: &[usize]) -> (Events, ChainedResolverInstrumentation) {
    let events = Events::default();
    let recording = |number: &usize| -> Arc<dyn ViaductResolverInstrumentation> {
        Arc::new(Recording { number: *number, events: events.clone() })
    };
    let instrumentations = numbers.iter().map(recording).collect();
    (events, ChainedResolverInstrumentation { instrumentations })
}
fn take(events: &Events) -> Vec<String> {
    std::mem::take(&mut *events.lock().unwrap())
}

#[tokio::test]
async fn every_instrumentation_is_called_with_its_own_state() {
    let (events, chain) = chain(&[1, 2]);
    let state = chain.create_instrumentation_state();
    let state = Some(&state);
    let metadata = ResolverMetadata::for_mock("Batch");
    chain.on_batch_resolver_dispatch(&metadata, 3, state);
    chain.on_batch_resolver_invocation(&metadata, 2, state);
    assert_eq!(
        ["dispatch Batch 3 1", "dispatch Batch 3 2", "invocation Batch 2 1", "invocation Batch 2 2"],
        take(&events)[..]
    );

    let parameters = InstrumentExecuteResolverParameters {
        resolver_metadata: metadata,
        field_coordinate: None,
        execution_path: None,
    };
    let resolver: ResolverFunction = Box::new(|| async { Ok(json!("result").into()) }.boxed());
    let result = chain.instrument_resolver_execution(resolver, &parameters, state)().await;
    assert_eq!(json!("result"), result.unwrap().to_json().unwrap());
    assert_eq!(["start 1", "start 2", "end 2", "end 1"], take(&events)[..]);

    let parameters =
        InstrumentFetchSelectionParameters { selection: "x".into(), parent_type_name: None, result_path: None };
    chain.begin_fetch_selection(&parameters, state)(None);
    assert_eq!(["begin x 1", "begin x 2", "finish None 2", "finish None 1"], take(&events)[..]);
    chain.begin_fetch_selection(&parameters, state)(Some(&error("no")));
    assert_eq!([r#"finish Some("no") 2"#, r#"finish Some("no") 1"#], take(&events)[2..]);

    let read = chain.instrument_read_selection(Box::new(|| Ok(json!(1).into())), &parameters, state)();
    assert_eq!(json!(1), read.unwrap().to_json().unwrap());
    assert_eq!(["read 1", "read 2"], take(&events)[..]);
}

#[test]
fn chains_can_be_nested() {
    let (inner_events, inner) = chain(&[1, 2]);
    let (outer_events, mut outer) = chain(&[3]);
    outer.instrumentations.push(Arc::new(inner));
    let state = outer.create_instrumentation_state();
    outer.on_batch_resolver_dispatch(&ResolverMetadata::for_mock("Batch"), 1, Some(&state));
    assert_eq!((1, 2), (take(&outer_events).len(), take(&inner_events).len()));
}
