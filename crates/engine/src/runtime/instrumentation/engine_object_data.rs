//! Object data that reports its reads to the resolver instrumentation.
//!
//! `dispatchers` wraps the required data of resolvers and checkers in [`InstrumentedEngineObjectData`]. Every
//! `get` goes through `instrument_read_selection`, and objects inside the values that are read are wrapped in the
//! same way, so reads at any depth are observed.
use std::any::Any;
use std::sync::Arc;

use cortenql_errors::throwable::Throwable;
use futures_util::future::{ready, BoxFuture, FutureExt};

use crate::api::engine_object_data::{EngineObject, EngineObjectData, GraphQLObjectType, SyncEngineObjectData};
use crate::api::engine_value::EngineValue;
use crate::api::resolver_instrumentation::{InstrumentFetchSelectionParameters, ResolverInstrumentationContext};

/// Observes every read of an object, and of the objects in it.
pub struct InstrumentedEngineObjectData {
    /// The data that is read.
    data: Arc<dyn SyncEngineObjectData>,
    /// The instrumentation that observes the reads, and its state for this call.
    context: ResolverInstrumentationContext,
}

impl InstrumentedEngineObjectData {
    /// Wraps `data` so that its reads are observed. Data that is instrumented already stays as it is.
    pub fn wrap(
        data: Arc<dyn SyncEngineObjectData>,
        context: &ResolverInstrumentationContext,
    ) -> Arc<dyn SyncEngineObjectData> {
        match (&*data as &dyn Any).is::<Self>() {
            true => data,
            false => Arc::new(Self { data, context: context.clone() }),
        }
    }

    /// Runs `read` through `instrument_read_selection`, and wraps the objects in the value that it returns.
    ///
    /// The parameters name the selection and the type of this object, without a result path.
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

    /// The value with every synchronous object in it wrapped, through lists of any depth.
    ///
    /// `None` if there is nothing to wrap, so that lists of scalars are not copied. Objects that cannot be read
    /// synchronously, and ones that are wrapped already, stay as they are.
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
///
/// It lets an `Arc` of `EngineObjectData` be used where `SyncEngineObjectData` is needed. Reading panics if the
/// data is not synchronous, so it must be checked with `as_sync` before wrapping.
pub struct SharedSync(Arc<dyn EngineObjectData>);
impl SharedSync {
    /// `None` if the data can't be read without waiting.
    #[cfg(test)]
    pub fn new(data: Arc<dyn EngineObjectData>) -> Option<Self> {
        data.as_sync().is_some().then(|| Self(data))
    }
    /// The synchronous view of the data. Panics if there is none.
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
