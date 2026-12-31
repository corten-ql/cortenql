//! Copies resolved values into the objects that resolvers and access checks read.
//!
//! A [`Reader`] waits for the selected fields of an [`Object`] and copies their values into a
//! `SyncProxyEngineObjectData`, object by object. The copy needs no more waiting. A field that failed,
//! or whose access check failed, is kept as an error and only fails when it is read.
use std::fmt;
use std::sync::Arc;

use apollo_compiler::ast::{FieldDefinition, Type};
use apollo_compiler::collections::{IndexMap, IndexSet};
use apollo_compiler::{Name, Node};
use cortenql_errors::error::{Error, InvalidArgumentError, Kind};
use cortenql_errors::unset_field::UnsetFieldError;
use futures_util::future::{ready, BoxFuture, FutureExt};

use crate::api::checker_result::{CheckerResult, CheckerResultContext};
use crate::api::engine_object_data::{EngineObject, EngineObjectData, GraphQLObjectType, SyncEngineObjectData};
use crate::api::engine_selection_set::{EngineSelectionSet, FieldDirectives};
use crate::api::engine_value::EngineValue;
use crate::api::resolved_engine_object_data::{find_selection, RenamedSelection, RenamedSelections, TypeInfo};
use crate::api::JsonMap;
use crate::runtime::execution::check::combined;
use crate::runtime::execution::demand::{get_or_make, key_to_read, ByType, Key};
use crate::runtime::execution::internal_error;
use crate::runtime::execution::object::{FieldValue, Object, Resolved};
use crate::runtime::execution::request::RequestState;
use crate::runtime::select::is_composite;
use crate::runtime::value::Outcome;

