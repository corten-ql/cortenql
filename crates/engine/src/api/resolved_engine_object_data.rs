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
use crate::api::JsonMap;

/// A selection of an object that is not just the name of a field.
#[derive(Clone)]
pub struct RenamedSelection {
    /// The response key.
    pub name: String,
    /// The field that is selected.
    pub field_name: String,
    /// All arguments of the field, with the defaults. `None` if they are not known: then the value is only for the
    /// selection with this name.
    pub arguments: Option<Arc<JsonMap>>,
}
impl RenamedSelection {
    fn is_of(&self, field_name: &str, arguments: &JsonMap) -> bool {
        self.field_name == field_name && self.arguments.as_ref().is_some_and(|own| **own == *arguments)
    }
    /// Whether the selection with this name is the field with these arguments.
    pub fn any(selections: &[Self], name: &str, field_name: &str, arguments: &JsonMap) -> bool {
        selections.iter().any(|it| it.name == name && it.is_of(field_name, arguments))
    }
    /// The name of the selection that has the field with these arguments: the one that is called `key`, or else any.
    /// `has_plain` tells whether the selection without an alias has it.
    pub fn find<'a>(
        selections: &'a [Self],
        (field_name, arguments): (&'a str, &JsonMap),
        key: &str,
        has_plain: bool,
    ) -> Option<&'a str> {
        let is_key = |it: &&Self| {
            it.name == key && it.field_name == field_name && it.arguments.as_ref().is_none_or(|own| **own == *arguments)
        };
        let of_key = selections.iter().find(is_key).map(|it| &*it.name);
        let any = || selections.iter().find(|it| it.is_of(field_name, arguments)).map(|it| &*it.name);
        of_key.or(has_plain.then_some(field_name)).or_else(any)
    }
}

/// An object with known values. They are not checked against the type, so they must conform to it.
pub struct ResolvedEngineObjectData {
    object_type: GraphQLObjectType,
    data: IndexMap<String, EngineValue>,
    /// The values that are known to belong to another field than their name says, or to certain arguments.
    renamed: Vec<RenamedSelection>,
}
impl ResolvedEngineObjectData {
    /// `data` is keyed by selection.
    pub fn new(object_type: GraphQLObjectType, data: IndexMap<String, EngineValue>) -> Self {
        Self { object_type, data, renamed: Vec::new() }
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
    fn is_selection_of(&self, selection: &str, field_name: &str, arguments: &JsonMap) -> bool {
        let is_plain = selection == field_name && !self.renamed.iter().any(|it| it.name == selection);
        is_plain || RenamedSelection::any(&self.renamed, selection, field_name, arguments)
    }
    fn is_other_field(&self, selection: &str, field_name: &str) -> bool {
        self.renamed.iter().any(|it| it.name == selection && it.field_name != field_name)
    }
    fn get_field(&self, field_name: &str, arguments: &JsonMap, key: &str) -> Result<Option<EngineValue>, Throwable> {
        // A client that names one field like another one must not get past the access check of that one.
        let is_plain = self.data.contains_key(field_name) && !self.renamed.iter().any(|it| it.name == field_name);
        let selection = RenamedSelection::find(&self.renamed, (field_name, arguments), key, is_plain);
        Ok(selection.and_then(|selection| self.data.get(selection)).cloned())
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
    renamed: Vec<RenamedSelection>,
}
impl EngineObjectDataBuilder {
    /// A builder for an object of this type, without values.
    pub fn from(object_type: GraphQLObjectType) -> Self {
        Self { object_type, data: IndexMap::default(), renamed: Vec::new() }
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
    /// Sets the value of a selection that has an alias or arguments. Whoever asks for the field with these arguments
    /// gets the value, and not who asks for a field that is called like the alias.
    pub fn put_selection(&mut self, selection: RenamedSelection, value: impl Into<EngineValue>) -> &mut Self {
        self.put(&selection.name, value);
        self.renamed.retain(|it| it.name != selection.name);
        self.renamed.push(selection);
        self
    }
    /// An object with the values set so far. Later changes to the builder do not affect it.
    pub fn build(&self) -> Arc<dyn SyncEngineObjectData> {
        self.clone().into_object()
    }
    /// Like [`build`](Self::build), but ends the builder and so does not copy the values.
    pub fn into_object(self) -> Arc<dyn SyncEngineObjectData> {
        let Self { object_type, data, renamed } = self;
        Arc::new(ResolvedEngineObjectData { object_type, data, renamed })
    }
}
