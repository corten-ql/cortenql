//! An object that is a changed copy of another one, for builders that start from an object.
use std::sync::Arc;

use cortenql_engine::api::engine_object_data::{
    EngineObject, EngineObjectData, GraphQLObjectType, SyncEngineObjectData,
};
use cortenql_engine::api::engine_value::EngineValue;
use cortenql_engine::api::JsonMap;
use cortenql_errors::throwable::Throwable;
use futures_util::future::{ready, BoxFuture, FutureExt};

/// An object with some fields replaced. The other fields are only read when they are needed.
pub struct OverlayEngineObjectData {
    overlay: Arc<dyn SyncEngineObjectData>,
    base: Arc<dyn EngineObjectData>,
}
impl OverlayEngineObjectData {
    /// Panics if `base` still has to be resolved.
    pub fn new(overlay: Arc<dyn SyncEngineObjectData>, base: Arc<dyn EngineObjectData>) -> Self {
        assert!(base.as_sync().is_some(), "the base of an overlay must be resolved");
        Self { overlay, base }
    }
    fn base(&self) -> &dyn SyncEngineObjectData {
        self.base.as_sync().expect("checked in `new`")
    }
    /// Where the selection is read from: the overlay if it has the selection, and otherwise the base.
    fn source(&self, selection: &str) -> &dyn SyncEngineObjectData {
        if self.overlay.is_present(selection) {
            &*self.overlay
        } else {
            self.base()
        }
    }
}
impl EngineObject for OverlayEngineObjectData {
    fn object_type(&self) -> &GraphQLObjectType {
        self.base.object_type()
    }
}
impl EngineObjectData for OverlayEngineObjectData {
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
impl SyncEngineObjectData for OverlayEngineObjectData {
    fn get(&self, selection: &str) -> Result<EngineValue, Throwable> {
        self.source(selection).get(selection)
    }
    fn get_or_null(&self, selection: &str) -> Result<EngineValue, Throwable> {
        self.source(selection).get_or_null(selection)
    }
    fn is_present(&self, selection: &str) -> bool {
        self.overlay.is_present(selection) || self.base().is_present(selection)
    }
    fn get_field(&self, field_name: &str, arguments: &JsonMap) -> Result<Option<EngineValue>, Throwable> {
        match self.overlay.get_field(field_name, arguments)? {
            Some(value) => Ok(Some(value)),
            None => self.base().get_field(field_name, arguments),
        }
    }
    fn get_selections(&self) -> Result<Vec<String>, Throwable> {
        let mut selections = self.overlay.get_selections()?;
        for selection in self.base().get_selections()? {
            if !selections.contains(&selection) {
                selections.push(selection);
            }
        }
        Ok(selections)
    }
}