/// An object whose fields are all resolved. A field that failed only fails when it is read.
pub struct SyncProxyEngineObjectData {
    object_type: GraphQLObjectType,
    /// The value or the failure of each selection, by its response key.
    data: IndexMap<String, Result<EngineValue, Error>>,
    /// Says how to fix the read of a field that was not selected.
    error_message: Option<String>,
    /// The selections that have an alias or arguments. All others are called like their field.
    renamed: RenamedSelections,
    /// Absent because of `@skip` or `@include`. These read as null.
    conditionally_excluded: IndexSet<String>,
}
impl SyncProxyEngineObjectData {
    /// An object with these selections. `error_message` is the message for the read of a selection
    /// that is not in `data`; without it a default message names the builder of the type.
    /// `conditionally_excluded` are selections that read as null and not as unset.
    pub fn new(
        object_type: GraphQLObjectType,
        data: IndexMap<String, Result<EngineValue, Error>>,
        error_message: Option<String>,
        conditionally_excluded: IndexSet<String>,
    ) -> Self {
        Self { object_type, data, error_message, renamed: RenamedSelections::default(), conditionally_excluded }
    }
    /// Whether the field was selected without an alias and arguments.
    fn has_plain(&self, field_name: &str, arguments: &JsonMap) -> bool {
        arguments.is_empty() && self.is_present(field_name) && !self.renamed.contains_key(field_name)
    }
    /// The error for a selection that the object does not have.
    fn unset(&self, selection: &str) -> Error {
        let type_name = &self.object_type.name;
        let default = || format!("Please set a value for {selection} using the builder for {type_name}");
        let message = self.error_message.clone().unwrap_or_else(default);
        UnsetFieldError::new(selection, &TypeInfo { object_type: &self.object_type }, Some(&message)).into()
    }
    /// An object without selections. Every read of it fails with `error_message`.
    pub fn empty(object_type: GraphQLObjectType, error_message: &str) -> Self {
        Self::new(object_type, IndexMap::default(), Some(error_message.to_owned()), IndexSet::default())
    }
}
impl EngineObject for SyncProxyEngineObjectData {
    fn object_type(&self) -> &GraphQLObjectType {
        &self.object_type
    }
}
impl EngineObjectData for SyncProxyEngineObjectData {
    fn fetch<'a>(&'a self, selection: &'a str) -> BoxFuture<'a, Result<EngineValue, Error>> {
        ready(self.get(selection)).boxed()
    }
    fn fetch_selections(&self) -> BoxFuture<'_, Result<Vec<String>, Error>> {
        ready(self.selections()).boxed()
    }
    fn as_sync(&self) -> Option<&dyn SyncEngineObjectData> {
        Some(self)
    }
}
impl SyncEngineObjectData for SyncProxyEngineObjectData {
    /// The value of a selection, or the failure of its field. A selection that was not read fails
    /// with an `UnsetFieldError`; one that was excluded by a condition is null.
    fn get(&self, selection: &str) -> Result<EngineValue, Error> {
        match self.data.get(selection) {
            Some(value) => value.clone(),
            None if self.conditionally_excluded.contains(selection) => Ok(EngineValue::Null),
            None => Err(self.unset(selection)),
        }
    }
    fn is_present(&self, selection: &str) -> bool {
        self.data.contains_key(selection) || self.conditionally_excluded.contains(selection)
    }
    fn is_selection_of(&self, selection: &str, field_name: &str, arguments: &JsonMap) -> bool {
        let is_plain = selection == field_name && self.has_plain(field_name, arguments);
        is_plain || self.renamed.get(selection).is_some_and(|it| it.is_of(field_name, arguments))
    }
    fn is_other_field(&self, selection: &str, field_name: &str) -> bool {
        self.renamed.get(selection).is_some_and(|it| it.field_name != field_name)
    }
    /// A resolver that returns an object from `ctx.query` can have left out a field, or asked for it with other
    /// arguments. A null would hide that, so it is an error.
    fn get_field(&self, field_name: &str, arguments: &JsonMap, key: &str) -> Result<Option<EngineValue>, Error> {
        let has_plain = self.has_plain(field_name, arguments);
        let selection = find_selection(&self.renamed, (field_name, arguments), key, has_plain);
        self.get(selection.ok_or_else(|| self.unset(field_name))?).map(Some)
    }
    fn selections(&self) -> Result<Vec<String>, Error> {
        Ok(self.data.keys().cloned().collect())
    }
}
impl fmt::Debug for SyncProxyEngineObjectData {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "SyncProxyEngineObjectData(type={}, data={:?})", self.object_type.name, self.data)
    }
}

/// How to read an engine result.
#[derive(Clone, Copy)]
pub struct Reader<'a> {
    /// Says how to fix the read of a field that was not selected.
    pub error_message: &'a str,
    /// Whether the results of access checks are left out, so that a field without access still reads.
    pub skip_access_check: bool,
}

/// An access check or a resolver requires a value that is not there. With a null in its place, it could allow access or
/// give a wrong answer.
///
/// The client gets this error, so the message does not name the field. The client may not even know that it exists.
#[derive(Debug)]
pub struct UnreadableError {
    /// What is wrong with the value.
    pub reason: Error,
}
impl fmt::Display for UnreadableError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("A required value could not be read")
    }
}
impl From<UnreadableError> for Error {
    fn from(error: UnreadableError) -> Self {
        let cause = error.reason.clone();
        Self::of_kind(Kind::Resolver, error, cause)
    }
}

/// Selections to read from objects. All objects of a list are read with the same one.
pub struct ToRead {
    selections: Arc<dyn EngineSelectionSet>,
    of_types: ByType<ReadOfType>,
}
/// The selections for one object type.
struct ReadOfType {
    selected: Vec<Selected>,
    /// The response keys that `@skip` and `@include` leave out.
    excluded: IndexSet<String>,
}
impl ToRead {
    /// What these selections read.
    pub fn new(selections: Arc<dyn EngineSelectionSet>) -> Self {
        Self { selections, of_types: ByType::default() }
    }
    fn of_type(&self, request: &RequestState, object_type: &GraphQLObjectType) -> Outcome<Arc<ReadOfType>> {
        get_or_make(&self.of_types, object_type, || {
            let of_type = self.selections.selection_set_for_type(&object_type.name)?;
            // A key can be selected several times. The first one stands for all of them, with everything below them.
            let names: IndexSet<String> = of_type.selections().into_iter().map(|it| it.selection_name).collect();
            let selected = names.into_iter().map(|name| selected(request, object_type, &self.selections, name));
            let excluded = of_type.conditionally_excluded_result_keys();
            Ok(ReadOfType { selected: selected.collect::<Outcome<_>>()?, excluded })
        })
    }
}

