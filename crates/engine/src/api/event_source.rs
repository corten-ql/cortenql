//! How the resolver of a subscription field hands its events to the engine.
use std::sync::{Arc, Mutex, PoisonError};

use cortenql_errors::error::Error;
use futures_util::stream::BoxStream;

use crate::api::engine_value::EngineValue;

/// The events of a subscription: a value of its field for each event, or a failure, which is the last one.
///
/// The engine asks for the next event when the client took the result of the one before it. It drops the stream when
/// the client leaves.
pub type Events = BoxStream<'static, Result<EngineValue, Error>>;

/// What the resolver of a subscription field returns to the engine, as an opaque value. The engine takes the events
/// out of it once.
pub struct EventSource {
    events: Mutex<Option<Events>>,
}
impl EventSource {
    /// The value for the engine.
    pub fn value(events: Events) -> EngineValue {
        EngineValue::Opaque(Arc::new(Self { events: Mutex::new(Some(events)) }))
    }
    /// The events in a value that a resolver returned. `None` if it is another value, or if they were taken before.
    pub(crate) fn take(value: &EngineValue) -> Option<Events> {
        let EngineValue::Opaque(value) = value else { return None };
        let source: &Self = value.downcast_ref()?;
        source.events.lock().unwrap_or_else(PoisonError::into_inner).take()
    }
}
