//! [`ModuleAccessCheck`]: a function with `#[access_check]`, as the engine sees it.
use std::sync::Arc;

use apollo_compiler::collections::IndexMap;
use cortenql_engine::api::checker_executor::{CheckerExecutor, CheckerExecutorFactory, CheckerType};
use cortenql_engine::api::checker_result::CheckerResult;
use cortenql_engine::api::engine_execution_context::EngineExecutionContext;
use cortenql_engine::api::engine_object_data::SyncEngineObjectData;
use cortenql_engine::api::engine_schema::EngineSchema;
use cortenql_engine::api::JsonMap;
use cortenql_errors::error::Error;
use futures_util::future::{BoxFuture, FutureExt};

use crate::api::context::Context;
use crate::runtime::access_checks::Denied;

/// Calls the function with the arguments of the field. An error denies access.
pub(crate) type CheckFunction =
    Arc<dyn Fn(Context, Arc<JsonMap>) -> BoxFuture<'static, Result<(), Error>> + Send + Sync>;

/// Gives the engine the check when it asks for the one of this field.
#[derive(Clone)]
pub(crate) struct ModuleAccessCheck {
    pub type_name: &'static str,
    pub field_name: &'static str,
    pub function: CheckFunction,
}
impl CheckerExecutorFactory for ModuleAccessCheck {
    fn checker_executor_for_field(
        &self,
        _: &EngineSchema,
        type_name: &str,
        field_name: &str,
    ) -> Result<Option<Arc<dyn CheckerExecutor>>, Error> {
        if self.type_name != type_name || self.field_name != field_name {
            return Ok(None);
        }
        Ok(Some(Arc::new(Executor { function: self.function.clone() })))
    }
    fn checker_executor_for_type(&self, _: &EngineSchema, _: &str) -> Result<Option<Arc<dyn CheckerExecutor>>, Error> {
        Ok(None)
    }
}

/// Runs the function.
struct Executor {
    function: CheckFunction,
}
impl CheckerExecutor for Executor {
    fn execute<'a>(
        &'a self,
        arguments: &'a JsonMap,
        _: &'a IndexMap<String, Arc<dyn SyncEngineObjectData>>,
        context: &'a Arc<dyn EngineExecutionContext>,
        _: CheckerType,
    ) -> BoxFuture<'a, Result<CheckerResult, Error>> {
        async move {
            let context = Context::from_engine(&**context);
            let result = (self.function)(context, Arc::new(arguments.clone())).await;
            let denied = |error| CheckerResult::Error(Arc::new(Denied { error }));
            Ok(result.map_or_else(denied, |()| CheckerResult::Success))
        }
        .boxed()
    }
}
