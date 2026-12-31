//! [`ModuleAccessCheck`]: a function with `#[access_check]`, as the engine sees it.
use std::sync::Arc;

use apollo_compiler::collections::IndexMap;
use cortenql_engine::api::checker_executor::{
    CheckerExecutor, CheckerExecutorFactory, CheckerSelectionSets, CheckerType,
};
use cortenql_engine::api::checker_result::{CheckerError, CheckerResult, CheckerResultContext};
use cortenql_engine::api::engine_execution_context::EngineExecutionContext;
use cortenql_engine::api::engine_object_data::SyncEngineObjectData;
use cortenql_engine::api::engine_schema::EngineSchema;
use cortenql_engine::api::required_selection_set::RequiredSelectionSet;
use cortenql_engine::api::JsonMap;
use cortenql_errors::error::{Error, InvalidArgumentError};
use cortenql_graphql::parsed_selections::FragmentDefinitions;
use futures_util::future::{BoxFuture, FutureExt};

use crate::api::access_check::CheckedObject;
use crate::api::context::Context;
use crate::runtime::field_executor::parse_requirement;

/// Calls the function with the object and the arguments of the field. An error denies access.
pub(crate) type CheckFunction =
    Arc<dyn Fn(CheckedObject, Arc<JsonMap>) -> BoxFuture<'static, Result<(), Error>> + Send + Sync>;

/// An access check as `#[access_check]` registers it.
#[derive(Clone)]
pub(crate) struct AddedAccessCheck {
    /// The path of the function, for messages.
    pub name: &'static str,
    pub type_name: &'static str,
    /// `None` if the check is for the whole type.
    pub field_name: Option<&'static str>,
    /// The fields of the object that the check requires. Blank if it requires none.
    pub object: &'static str,
    pub function: CheckFunction,
}
impl AddedAccessCheck {
    /// Parses what the check requires, which can use the named fragments of the module.
    pub fn parse(self, fragments: &FragmentDefinitions) -> Result<ModuleAccessCheck, Error> {
        let mut required = CheckerSelectionSets::default();
        if !self.object.trim().is_empty() {
            let selections = parse_requirement(self.type_name, false, self.object, fragments).map_err(|error| {
                let message = format!("What the access check {} requires is not valid: {error}", self.name);
                InvalidArgumentError(message)
            })?;
            let selections = RequiredSelectionSet::new(selections, vec![], true)?;
            required.insert(OBJECT.to_owned(), Some(Arc::new(selections)));
        }
        Ok(ModuleAccessCheck { check: self, required })
    }
}

/// The key of the only selections that such a check can have.
const OBJECT: &str = "object";

/// An access check with what it requires, for the engine.
#[derive(Clone)]
pub(crate) struct ModuleAccessCheck {
    check: AddedAccessCheck,
    required: CheckerSelectionSets,
}
/// Gives the engine the check when it asks for the one of this field or type.
impl CheckerExecutorFactory for ModuleAccessCheck {
    fn checker_executor_for_field(
        &self,
        _: &EngineSchema,
        type_name: &str,
        field_name: &str,
    ) -> Result<Option<Arc<dyn CheckerExecutor>>, Error> {
        let is_guarded = self.check.type_name == type_name && self.check.field_name == Some(field_name);
        Ok(is_guarded.then(|| Arc::new(self.clone()) as _))
    }
    fn checker_executor_for_type(
        &self,
        _: &EngineSchema,
        type_name: &str,
    ) -> Result<Option<Arc<dyn CheckerExecutor>>, Error> {
        let is_guarded = self.check.type_name == type_name && self.check.field_name.is_none();
        Ok(is_guarded.then(|| Arc::new(self.clone()) as _))
    }
}
/// Calls the function.
impl CheckerExecutor for ModuleAccessCheck {
    fn required_selection_sets(&self) -> &CheckerSelectionSets {
        &self.required
    }
    fn execute<'a>(
        &'a self,
        arguments: &'a JsonMap,
        object_data: &'a IndexMap<String, Arc<dyn SyncEngineObjectData>>,
        context: &'a Arc<dyn EngineExecutionContext>,
        _: CheckerType,
    ) -> BoxFuture<'a, Result<CheckerResult, Error>> {
        async move {
            let context = Context::for_access_check(&**context);
            let object = CheckedObject { context, required: object_data.get(OBJECT).cloned() };
            let result = (self.check.function)(object, Arc::new(arguments.clone())).await;
            let denied = |error| CheckerResult::Error(Arc::new(Denied { error }));
            Ok(result.map_or_else(denied, |()| CheckerResult::Success))
        }
        .boxed()
    }
}

/// The error of a check.
struct Denied {
    error: Error,
}
impl CheckerError for Denied {
    fn error(&self) -> Error {
        self.error.clone()
    }
    fn is_error_for_resolver(&self, _: &CheckerResultContext) -> bool {
        true
    }
    fn combine(self: Arc<Self>, field_result: Arc<dyn CheckerError>) -> Arc<dyn CheckerError> {
        field_result
    }
}
