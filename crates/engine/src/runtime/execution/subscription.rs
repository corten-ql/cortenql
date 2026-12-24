//! What makes an execution one of a subscription.
//!
//! A subscription is executed once to start it, and then once for each event, always as a request of its own with
//! new data loaders. All of them execute the same operation, and differ in where the value of the subscription field
//! comes from: [`SubscriptionStep`] says it, and [`StartFetcher`] and [`EventFetcher`] act on it.
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::{Arc, Mutex, PoisonError};

use cortenql_errors::throwable::{IllegalStateException, Throwable};

use crate::api::engine_value::EngineValue;
use crate::api::event_source::{EventSource, Events};
use crate::runtime::resolvers::data_fetcher::{DataFetcher, DataFetchingEnvironment};
use crate::runtime::value::{Outcome, Value};

/// What one execution of a subscription does.
pub enum SubscriptionStep {
    /// Calls the resolver of the field and keeps its events. The access check of the field and the arguments come
    /// first, as for any field, so nothing starts if they fail.
    Start(Mutex<Option<Events>>),
    /// Executes the selections of the client on an event.
    Event {
        /// The value of the subscription field, or why there is none.
        event: Result<EngineValue, Throwable>,
        /// Whether the access check of the field refused the event.
        is_refused: AtomicBool,
    },
}
impl SubscriptionStep {
    pub fn start() -> Arc<Self> {
        Arc::new(Self::Start(Mutex::default()))
    }
    pub fn event(event: Result<EngineValue, Throwable>) -> Arc<Self> {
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

/// Calls the resolver of the subscription field with the fetcher `resolver`, and keeps the events in the step. The
/// value of the field is null, because there is no event yet.
pub struct StartFetcher {
    pub resolver: Arc<dyn DataFetcher>,
    pub step: Arc<SubscriptionStep>,
}
impl DataFetcher for StartFetcher {
    fn get(&self, environment: &Arc<DataFetchingEnvironment>) -> Outcome<Value<EngineValue>> {
        let step = self.step.clone();
        self.resolver.get(environment)?.and_then(move |value| {
            let Some(source) = EventSource::take(&value) else {
                let message = "The resolver of a subscription field has to return its events";
                return Err(IllegalStateException(message.into()).into());
            };
            if let SubscriptionStep::Start(events) = &*step {
                *lock(events) = Some(source);
            }
            Ok(Value::Ready(EngineValue::Null))
        })
    }
}

/// Gives the event as the value of the subscription field. Its failure is that of the field.
pub struct EventFetcher(pub Result<EngineValue, Throwable>);
impl DataFetcher for EventFetcher {
    fn get(&self, _: &Arc<DataFetchingEnvironment>) -> Outcome<Value<EngineValue>> {
        Ok(Value::from_outcome(self.0.clone()))
    }
}
