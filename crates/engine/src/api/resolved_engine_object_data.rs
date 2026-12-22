//! An object whose values are all known, and the builder for it.
//!
//! Used wherever all values of an object are at hand, such as for objects that resolvers build.
use std::fmt;
use std::sync::Arc;

use apollo_compiler::collections::IndexMap;
use cortenql_errors::throwable::Throwable;
use cortenql_errors::unset_field_exception::{ObjectTypeInfo, UnsetFieldException};
use futures_util::future::{ready, BoxFuture, FutureExt};

use crate::api::engine_object_data::{EngineObject, EngineObjectData, GraphQLObjectType, SyncEngineObjectData};
use crate::api::engine_value::EngineValue;

/// An object with known values. They are not checked against the type, so they must conform to it.
pub struct ResolvedEngineObjectData {
    object_type: GraphQLObjectType,
    data: IndexMap<String, EngineValue>,
}
impl ResolvedEngineObjectData {
    /// `data` is keyed by selection.
    pub fn new(object_type: GraphQLObjectType, data: IndexMap<String, EngineValue>) -> Self {
        Self { object_type, data }
    }
    /// A builder for an object of this type.
    pub fn builder(object_type: GraphQLObjectType) -> EngineObjectDataBuilder {
        EngineObjectDataBuilder::from(object_type)
    }
}

impl EngineObject for ResolvedEngineObjectData {
    fn object_type(&self) -> &GraphQLObjectType {
        &self.object_type
    }
}
impl EngineObjectData for ResolvedEngineObjectData {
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
impl SyncEngineObjectData for ResolvedEngineObjectData {
    fn get(&self, selection: &str) -> Result<EngineValue, Throwable> {
        self.data.get(selection).cloned().ok_or_else(|| {
            let details = format!("Please set a value for {selection} using the builder for {}", self.object_type.name);
            UnsetFieldException::new(selection, &TypeInfo(&self.object_type), Some(&details)).into()
        })
    }
    fn get_or_null(&self, selection: &str) -> Result<EngineValue, Throwable> {
        Ok(self.data.get(selection).cloned().unwrap_or_default())
    }
    fn is_present(&self, selection: &str) -> bool {
        self.data.contains_key(selection)
    }
    fn get_selections(&self) -> Result<Vec<String>, Throwable> {
        Ok(self.data.keys().cloned().collect())
    }
}
impl fmt::Debug for ResolvedEngineObjectData {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "type={} data={:?}", self.object_type.name, self.data)
    }
}

/// Lets an [`UnsetFieldException`] describe an object type.
pub struct TypeInfo<'a>(pub &'a GraphQLObjectType);
impl ObjectTypeInfo for TypeInfo<'_> {
    fn name(&self) -> &str {
        &self.0.name
    }
    fn has_field(&self, field_name: &str) -> bool {
        self.0.fields.contains_key(field_name)
    }
}

/// Collects the values of an object. Can be reused after [`build`](Self::build).
#[derive(Clone)]
pub struct EngineObjectDataBuilder {
    object_type: GraphQLObjectType,
    data: IndexMap<String, EngineValue>,
}
impl EngineObjectDataBuilder {
    /// A builder for an object of this type, without values.
    pub fn from(object_type: GraphQLObjectType) -> Self {
        Self { object_type, data: IndexMap::default() }
    }
    /// The type of the object that is being built.
    pub fn object_type(&self) -> &GraphQLObjectType {
        &self.object_type
    }
    /// `selection` is the alias, or the field name if there is none.
    pub fn put(&mut self, selection: impl Into<String>, value: impl Into<EngineValue>) -> &mut Self {
        self.data.insert(selection.into(), value.into());
        self
    }
    /// An object with the values set so far. Later changes to the builder do not affect it.
    pub fn build(&self) -> Arc<dyn SyncEngineObjectData> {
        self.clone().into_object()
    }
    /// Like [`build`](Self::build), but ends the builder and so does not copy the values.
    pub fn into_object(self) -> Arc<dyn SyncEngineObjectData> {
        Arc::new(ResolvedEngineObjectData::new(self.object_type, self.data))
    }
}
