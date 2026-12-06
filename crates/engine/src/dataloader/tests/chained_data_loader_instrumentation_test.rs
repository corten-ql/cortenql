// Ported from core/shared/dataloader/src/test/kotlin/viaduct/dataloader/ChainedDataLoaderInstrumentationTest.kt
use std::any::Any;
use std::sync::{Arc, Mutex};

use futures_util::future::BoxFuture;

use crate::dataloader::chained_data_loader_instrumentation::ChainedDataLoaderInstrumentation;
use crate::dataloader::data_loader_instrumentation::*;

/// Records every call, and checks that it only ever gets its own state back.
pub(crate) struct Recorder {
    pub name: &'static str,
    pub log: Arc<Mutex<Vec<String>>>,
}
impl Recorder {
    fn record(&self, event: &str, state: Option<&BatchState>) {
        if let Some(state) = state {
            assert_eq!(Some(&self.name), state.downcast_ref::<&'static str>());
        }
        self.log.lock().unwrap().push(format!("{} {event}", self.name));
    }
}
impl DataLoaderInstrumentation for Recorder {
    fn on_batch_resolver_dispatch(&self, resolver_type: &str, batch_size: usize) {
        self.record(&format!("dispatch {resolver_type} {batch_size}"), None);
    }
    fn on_batch_resolver_invocation(&self, resolver_type: &str, batch_size: usize) {
        self.record(&format!("invocation {resolver_type} {batch_size}"), None);
    }
    fn create_batch_state(&self) -> BatchState {
        Arc::new(self.name)
    }
    fn begin_load(
        &self,
        _key: &(dyn Any + Send + Sync),
        _key_context: Option<&KeyContext>,
        batch_state: &BatchState,
    ) -> OnCompleteLoad {
        self.record("begin", Some(batch_state));
        let this = Recorder { name: self.name, log: self.log.clone() };
        Box::new(move |result, state| {
            let outcome = match result {
                Ok(Some(_)) => "value",
                Ok(None) => "null",
                Err(_) => "error",
            };
            this.record(&format!("complete {outcome}"), Some(state));
        })
    }
    fn on_add_batch_entry(
        &self,
        _key: &(dyn Any + Send + Sync),
        _key_context: Option<&KeyContext>,
        batch_state: &BatchState,
    ) {
        self.record("add", Some(batch_state));
    }
    fn instrument_batch_load<'a>(
        &'a self,
        load: BoxFuture<'a, ()>,
        batch_state: &'a BatchState,
    ) -> BoxFuture<'a, ()> {
        Box::pin(async move {
            self.record("load", Some(batch_state));
            load.await;
        })
    }
}

#[tokio::test]
async fn every_hook_reaches_each_instrumentation_once_with_its_own_state() {
    let log = Arc::new(Mutex::new(Vec::new()));
    let recorder = |name| Arc::new(Recorder { name, log: log.clone() }) as Arc<_>;
    let chain = ChainedDataLoaderInstrumentation::new(vec![recorder("a"), recorder("b")]);
    let state = chain.create_batch_state();
    chain.on_batch_resolver_dispatch("field", 3);
    chain.on_batch_resolver_invocation("node", 2);
    chain.on_add_batch_entry(&1, None, &state);
    let on_complete = chain.begin_load(&1, None, &state);
    chain.instrument_batch_load(Box::pin(async {}), &state).await;
    on_complete(Ok(None), &state);
    assert_eq!(
        vec![
            "a dispatch field 3",
            "b dispatch field 3",
            "a invocation node 2",
            "b invocation node 2",
            "a add",
            "b add",
            "a begin",
            "b begin",
            "b load",
            "a load",
            "a complete null",
            "b complete null",
        ],
        *log.lock().unwrap()
    );
}
