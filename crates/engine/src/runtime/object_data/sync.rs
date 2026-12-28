//! Turns engine results into the objects that resolvers and checkers read.
//!
//! A `Reader` waits for the selected fields of an `ObjectEngineResult` and copies their values into a
//! `SyncProxyEngineObjectData`, object by object. The copy needs no more waiting. A field that failed,
//! or whose access check failed, is kept as an error and only fails when it is read.
use std::fmt;
use std::sync::Arc;

use apollo_compiler::ast::{FieldDefinition, Type};
use apollo_compiler::collections::{IndexMap, IndexSet};
use apollo_compiler::{Name, Node};
use cortenql_errors::throwable::{IllegalArgumentException, Kind, Throwable};
use cortenql_errors::unset_field_exception::UnsetFieldException;
use futures_util::future::{ready, BoxFuture, FutureExt};

use crate::api::engine_object_data::{EngineObject, EngineObjectData, GraphQLObjectType, SyncEngineObjectData};
use crate::api::engine_selection_set::{EngineSelectionSet, FieldDirectives};
use crate::api::engine_value::EngineValue;
use crate::api::exceptions::FieldErrorsException;
use crate::api::resolved_engine_object_data::{find_selection, RenamedSelection, RenamedSelections, TypeInfo};
use crate::api::JsonMap;
use crate::runtime::execution::field_helpers::illegal_state;
use crate::runtime::execution::field_resolution_result::{EngineResult, FieldResolutionResult};
use crate::runtime::execution::field_resolver::raw_result;
use crate::runtime::execution::object_engine_result::{
    resolver_checker_failure, FieldCell, Key, ObjectEngineResult, ACCESS_CHECK_SLOT, RAW_VALUE_SLOT,
};
use crate::runtime::select::is_composite;
use crate::runtime::value::Value;

/// An object whose fields are all resolved. A field that failed only fails when it is read.
pub struct SyncProxyEngineObjectData {
    object_type: GraphQLObjectType,
    /// The value or the failure of each selection, by its response key.
    data: IndexMap<String, Result<EngineValue, Throwable>>,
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
        data: IndexMap<String, Result<EngineValue, Throwable>>,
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
    fn unset(&self, selection: &str) -> Throwable {
        let type_name = &self.object_type.name;
        let default = || format!("Please set a value for {selection} using the builder for {type_name}");
        let message = self.error_message.clone().unwrap_or_else(default);
        UnsetFieldException::new(selection, &TypeInfo(&self.object_type), Some(&message)).into()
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
impl SyncEngineObjectData for SyncProxyEngineObjectData {
    /// The value of a selection, or the failure of its field. A selection that was not read fails
    /// with an `UnsetFieldException`; one that was excluded by a condition is null.
    fn get(&self, selection: &str) -> Result<EngineValue, Throwable> {
        if self.is_present(selection) {
            return self.get_or_null(selection);
        }
        Err(self.unset(selection))
    }
    fn get_or_null(&self, selection: &str) -> Result<EngineValue, Throwable> {
        self.data.get(selection).cloned().unwrap_or(Ok(EngineValue::Null))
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
    fn get_field(&self, field_name: &str, arguments: &JsonMap, key: &str) -> Result<Option<EngineValue>, Throwable> {
        let has_plain = self.has_plain(field_name, arguments);
        let selection = find_selection(&self.renamed, (field_name, arguments), key, has_plain);
        self.get(selection.ok_or_else(|| self.unset(field_name))?).map(Some)
    }
    fn get_selections(&self) -> Result<Vec<String>, Throwable> {
        Ok(self.data.keys().cloned().collect())
    }
}
impl fmt::Debug for SyncProxyEngineObjectData {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "SyncProxyEngineObjectData(type={}, data={:?})", self.object_type.name, self.data)
    }
}

/// How to read an engine result. Kotlin: `SyncEngineObjectDataFactory`.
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
pub struct UnreadableException {
    /// What is wrong with the value.
    pub reason: Throwable,
}
impl fmt::Display for UnreadableException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("A required value could not be read")
    }
}
impl From<UnreadableException> for Throwable {
    fn from(error: UnreadableException) -> Self {
        let cause = error.reason.clone();
        Self::of_kind(Kind::Resolver, error, cause)
    }
}

