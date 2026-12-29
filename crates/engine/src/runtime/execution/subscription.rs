//! What makes an execution one of a subscription.
//!
//! A subscription is executed once to start it, and then once for each event, always as a request of its own with
//! new data loaders. All of them execute the same operation, and differ in where the value of the subscription field
//! comes from: [`SubscriptionStep`] says it, and `data_fetcher::start_fetch` acts on it.
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::{Arc, Mutex, PoisonError};

use cortenql_errors::error::Error;

use crate::api::engine_value::EngineValue;
use crate::api::event_source::{EventSource, Events};
use crate::runtime::value::{Outcome, Value};

/// What one execution of a subscription does.
pub enum SubscriptionStep {
    /// Calls the resolver of the field and keeps its events. The access check of the field and the arguments come
    /// first, as for any field, so nothing starts if they fail.
    Start(Mutex<Option<Events>>),
    /// Executes the selections of the client on an event.
    Event {
        /// The value of the subscription field, or why there is none.
        event: Result<EngineValue, Error>,
        /// Whether the access check of the field refused the event.
        is_refused: AtomicBool,
    },
}
impl SubscriptionStep {
    pub fn start() -> Arc<Self> {
        Arc::new(Self::Start(Mutex::default()))
    }
    pub fn event(event: Result<EngineValue, Error>) -> Arc<Self> {
        Arc::new(Self::Event { event, is_refused: AtomicBool::new(false) })
    }
    /// Whether the resolver was called and gave its events.
    pub fn has_started(&self) -> bool {
        matches!(self, Self::Start(events) if lock(events).is_some())
    }
    /// The events that the resolver gave, if it did.
    pub fn take_events(&self) -> Option<Events> {
        match self {
            Self::Start(events) => lock(events).take(),
            Self::Event { .. } => None,
        }
    }
    /// Keeps the events that the resolver of the subscription field gives. The value of the field is null, because there
    /// is no event yet.
    pub fn keep_events(self: &Arc<Self>, resolved: Value<EngineValue>) -> Outcome<Value<EngineValue>> {
        let step = self.clone();
        resolved.and_then(move |value| {
            let Some(source) = EventSource::take(&value) else {
                let message = "The resolver of a subscription field has to return its events";
                return Err(Error::message(message));
            };
            if let Self::Start(events) = &*step {
                *lock(events) = Some(source);
            }
            Ok(Value::Ready(EngineValue::Null))
        })
    }
    /// Remembers that the access check of the field refused this step.
    pub fn refuse(&self) {
        if let Self::Event { is_refused, .. } = self {
            is_refused.store(true, SeqCst);
        }
    }
    /// Whether no event may follow: this one is a failure, or the client may not see the field any more.
    pub fn is_last(&self) -> bool {
        matches!(self, Self::Event { event, is_refused } if event.is_err() || is_refused.load(SeqCst))
    }
}

fn lock(events: &Mutex<Option<Events>>) -> std::sync::MutexGuard<'_, Option<Events>> {
    events.lock().unwrap_or_else(PoisonError::into_inner)
}
