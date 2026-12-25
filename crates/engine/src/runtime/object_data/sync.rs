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
use cortenql_errors::throwable::{CortenQLException, IllegalArgumentException, Throwable};
use cortenql_errors::unset_field_exception::UnsetFieldException;
use futures_util::future::{ready, BoxFuture, FutureExt};

use crate::api::engine_object_data::{EngineObject, EngineObjectData, GraphQLObjectType, SyncEngineObjectData};
use crate::api::engine_selection_set::{EngineSelectionSet, FieldDirectives};
use crate::api::engine_value::EngineValue;
use crate::api::resolved_engine_object_data::TypeInfo;
use crate::api::JsonMap;
use crate::runtime::execution::field_helpers::illegal_state;
use crate::runtime::execution::field_resolution_result::{EngineResult, FieldErrorsException};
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
    renamed: Vec<RenamedSelection>,
    /// Absent because of `@skip` or `@include`. These read as null.
    conditionally_excluded: IndexSet<String>,
    /// Why a selection has no value, although it reads as null. If a resolver returns this object, access checks have
    /// to know.
    missing: IndexMap<String, Throwable>,
}
/// A selection that is not just the name of a field.
struct RenamedSelection {
    /// The response key.
    name: String,
    /// The field that is selected.
    field_name: String,
    /// All arguments of the field, with the defaults.
    arguments: JsonMap,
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
        let (renamed, missing) = Default::default();
        Self { object_type, data, error_message, renamed, conditionally_excluded, missing }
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
    /// A resolver that returns an object from `ctx.query` can have left out a field, or asked for it with other
    /// arguments. A null would hide that, so it is an error. So is a field that was missing when it was read.
    fn get_field(&self, field_name: &str, arguments: &JsonMap) -> Result<Option<EngineValue>, Throwable> {
        let get = |selection: &str| match self.missing.get(selection) {
            Some(missing) => Err(missing.clone()),
            None => self.get(selection).map(Some),
        };
        let mut renamed = self.renamed.iter();
        if let Some(found) =
            renamed.find(|selection| selection.field_name == field_name && selection.arguments == *arguments)
        {
            return get(&found.name);
        }
        let is_other = self.renamed.iter().any(|selection| selection.name == field_name);
        if arguments.is_empty() && !is_other {
            return get(field_name);
        }
        Err(self.unset(field_name))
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
    /// Whether a value that has to be there is a failure if it is not: a field that a resolver left out of its object,
    /// or a null that the schema does not allow. Otherwise it reads as null, which an access check could take for a
    /// reason to allow access.
    pub fails_without_value: bool,
}

/// An access check requires a value that is not there, so nobody can say whether to allow access.
///
/// The client gets this error, so the message does not name the field. The client may not even know that it exists.
#[derive(Debug)]
pub struct UnreadableForCheckException {
    /// What is wrong with the value.
    pub reason: Throwable,
}
impl fmt::Display for UnreadableForCheckException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("An access check could not read a value that it requires")
    }
}
impl std::error::Error for UnreadableForCheckException {}
impl CortenQLException for UnreadableForCheckException {
    fn throwable_cause(&self) -> Option<&Throwable> {
        Some(&self.reason)
    }
}

/// One selection of an object that is being read.
struct SelectionState {
    /// The response key of the selection.
    name: String,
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
        let type_name = object_type.name.as_str();
        let projected = selections.selection_set_for_type(type_name)?;
        let (mut states, mut all_slots, mut renamed) = (Vec::new(), Vec::new(), Vec::new());
        for selection in projected.selections() {
            let name = selection.selection_name;
            let resolved = selections.resolve_selection(type_name, &name)?;
            let arguments = selections.arguments_of_selection(type_name, &name)?.unwrap_or_default();
            if name != resolved.field_name || !arguments.is_empty() {
                let (name, field_name) = (name.clone(), resolved.field_name.to_string());
                renamed.push(RenamedSelection { name, field_name, arguments: arguments.clone() });
            }
            let key = Key::new(graphql_name(&resolved.field_name)?, Some(graphql_name(&name)?), arguments);
            let (definition, subselections) = below(object_type, &resolved.field_name, &name, selections)?;
            let state = SelectionState {
                cell: result.cell_optimistically(&key),
                definition,
                subselections,
                directives: selections.field_directives_of_selection(type_name, &name)?,
                name,
            };
            all_slots.push(state.cell.get_value(RAW_VALUE_SLOT));
            if !self.skip_access_check {
                all_slots.push(state.cell.get_value(ACCESS_CHECK_SLOT));
            }
            states.push(state);
        }

