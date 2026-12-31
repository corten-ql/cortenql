//! [`AccessChecks`]: access checks on fields that only need the request.
use std::sync::Arc;

use crate::api::context::Context;
use crate::api::reflect::{GraphQLType, OutputField};
use apollo_compiler::collections::IndexMap;
use cortenql_engine::api::checker_executor::{CheckerExecutor, CheckerExecutorFactory, CheckerType};
use cortenql_engine::api::checker_result::{CheckerError, CheckerResult, CheckerResultContext};
use cortenql_engine::api::engine_execution_context::EngineExecutionContext;
use cortenql_engine::api::engine_object_data::SyncEngineObjectData;
use cortenql_engine::api::engine_schema::EngineSchema;
use cortenql_engine::api::JsonMap;
use cortenql_errors::error::Error;
use futures_util::future::{ready, BoxFuture, FutureExt};

/// Allows access with `Ok`, and denies it with the error that the client gets.
type Check = Arc<dyn Fn(&Context) -> Result<(), Error> + Send + Sync>;

/// Who may use which field, decided from the request context. For the builder of a service:
///
/// ```no_run
/// # include!(concat!(env!("CARGO_MANIFEST_DIR"), "/testdata/examples.rs"));
/// struct Viewer;
///
/// fn signed_in(ctx: &Context) -> Result<()> {
///     ctx.request_context::<Viewer>().map(|_| ()).ok_or_else(|| Error::message("Sign in first"))
/// }
///
/// fn builder() -> CortenQLBuilder {
///     let checks = AccessChecks::new().field(mutation::CreatePost, signed_in).field(author::Email, signed_in);
///     CortenQL::builder().with_checker_executor_factory(Arc::new(checks))
/// }
/// # fn main() {}
/// ```
///
/// A denied field is null and has the error of the check. It is also denied to a resolver that requires it. A denied
/// mutation does not run. The resolver of any other field can run, but the client does not get its value.
///
/// A check on a field of an interface guards the field in every type that implements the interface. The type can have
/// checks of its own as well.
///
/// For a check that needs the arguments of the field or a service, use
/// [`#[access_check]`](macro@crate::runtime::access_check) in the module that has the field. For one that needs fields of
/// the object or guards a whole type, implement the [`CheckerExecutorFactory`] of the engine.
#[derive(Clone, Default)]
pub struct AccessChecks {
    /// In the order in which they were added.
    fields: Vec<GuardedField>,
}
/// A field with one of its checks.
#[derive(Clone)]
struct GuardedField {
    type_name: &'static str,
    field_name: &'static str,
    check: Check,
}
impl AccessChecks {
    /// Without checks, everything is allowed.
    pub fn new() -> Self {
        Self::default()
    }
    /// Guards the field of an object type or an interface, by its marker such as `mutation::CreatePost`. If a field has
    /// several checks, all of them must allow access, and the first one that does not gives the error.
    pub fn field<F: OutputField>(
        mut self,
        _field: F,
        check: impl Fn(&Context) -> Result<(), Error> + Send + Sync + 'static,
    ) -> Self {
        self.fields.push(GuardedField { type_name: F::Parent::NAME, field_name: F::NAME, check: Arc::new(check) });
        self
    }
}
impl CheckerExecutorFactory for AccessChecks {
    fn checker_executor_for_field(
        &self,
        schema: &EngineSchema,
        type_name: &str,
        field_name: &str,
    ) -> Result<Option<Arc<dyn CheckerExecutor>>, Error> {
        // Values always have an object type, so that is where the checks of its interfaces go.
        let Some(object) = schema.schema().get_object(type_name) else { return Ok(None) };
        let is_type_or_its_interface = |name: &str| {
            name == type_name || object.implements_interfaces.iter().any(|interface| interface.name == name)
        };
        let mut checks = Vec::new();
        for guarded in &self.fields {
            if guarded.field_name == field_name && is_type_or_its_interface(guarded.type_name) {
                checks.push(guarded.check.clone());
            }
        }
        if checks.is_empty() {
            return Ok(None);
        }
        Ok(Some(Arc::new(FieldChecks { checks })))
    }
    fn checker_executor_for_type(&self, _: &EngineSchema, _: &str) -> Result<Option<Arc<dyn CheckerExecutor>>, Error> {
        Ok(None)
    }
}

/// The checks of one field.
struct FieldChecks {
    checks: Vec<Check>,
}
impl CheckerExecutor for FieldChecks {
    fn execute<'a>(
        &'a self,
        _: &'a JsonMap,
        _: &'a IndexMap<String, Arc<dyn SyncEngineObjectData>>,
        context: &'a Arc<dyn EngineExecutionContext>,
        _: CheckerType,
    ) -> BoxFuture<'a, Result<CheckerResult, Error>> {
        let context = Context::from_engine(&**context);
        let result = self.checks.iter().try_for_each(|check| check(&context));
        let denied = |error| CheckerResult::Error(Arc::new(Denied { error }));
        ready(Ok(result.map_or_else(denied, |()| CheckerResult::Success))).boxed()
    }
}

/// The error of a check.
pub(crate) struct Denied {
    pub error: Error,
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