/// A selection of an object type.
struct Selected {
    /// The response key of the selection.
    name: String,
    /// The field and its arguments, if the selection has an alias or arguments.
    renamed: Option<RenamedSelection>,
    /// Where the value of the field is in an object.
    key: Key,
    /// The definition of the field in the schema.
    definition: Node<FieldDefinition>,
    /// The selections below this one, if its type has fields.
    below: Option<ToRead>,
    /// The directives on the selection, which an access check can look at.
    directives: Option<Arc<dyn FieldDirectives>>,
}

impl Reader<'_> {
    /// An object without selections.
    pub fn empty(object_type: &GraphQLObjectType, error_message: &str) -> Arc<dyn SyncEngineObjectData> {
        Arc::new(SyncProxyEngineObjectData::empty(object_type.clone(), error_message))
    }

    /// Reads the selections of an object, and of the objects below it. They must be added to the object already: this
    /// only waits for them.
    ///
    /// Fails only if a selection does not fit the schema. Failures of fields are kept for the one who reads them.
    pub async fn read(&self, object: &Object, to_read: &ToRead) -> Outcome<Arc<dyn SyncEngineObjectData>> {
        let object_type = object.object_type();
        let of_type = to_read.of_type(&object.operation().request, object_type)?;
        let (mut data, mut renamed) = (IndexMap::default(), RenamedSelections::default());
        for selected in &of_type.selected {
            data.insert(selected.name.clone(), self.read_field(object, selected).await?);
            if let Some(renamed_selection) = &selected.renamed {
                renamed.insert(selected.name.clone(), renamed_selection.clone());
            }
        }
        let error_message = Some(self.error_message.to_owned());
        let object = SyncProxyEngineObjectData::new(object_type.clone(), data, error_message, of_type.excluded.clone());
        Ok(Arc::new(SyncProxyEngineObjectData { renamed, ..object }))
    }

    /// The value of a field. The outer error is a mistake in the selections. The inner one belongs to the field.
    async fn read_field(&self, object: &Object, selected: &Selected) -> Outcome<Outcome<EngineValue>> {
        let cell = object.cell(&selected.key)?;
        let value = cell.value().await;
        if matches!(value, Ok(FieldValue { resolved: Resolved::Skipped, .. })) {
            return Ok(Err(Error::message(SKIPPED)));
        }
        let check = match self.skip_access_check {
            true => None,
            false => match cell.check().await {
                Ok(check) => check,
                Err(failure) => return Ok(Err(failure)),
            },
        };
        self.read_value(check, value, selected, &selected.definition.ty).await
    }

    /// A value with everything below it. `check` is the result of the access check of the field.
    ///
    /// Fails as the field does: with the failure of an access check, its own failure, its errors, or those of an item
    /// of its list. `ty` is the type of the field or the item.
    fn read_value<'a>(
        &'a self,
        check: Option<CheckerResult>,
        value: &'a Outcome<FieldValue>,
        selected: &'a Selected,
        ty: &'a Type,
    ) -> BoxFuture<'a, Outcome<Outcome<EngineValue>>> {
        async move {
            // Without access, nobody learns why the field failed.
            if !self.skip_access_check {
                let context = CheckerResultContext { field_directives: selected.directives.clone() };
                match combined(check, value).await {
                    Ok(CheckerResult::Error(error)) if error.is_error_for_resolver(&context) => {
                        return Ok(Err(error.error()));
                    }
                    Err(failure) => return Ok(Err(failure)),
                    Ok(_) => {}
                }
            }
            let value = match value {
                Ok(value) => value,
                Err(failure) => return Ok(Err(failure.clone())),
            };
            if let Some(missing) = &value.missing {
                return Ok(Err(UnreadableError { reason: missing.clone() }.into()));
            }
            match &value.resolved {
                Resolved::Null | Resolved::Skipped => Ok(null_of(selected, ty)),
                Resolved::Leaf => Ok(Ok(value.raw.clone())),
                Resolved::Object(object) => self.read_object(object, selected, ty).await,
                Resolved::List(items) => {
                    let mut read = Vec::with_capacity(items.len());
                    for item in items.iter() {
                        match self.read_value(None, item, selected, ty.item_type()).await? {
                            Ok(item) => read.push(item),
                            // One bad item spoils the list.
                            Err(failure) => return Ok(Err(failure)),
                        }
                    }
                    Ok(Ok(read.into()))
                }
            }
        }
        .boxed()
    }

    /// The object that a field or a list item resolved to.
    async fn read_object(&self, object: &Object, selected: &Selected, ty: &Type) -> Outcome<Outcome<EngineValue>> {
        match object.source().await {
            Err(failure) => return Ok(Err(failure.clone())),
            Ok(EngineValue::Null) => return Ok(null_of(selected, ty)),
            Ok(_) => {}
        }
        let below = selected.below.as_ref().ok_or_else(|| internal_error("Expected selections on an object"))?;
        Ok(Ok(EngineValue::Object(self.read(object, below).await?)))
    }
}

