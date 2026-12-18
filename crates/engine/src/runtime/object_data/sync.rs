//! Turns engine results into the objects that resolvers and checkers read.
use std::fmt;
use std::sync::Arc;

use apollo_compiler::collections::{IndexMap, IndexSet};
use apollo_compiler::Name;
use futures_util::future::{ready, BoxFuture, FutureExt};
use viaduct_errors::throwable::{IllegalArgumentException, Throwable};
use viaduct_errors::unset_field_exception::UnsetFieldException;

use crate::api::engine_object_data::{EngineObject, EngineObjectData, GraphQLObjectType, SyncEngineObjectData};
use crate::api::engine_selection_set::{EngineSelectionSet, FieldDirectives};
use crate::api::engine_value::EngineValue;
use crate::api::resolved_engine_object_data::TypeInfo;
use crate::api::result_path::ResultPath;
use crate::api::viaduct_resolver_instrumentation::{
    InstrumentFetchSelectionParameters, ResolverInstrumentationContext,
};
use crate::runtime::execution::field_resolution_result::{EngineResult, FieldErrorsException};
use crate::runtime::execution::object_engine_result::{
    resolver_checker_failure, FieldCell, Key, ObjectEngineResult, SlotValue, ACCESS_CHECK_SLOT, RAW_VALUE_SLOT,
};
use crate::runtime::select::is_composite;
use crate::runtime::value::Value;

/// An object whose fields are all resolved. A field that failed only fails when it is read.
pub struct SyncProxyEngineObjectData {
    object_type: GraphQLObjectType,
    data: IndexMap<String, Result<EngineValue, Throwable>>,
    /// Says how to fix the read of a field that was not selected.
    error_message: Option<String>,
    /// Absent because of `@skip` or `@include`. These read as null.
    conditionally_excluded: IndexSet<String>,
}
impl SyncProxyEngineObjectData {
    pub fn new(
        object_type: GraphQLObjectType,
        data: IndexMap<String, Result<EngineValue, Throwable>>,
        error_message: Option<String>,
        conditionally_excluded: IndexSet<String>,
    ) -> Self {
        Self { object_type, data, error_message, conditionally_excluded }
    }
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
    fn get(&self, selection: &str) -> Result<EngineValue, Throwable> {
        if self.is_present(selection) {
            return self.get_or_null(selection);
        }
        let type_name = &self.object_type.name;
        let default = || format!("Please set a value for {selection} using the builder for {type_name}");
        let message = self.error_message.clone().unwrap_or_else(default);
        Err(UnsetFieldException::new(selection, &TypeInfo(&self.object_type), Some(&message)).into())
    }
    fn get_or_null(&self, selection: &str) -> Result<EngineValue, Throwable> {
        self.data.get(selection).cloned().unwrap_or(Ok(EngineValue::Null))
    }
    fn is_present(&self, selection: &str) -> bool {
        self.data.contains_key(selection) || self.conditionally_excluded.contains(selection)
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
    pub skip_access_check: bool,
    pub instrumentation: Option<&'a ResolverInstrumentationContext>,
}

struct SelectionState {
    name: String,
    path: Option<ResultPath>,
    cell: FieldCell,
    subselections: Option<Arc<dyn EngineSelectionSet>>,
    directives: Option<Arc<dyn FieldDirectives>>,
}

impl Reader<'_> {
    /// Waits for all selections. Fails only if a selection does not fit the schema. Failures of
    /// fields are kept for the one who reads them.
    pub async fn read(
        &self,
        result: &ObjectEngineResult,
        selections: Option<&Arc<dyn EngineSelectionSet>>,
        parent_path: Option<&ResultPath>,
    ) -> Result<SyncProxyEngineObjectData, Throwable> {
        match selections {
            Some(selections) => self.read_object(result, selections, parent_path).await,
            None => Ok(SyncProxyEngineObjectData::empty(result.object_type().clone(), self.error_message)),
        }
    }

    async fn read_object(
        &self,
        result: &ObjectEngineResult,
        selections: &Arc<dyn EngineSelectionSet>,
        parent_path: Option<&ResultPath>,
    ) -> Result<SyncProxyEngineObjectData, Throwable> {
        let object_type = result.object_type();
        let type_name = object_type.name.as_str();
        let projected = selections.selection_set_for_type(type_name)?;
        let (mut states, mut all_slots) = (Vec::new(), Vec::new());
        for selection in projected.selections() {
            let name = selection.selection_name;
            let resolved = selections.resolve_selection(type_name, &name)?;
            let arguments = selections.arguments_of_selection(&resolved.type_condition, &name)?.unwrap_or_default();
            let key = Key::new(graphql_name(&resolved.field_name)?, Some(graphql_name(&name)?), arguments);
            let state = SelectionState {
                path: parent_path.map(|path| path.segment(name.as_str())),
                cell: result.cell_optimistically(&key),
                subselections: subselections(object_type, &resolved.field_name, &name, selections)?,
                directives: selections.field_directives_of_selection(type_name, &name)?,
                name,
            };
            let mut slots = vec![state.cell.get_value(RAW_VALUE_SLOT)?];
            if !self.skip_access_check {
                slots.push(state.cell.get_value(ACCESS_CHECK_SLOT)?);
            }
            self.observe(type_name, &state, &slots);
            all_slots.extend(slots);
            states.push(state);
        }

        // Waiting for everything at once is cheaper. Failures stay in the cells.
        let _ = Value::wait_all(&all_slots).wait().await;

        let mut data = IndexMap::default();
        for state in states {
            let value = self.read_cell(&state.cell, &state, state.path.clone()).await?;
            data.insert(state.name, value);
        }
        let excluded = projected.conditionally_excluded_result_keys();
        Ok(SyncProxyEngineObjectData::new(object_type.clone(), data, Some(self.error_message.to_owned()), excluded))
    }

