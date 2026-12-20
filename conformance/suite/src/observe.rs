//! What the resolvers of a case saw.
use std::sync::{Arc, Mutex};

use cortenql_conformance_model::case::JsonMap;
use cortenql_conformance_model::normalize::Event;
use cortenql_engine::api::engine_execution_context::EngineExecutionContext;

/// Records when resolvers start and end, with the arguments that the engine gave them.
#[derive(Debug, Clone, Default)]
pub struct Journal(Arc<Mutex<Vec<Event>>>);
impl Journal {
    /// Records the start of a call. Its end is recorded when the result is dropped, so also if the engine drops
    /// the call before it is done.
    pub fn start(&self, coordinate: &str, arguments: &JsonMap) -> Running {
        let mut events = self.0.lock().expect("nothing panics while it has the lock");
        let call = events.len();
        events.push(Event::Start { call, coordinate: coordinate.to_owned(), arguments: arguments.clone() });
        Running { journal: self.clone(), call }
    }
    /// The one of the request that the context belongs to.
    pub fn of(context: &Arc<dyn EngineExecutionContext>) -> &Self {
        let context = context.request_context().expect("every request has a journal");
        context.downcast_ref().expect("the context of a request is its journal")
    }
    /// Whether something of the request still has the journal. Its objects and contexts do.
    pub fn is_used(&self) -> bool {
        Arc::strong_count(&self.0) > 1
    }
    /// All events so far.
    pub fn events(&self) -> Vec<Event> {
        self.0.lock().expect("nothing panics while it has the lock").clone()
    }
}
/// A call that has not ended.
pub struct Running {
    journal: Journal,
    call: usize,
}
impl Drop for Running {
    fn drop(&mut self) {
        if let Ok(mut events) = self.journal.0.lock() {
            events.push(Event::End { call: self.call });
        }
    }
}
