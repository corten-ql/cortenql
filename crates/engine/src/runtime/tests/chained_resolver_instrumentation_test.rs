// Ported from ChainedResolverInstrumentationTest.kt
use std::any::Any;
use std::sync::{Arc, Mutex};

use futures_util::future::FutureExt;
use serde_json::json;

use crate::api::resolver_instrumentation::{
    CortenQLResolverInstrumentation, InstrumentExecuteResolverParameters, InstrumentationState, ResolverFunction,
};
use crate::api::resolver_metadata::ResolverMetadata;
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
impl CortenQLResolverInstrumentation for Recording {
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
}

fn chain(numbers: &[usize]) -> (Events, ChainedResolverInstrumentation) {
    let events = Events::default();
    let recording = |number: &usize| -> Arc<dyn CortenQLResolverInstrumentation> {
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