/// One selection of an object that is being read.
struct SelectionState {
    /// The response key of the selection.
    name: String,
    /// The field and its arguments, if the selection has an alias or arguments.
    renamed: Option<RenamedSelection>,
    /// The cell of the field in the engine result.
    cell: FieldCell,
    /// The definition of the field in the schema.
    definition: Node<FieldDefinition>,
    /// The selections below this one, if its type has fields.
    subselections: Option<Arc<dyn EngineSelectionSet>>,
    /// The directives on the selection, which an access check can look at.
    directives: Option<Arc<dyn FieldDirectives>>,
}

impl Reader<'_> {
    /// Reads the selections from the results of an object, and of the objects below it.
    ///
    /// Waits for all selections. Fails only if a selection does not fit the schema. Failures of
    /// fields are kept for the one who reads them. Without selections the object is empty.
    pub async fn read(
        &self,
        result: &ObjectEngineResult,
        selections: Option<&Arc<dyn EngineSelectionSet>>,
    ) -> Result<SyncProxyEngineObjectData, Throwable> {
        match selections {
            Some(selections) => self.read_object(result, selections).await,
            None => Ok(SyncProxyEngineObjectData::empty(result.object_type().clone(), self.error_message)),
        }
    }

    /// Reads the selections that apply to the type of the object. The fields must have been started
    /// by the engine already: this only waits for their cells.
    async fn read_object(
        &self,
        result: &ObjectEngineResult,
        selections: &Arc<dyn EngineSelectionSet>,
    ) -> Result<SyncProxyEngineObjectData, Throwable> {
        let object_type = result.object_type();
        let projected = selections.selection_set_for_type(&object_type.name)?;
        // A key can be selected several times. The first one stands for all of them, with everything below them.
        let names: IndexSet<String> = projected.selections().into_iter().map(|it| it.selection_name).collect();
        let mut states = Vec::new();
        for name in names {
            states.push(state_of_selection(result, selections, name)?);
        }
        self.wait_for_all(&states).await;

        let (mut data, mut renamed) = (IndexMap::default(), RenamedSelections::default());
        for state in states {
            let value = self.read_cell(&state.cell, &state, &state.definition.ty).await?;
            if let Some(renamed_selection) = state.renamed {
                renamed.insert(state.name.clone(), renamed_selection);
            }
            data.insert(state.name, value);
        }
        let excluded = projected.conditionally_excluded_result_keys();
        let error_message = Some(self.error_message.to_owned());
        let object = SyncProxyEngineObjectData::new(object_type.clone(), data, error_message, excluded);
        Ok(SyncProxyEngineObjectData { renamed, ..object })
    }

    /// Waits until the values of all selections are there, and their access checks if these count.
    ///
    /// Waiting for everything at once is cheaper. Failures stay in the cells.
    async fn wait_for_all(&self, states: &[SelectionState]) {
        let mut slots = Vec::new();
        for state in states {
            slots.push(state.cell.get_value(RAW_VALUE_SLOT));
            if !self.skip_access_check {
                slots.push(state.cell.get_value(ACCESS_CHECK_SLOT));
            }
        }
        let _ = Value::wait_all(&slots).wait().await;
    }

    /// The value in the cell of a field or of a list item, with what is below it.
    ///
    /// The outer error is a mistake in the selections. The inner one belongs to the field: the failure of
    /// its access check, its own failure, its GraphQL errors, or those of an item of its list.
    /// An object that resolved to null reads as null. `ty` is the type of the field or the item.
    fn read_cell<'a>(
        &'a self,
        cell: &'a FieldCell,
        state: &'a SelectionState,
        ty: &'a Type,
    ) -> BoxFuture<'a, Result<Result<EngineValue, Throwable>, Throwable>> {
        async move {
            let result = match self.checked_result(cell, state).await {
                Ok(result) => result,
                Err(failure) => return Ok(Err(failure)),
            };
            match &result.engine_result {
                EngineResult::Null => Ok(null_of(state, ty)),
                EngineResult::Leaf(value) => Ok(Ok(value.clone())),
                EngineResult::List(cells) => self.read_items(cells, state, ty).await,
                EngineResult::PlainList(list) => self.read_items(&list.cells()?, state, ty).await,
                EngineResult::Object(object) => self.read_object_below(object, state, ty).await,
            }
        }
        .boxed()
    }

    /// What a field resolved to. Fails if somebody who reads the field must not get a value.
    async fn checked_result(
        &self,
        cell: &FieldCell,
        state: &SelectionState,
    ) -> Result<Arc<FieldResolutionResult>, Throwable> {
        // Without access, nobody learns why the field failed.
        if !self.skip_access_check {
            let check = cell.fetch(ACCESS_CHECK_SLOT).await?;
            if let Some(failure) = resolver_checker_failure(&check, state.directives.clone()) {
                return Err(failure);
            }
        }
        // A field that was not executed is a failure here, and not a null.
        let result = raw_result(cell.fetch(RAW_VALUE_SLOT).await?)?;
        if let Some(missing) = &result.missing {
            return Err(UnreadableException { reason: missing.clone() }.into());
        }
        if !result.errors.is_empty() {
            return Err(FieldErrorsException { errors: result.errors.clone() }.into());
        }
        Ok(result)
    }

    /// The object that a field or a list item resolved to, read like `read_cell`.
    async fn read_object_below(
        &self,
        object: &ObjectEngineResult,
        state: &SelectionState,
        ty: &Type,
    ) -> Result<Result<EngineValue, Throwable>, Throwable> {
        if let Some(failure) = object.resolved_exception().await {
            return Ok(Err(failure));
        }
        if object.is_resolved_to_null()? {
            return Ok(null_of(state, ty));
        }
        let Some(selections) = &state.subselections else {
            let message = "Expected subselections for nested ObjectEngineResultImpl";
            return Err(IllegalArgumentException(message.into()).into());
        };
        let data = self.read_object(object, selections).await?;
        Ok(Ok(EngineValue::Object(Arc::new(data))))
    }

    /// The items of a list, read like `read_cell`.
    async fn read_items(
        &self,
        cells: &[FieldCell],
        state: &SelectionState,
        ty: &Type,
    ) -> Result<Result<EngineValue, Throwable>, Throwable> {
        let mut items = Vec::with_capacity(cells.len());
        for cell in cells {
            match self.read_cell(cell, state, ty.item_type()).await? {
                Ok(item) => items.push(item),
                // One bad item spoils the list.
                Err(failure) => return Ok(Err(failure)),
            }
        }
        Ok(Ok(items.into()))
    }
}