        // Waiting for everything at once is cheaper. Failures stay in the cells.
        let _ = Value::wait_all(&all_slots).wait().await;

        let (mut data, mut missing) = (IndexMap::default(), IndexMap::default());
        for state in states {
            let value = self.read_cell(&state.cell, &state, &state.definition.ty).await?;
            if matches!(value, Ok(EngineValue::Null)) {
                let raw = state.cell.fetch(RAW_VALUE_SLOT).await.and_then(raw_result);
                missing.extend(raw.ok().and_then(|raw| Some((state.name.clone(), raw.missing.clone()?))));
            }
            data.insert(state.name, value);
        }
        let excluded = projected.conditionally_excluded_result_keys();
        let error_message = Some(self.error_message.to_owned());
        let object = SyncProxyEngineObjectData::new(object_type.clone(), data, error_message, excluded);
        Ok(SyncProxyEngineObjectData { renamed, missing, ..object })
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
            // Without access, nobody learns why the field failed.
            if !self.skip_access_check {
                let check = match cell.fetch(ACCESS_CHECK_SLOT).await {
                    Ok(check) => check,
                    Err(failure) => return Ok(Err(failure)),
                };
                if let Some(failure) = resolver_checker_failure(&check, state.directives.clone()) {
                    return Ok(Err(failure));
                }
            }
            let raw = match cell.fetch(RAW_VALUE_SLOT).await {
                Ok(raw) => raw,
                Err(failure) => return Ok(Err(failure)),
            };
            // A field that was not executed is a failure here, and not a null.
            let raw = match raw_result(raw) {
                Ok(raw) => raw,
                Err(failure) => return Ok(Err(failure)),
            };
            if let Some(missing) = raw.missing.as_ref().filter(|_| self.fails_without_value) {
                return Ok(Err(UnreadableForCheckException { reason: missing.clone() }.into()));
            }
            if !raw.errors.is_empty() {
                return Ok(Err(FieldErrorsException { errors: raw.errors.clone() }.into()));
            }
            let null = || match self.fails_without_value && ty.is_non_null() {
                true => {
                    let name = &state.definition.name;
                    let reason = format!("The field `{name}` has a null, which its type `{ty}` does not allow");
                    Err(UnreadableForCheckException { reason: illegal_state(reason) }.into())
                }
                false => Ok(EngineValue::Null),
            };
            match &raw.engine_result {
                EngineResult::Null => Ok(null()),
                EngineResult::Leaf(value) => Ok(Ok(value.clone())),
                EngineResult::List(cells) => self.read_items(cells, state, ty).await,
                EngineResult::PlainList(list) => self.read_items(&list.cells()?, state, ty).await,
                EngineResult::Object(object) => {
                    if let Some(failure) = object.resolved_exception().await {
                        return Ok(Err(failure));
                    }
                    if object.is_resolved_to_null()? {
                        return Ok(null());
                    }
                    let selections = state.subselections.as_ref().ok_or_else(|| {
                        let message = "Expected subselections for nested ObjectEngineResultImpl";
                        Throwable::from(IllegalArgumentException(message.into()))
                    })?;
                    let data = self.read_object(object, selections).await?;
                    Ok(Ok(EngineValue::Object(Arc::new(data))))
                }
            }
        }
        .boxed()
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
    Name::new(name).map_err(Throwable::from_error)
}
