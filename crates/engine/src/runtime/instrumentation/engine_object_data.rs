use std::any::Any;
use std::sync::Arc;

use futures_util::future::{ready, BoxFuture, FutureExt};
use viaduct_errors::throwable::Throwable;

use crate::api::engine_object_data::{EngineObject, EngineObjectData, GraphQLObjectType, SyncEngineObjectData};
use crate::api::engine_value::EngineValue;
use crate::api::viaduct_resolver_instrumentation::{
    InstrumentFetchSelectionParameters, ResolverInstrumentationContext,
};

/// Observes every read of an object, and of the objects in it.
pub struct InstrumentedEngineObjectData {
    data: Arc<dyn SyncEngineObjectData>,
    context: ResolverInstrumentationContext,
}

impl InstrumentedEngineObjectData {
    /// Data that is instrumented already stays as it is.
    pub fn wrap(
        data: Arc<dyn SyncEngineObjectData>,
        context: &ResolverInstrumentationContext,
    ) -> Arc<dyn SyncEngineObjectData> {
        match (&*data as &dyn Any).is::<Self>() {
            true => data,
            false => Arc::new(Self { data, context: context.clone() }),
        }
    }

    fn read(
        &self,
        selection: &str,
        read: impl FnOnce() -> Result<EngineValue, Throwable>,
    ) -> Result<EngineValue, Throwable> {
        let parameters = InstrumentFetchSelectionParameters {
            selection: selection.to_owned(),
            parent_type_name: Some(self.object_type().name.to_string()),
            result_path: None,
        };
        let ResolverInstrumentationContext { instrumentation, state } = &self.context;
        let value = instrumentation.instrument_read_selection(Box::new(read), &parameters, Some(state))()?;
        Ok(self.wrap_nested(&value).unwrap_or(value))
    }

    /// `None` if there is nothing to wrap, so that lists of scalars are not copied.
    fn wrap_nested(&self, value: &EngineValue) -> Option<EngineValue> {
        match value {
            EngineValue::Object(data) if data.as_sync().is_some() && !(&**data as &dyn Any).is::<Self>() => {
                let data = Arc::new(SharedSync(data.clone()));
                Some(EngineValue::Object(Arc::new(Self { data, context: self.context.clone() })))
            }
            EngineValue::List(items) => {
                let (first, wrapped) =
                    items.iter().enumerate().find_map(|(index, item)| Some((index, self.wrap_nested(item)?)))?;
                let mut copy = items[..first].to_vec();
                copy.push(wrapped);
                copy.extend(items[first + 1..].iter().map(|item| self.wrap_nested(item).unwrap_or(item.clone())));
                Some(copy.into())
            }
            _ => None,
        }
    }
}

impl EngineObject for InstrumentedEngineObjectData {
    fn object_type(&self) -> &GraphQLObjectType {
        self.data.object_type()
    }
}
impl EngineObjectData for InstrumentedEngineObjectData {
    fn fetch<'a>(&'a self, selection: &'a str) -> BoxFuture<'a, Result<EngineValue, Throwable>> {
        ready(self.get(selection)).boxed()
    }
    fn fetch_or_null<'a>(&'a self, selection: &'a str) -> BoxFuture<'a, Result<EngineValue, Throwable>> {
        ready(self.get_or_null(selection)).boxed()
    }
    fn fetch_selections(&self) -> BoxFuture<'_, Result<Vec<String>, Throwable>> {
        ready(self.get_selections()).boxed()
    }
    fn as_sync(&self) -> Option<&dyn SyncEngineObjectData> {
        Some(self)
    }
}
impl SyncEngineObjectData for InstrumentedEngineObjectData {
    fn get(&self, selection: &str) -> Result<EngineValue, Throwable> {
        self.read(selection, || self.data.get(selection))
    }
    fn get_or_null(&self, selection: &str) -> Result<EngineValue, Throwable> {
        self.read(selection, || self.data.get_or_null(selection))
    }
    fn is_present(&self, selection: &str) -> bool {
        self.data.is_present(selection)
    }
    fn get_selections(&self) -> Result<Vec<String>, Throwable> {
        self.data.get_selections()
    }
}

/// Data that is known to be synchronous, although its type does not say so.
pub struct SharedSync(Arc<dyn EngineObjectData>);
impl SharedSync {
    /// `None` if the data can't be read without waiting.
    #[cfg(test)]
    pub fn new(data: Arc<dyn EngineObjectData>) -> Option<Self> {
        data.as_sync().is_some().then(|| Self(data))
    }
    fn sync(&self) -> &dyn SyncEngineObjectData {
        self.0.as_sync().expect("checked before wrapping")
    }
}
impl EngineObject for SharedSync {
    fn object_type(&self) -> &GraphQLObjectType {
        self.0.object_type()
    }
}
impl EngineObjectData for SharedSync {
    fn fetch<'a>(&'a self, selection: &'a str) -> BoxFuture<'a, Result<EngineValue, Throwable>> {
        self.0.fetch(selection)
    }
    fn fetch_or_null<'a>(&'a self, selection: &'a str) -> BoxFuture<'a, Result<EngineValue, Throwable>> {
        self.0.fetch_or_null(selection)
    }
    fn fetch_selections(&self) -> BoxFuture<'_, Result<Vec<String>, Throwable>> {
        self.0.fetch_selections()
    }
    fn as_sync(&self) -> Option<&dyn SyncEngineObjectData> {
        Some(self)
    }
}
impl SyncEngineObjectData for SharedSync {
    fn get(&self, selection: &str) -> Result<EngineValue, Throwable> {
        self.sync().get(selection)
    }
    fn get_or_null(&self, selection: &str) -> Result<EngineValue, Throwable> {
        self.sync().get_or_null(selection)
    }
    fn is_present(&self, selection: &str) -> bool {
        self.sync().is_present(selection)
    }
    fn get_selections(&self) -> Result<Vec<String>, Throwable> {
        self.sync().get_selections()
    }
}