/// Looks up everything that is needed to read one selection of an object.
///
/// Fails if the selection does not fit the schema.
fn state_of_selection(
    result: &ObjectEngineResult,
    selections: &Arc<dyn EngineSelectionSet>,
    name: String,
) -> Result<SelectionState, Throwable> {
    let object_type = result.object_type();
    let type_name = object_type.name.as_str();
    let resolved = selections.resolve_selection(type_name, &name)?;
    let arguments = selections.arguments_of_selection(type_name, &name)?.unwrap_or_default();
    let renamed = match name == resolved.field_name && arguments.is_empty() {
        true => None,
        false => {
            let field_name = resolved.field_name.to_string();
            Some(RenamedSelection { field_name, arguments: Some(arguments.clone()) })
        }
    };
    let key = Key::new(graphql_name(&resolved.field_name)?, Some(graphql_name(&name)?), arguments);
    let (definition, subselections) = below(object_type, &resolved.field_name, &name, selections)?;
    let cell = result.cell_optimistically(&key);
    let directives = selections.field_directives_of_selection(type_name, &name)?;
    Ok(SelectionState { name, renamed, cell, definition, subselections, directives })
}

/// The null of a field or a list item of the type `ty`. Fails if the type does not allow a null.
fn null_of(state: &SelectionState, ty: &Type) -> Result<EngineValue, Throwable> {
    if !ty.is_non_null() {
        return Ok(EngineValue::Null);
    }
    let name = &state.definition.name;
    let reason = format!("The field `{name}` has a null, which its type `{ty}` does not allow");
    Err(UnreadableException { reason: illegal_state(reason) }.into())
}

/// The definition of a field and the selections on it, if its type can have them.
fn below(
    object_type: &GraphQLObjectType,
    field_name: &str,
    selection_name: &str,
    selections: &Arc<dyn EngineSelectionSet>,
) -> Result<(Node<FieldDefinition>, Option<Arc<dyn EngineSelectionSet>>), Throwable> {
    let (schema, type_name) = (selections.schema().schema(), &object_type.name);
    let field = schema.type_field(type_name, field_name).map_err(|_| {
        Throwable::from(IllegalArgumentException(format!("Unknown field '{field_name}' on type '{type_name}'")))
    })?;
    if !schema.types.get(field.ty.inner_named_type()).is_some_and(is_composite) {
        return Ok((field.node.clone(), None));
    }
    Ok((field.node.clone(), Some(selections.selection_set_for_selection(type_name, selection_name)?)))
}

/// Checks that a string is a GraphQL name.
fn graphql_name(name: &str) -> Result<Name, Throwable> {
    Name::new(name).map_err(|error| IllegalArgumentException(error.to_string()).into())
}