/// Why a field of a mutation has no value.
const SKIPPED: &str = "The field was not executed, because a field before it failed";

/// Looks up everything that is needed to read one selection of an object type.
///
/// Fails if the selection does not fit the schema.
fn selected(
    request: &RequestState,
    object_type: &GraphQLObjectType,
    selections: &Arc<dyn EngineSelectionSet>,
    name: String,
) -> Outcome<Selected> {
    let type_name = object_type.name.as_str();
    let field_name = selections.resolve_selection(type_name, &name)?.field_name;
    let arguments = selections.arguments_of_selection(type_name, &name)?.unwrap_or_default();
    let is_renamed = name != field_name || !arguments.is_empty();
    let renamed =
        is_renamed.then(|| RenamedSelection { field_name: field_name.clone(), arguments: Some(arguments.clone()) });
    let schema = selections.schema().schema();
    let definition = schema.type_field(type_name, &field_name).map_err(|_| {
        Error::from(InvalidArgumentError(format!("Unknown field '{field_name}' on type '{type_name}'")))
    })?;
    let has_fields = schema.types.get(definition.ty.inner_named_type()).is_some_and(is_composite);
    let below = has_fields.then(|| selections.selection_set_for_selection(type_name, &name)).transpose()?;
    let key = key_to_read(request, object_type, graphql_name(&field_name)?, graphql_name(&name)?, arguments);
    Ok(Selected {
        key,
        directives: selections.field_directives_of_selection(type_name, &name)?,
        definition: definition.node.clone(),
        renamed,
        below: below.map(ToRead::new),
        name,
    })
}

/// The null of a field or a list item of the type `ty`. Fails if the type does not allow a null.
fn null_of(selected: &Selected, ty: &Type) -> Outcome<EngineValue> {
    if !ty.is_non_null() {
        return Ok(EngineValue::Null);
    }
    let name = &selected.definition.name;
    let reason = format!("The field `{name}` has a null, which its type `{ty}` does not allow");
    Err(UnreadableError { reason: Error::message(reason) }.into())
}

/// Checks that a string is a GraphQL name.
fn graphql_name(name: &str) -> Outcome<Name> {
    Name::new(name).map_err(|error| InvalidArgumentError(error.to_string()).into())
}
