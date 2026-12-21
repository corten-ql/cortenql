use std::any::Any;
use std::sync::{Arc, Mutex};

use futures_util::future::BoxFuture;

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
    fn instrument_batch_load<'a>(&'a self, load: BoxFuture<'a, ()>, batch_state: &'a BatchState) -> BoxFuture<'a, ()> {
        Box::pin(async move {
            self.record("load", Some(batch_state));
            load.await;
        })
    }
}
