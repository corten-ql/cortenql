//! An object that is a changed copy of another one, for builders that start from an object.
use std::any::Any;
use std::sync::Arc;

use apollo_compiler::collections::IndexSet;
use cortenql_engine::api::engine_object_data::{
    EngineObject, EngineObjectData, GraphQLObjectType, SyncEngineObjectData,
};
use cortenql_engine::api::engine_value::EngineValue;
use cortenql_engine::api::JsonMap;
use cortenql_errors::throwable::Throwable;
use futures_util::future::{ready, BoxFuture, FutureExt};

/// An object with some fields replaced. The other fields are only read when they are needed.
///
/// A copy of a copy does not keep the first one. Otherwise, copies made in a loop would be a chain, and whatever follows
/// it to its end overflows the stack.
pub struct OverlayEngineObjectData {
    /// The replaced fields. The first one that has a selection counts.
    overlays: Vec<Arc<dyn SyncEngineObjectData>>,
    /// Is never a copy itself.
    base: Arc<dyn EngineObjectData>,
}
impl OverlayEngineObjectData {
    /// Panics if `base` still has to be resolved.
    pub fn new(overlay: Arc<dyn SyncEngineObjectData>, base: Arc<dyn EngineObjectData>) -> Result<Self, Throwable> {
        assert!(base.as_sync().is_some(), "the base of an overlay must be resolved");
        let any: &dyn Any = &*base;
        let Some(copy) = any.downcast_ref::<Self>() else { return Ok(Self { overlays: vec![overlay], base }) };
        let mut overlays = vec![overlay];
        for earlier in &copy.overlays {
            // Without those that are replaced completely, there are at most as many as the type has fields.
            let is_replaced = |selection: &String| overlays.iter().any(|overlay| overlay.is_present(selection));
            if !earlier.get_selections()?.iter().all(is_replaced) {
                overlays.push(earlier.clone());
            }
        }
        Ok(Self { overlays, base: copy.base.clone() })
    }
    fn base(&self) -> &dyn SyncEngineObjectData {
        self.base.as_sync().expect("checked in `new`")
    }
    /// Where the selection is read from: an overlay if one has the selection, and otherwise the base.
    fn source(&self, selection: &str) -> &dyn SyncEngineObjectData {
        let overlay = self.overlays.iter().find(|overlay| overlay.is_present(selection));
        overlay.map_or_else(|| self.base(), |overlay| &**overlay)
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
        self.source(selection).is_present(selection)
    }
    fn is_selection_of(&self, selection: &str, field_name: &str, arguments: &JsonMap) -> bool {
        self.source(selection).is_selection_of(selection, field_name, arguments)
    }
    fn is_other_field(&self, selection: &str, field_name: &str) -> bool {
        self.source(selection).is_other_field(selection, field_name)
    }
    fn get_field(&self, field_name: &str, arguments: &JsonMap, key: &str) -> Result<Option<EngineValue>, Throwable> {
        for overlay in &self.overlays {
            // Only the base knows the arguments of an alias. The name of a field is not an alias here, and the copy can
            // use an alias of the base for another field.
            let is_alias = |name: &&String| {
                !self.object_type().fields.contains_key(name.as_str())
                    && !overlay.is_other_field(name, field_name)
                    && self.base().is_selection_of(name, field_name, arguments)
            };
            let names = overlay.get_selections()?;
            let alias = names.iter().filter(is_alias).max_by_key(|name| *name == key);
            if let Some(alias) = alias {
                return overlay.get(alias).map(Some);
            }
            if let Some(value) = overlay.get_field(field_name, arguments, key)? {
                return Ok(Some(value));
            }
        }
        self.base().get_field(field_name, arguments, key)
    }
    fn get_selections(&self) -> Result<Vec<String>, Throwable> {
        let mut selections = IndexSet::default();
        for overlay in &self.overlays {
            selections.extend(overlay.get_selections()?);
        }
        selections.extend(self.base().get_selections()?);
        Ok(selections.into_iter().collect())
    }
}