    fn observe(&self, type_name: &str, state: &SelectionState, slots: &[Value<SlotValue>]) {
        let Some(ResolverInstrumentationContext { instrumentation, state: instrumentation_state }) =
            self.instrumentation
        else {
            return;
        };
        let parameters = InstrumentFetchSelectionParameters {
            selection: state.name.clone(),
            parent_type_name: Some(type_name.to_owned()),
            result_path: state.path.clone(),
        };
        let finish = instrumentation.begin_fetch_selection(&parameters, Some(instrumentation_state));
        Value::wait_all(slots).as_deferred().invoke_on_completion(move |outcome| finish(outcome.as_ref().err()));
    }

    /// The outer error is a mistake in the selections. The inner one belongs to the field.
    fn read_cell<'a>(
        &'a self,
        cell: &'a FieldCell,
        state: &'a SelectionState,
        path: Option<ResultPath>,
    ) -> BoxFuture<'a, Result<Result<EngineValue, Throwable>, Throwable>> {
        async move {
            // A failed field can fail the check too. The field's own failure comes first.
            let raw = match cell.get_value(RAW_VALUE_SLOT)?.wait().await {
                Ok(raw) => raw,
                Err(failure) => return Ok(Err(failure)),
            };
            if !self.skip_access_check {
                let check = match cell.fetch(ACCESS_CHECK_SLOT).await {
                    Ok(check) => check,
                    Err(failure) => return Ok(Err(failure)),
                };
                if let Some(failure) = resolver_checker_failure(&check, state.directives.clone()) {
                    return Ok(Err(failure));
                }
            }
            let SlotValue::Raw(raw) = raw else { return Ok(Ok(EngineValue::Null)) };
            if !raw.errors.is_empty() {
                return Ok(Err(FieldErrorsException { errors: raw.errors.clone() }.into()));
            }
            match &raw.engine_result {
                EngineResult::Null => Ok(Ok(EngineValue::Null)),
                EngineResult::Leaf(value) => Ok(Ok(value.clone())),
                EngineResult::List(cells) => {
                    let mut items = Vec::with_capacity(cells.len());
                    for (index, cell) in cells.iter().enumerate() {
                        let path = path.as_ref().map(|path| path.segment(index));
                        match self.read_cell(cell, state, path).await? {
                            Ok(item) => items.push(item),
                            // One bad item spoils the list.
                            Err(failure) => return Ok(Err(failure)),
                        }
                    }
                    Ok(Ok(items.into()))
                }
                EngineResult::Object(object) => {
                    if let Some(failure) = object.resolved_exception().await {
                        return Ok(Err(failure));
                    }
                    if object.is_resolved_to_null()? {
                        return Ok(Ok(EngineValue::Null));
                    }
                    let selections = state.subselections.as_ref().ok_or_else(|| {
                        let message = "Expected subselections for nested ObjectEngineResultImpl";
                        Throwable::from(IllegalArgumentException(message.into()))
                    })?;
                    let data = self.read_object(object, selections, path.as_ref()).await?;
                    Ok(Ok(EngineValue::Object(Arc::new(data))))
                }
            }
        }
        .boxed()
    }
}

/// The selections on a field, if its type can have them.
fn subselections(
    object_type: &GraphQLObjectType,
    field_name: &str,
    selection_name: &str,
    selections: &Arc<dyn EngineSelectionSet>,
) -> Result<Option<Arc<dyn EngineSelectionSet>>, Throwable> {
    let (schema, type_name) = (selections.schema().schema(), &object_type.name);
    let field = schema.type_field(type_name, field_name).map_err(|_| {
        Throwable::from(IllegalArgumentException(format!("Unknown field '{field_name}' on type '{type_name}'")))
    })?;
    if !schema.types.get(field.ty.inner_named_type()).is_some_and(is_composite) {
        return Ok(None);
    }
    selections.selection_set_for_selection(type_name, selection_name).map(Some)
}

fn graphql_name(name: &str) -> Result<Name, Throwable> {
    Name::new(name).map_err(Throwable::from_error)
}
