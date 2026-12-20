//! Access checks: the executor that runs one check, and the factory that provides the checks of a schema.
//!
//! The engine asks the factory once for every field and object type when it is built, and runs the
//! executors while it resolves fields. What a check returns is in `checker_result`.
use std::sync::{Arc, LazyLock};

use apollo_compiler::collections::IndexMap;
use cortenql_errors::throwable::Throwable;
use futures_util::future::BoxFuture;

use crate::api::checker_metadata::CheckerMetadata;
use crate::api::checker_result::CheckerResult;
use crate::api::engine_execution_context::EngineExecutionContext;
use crate::api::engine_object_data::SyncEngineObjectData;
use crate::api::engine_schema::EngineSchema;
use crate::api::required_selection_set::RequiredSelectionSet;
use crate::api::JsonMap;

/// What a checker is attached to. Passed to [`CheckerExecutor::execute`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CheckerType {
    /// The checker guards a field.
    Field,
    /// The checker guards an object type.
    Type,
}

/// The required selections of a checker, by a key of its choice. A key can have no selections.
pub type CheckerSelectionSets = IndexMap<String, Option<Arc<RequiredSelectionSet>>>;

/// An access check on a field or a type.
pub trait CheckerExecutor: Send + Sync {
    /// The selections that the check needs, by a key of its choice.
    fn required_selection_sets(&self) -> &CheckerSelectionSets {
        static EMPTY: LazyLock<CheckerSelectionSets> = LazyLock::new(Default::default);
        &EMPTY
    }
    /// Describes the checker to instrumentation. `None` unless overridden.
    fn checker_metadata(&self) -> Option<&CheckerMetadata> {
        None
    }
    /// Runs the check. `object_data` has the data for the required selections, by the same keys.
    ///
    /// It helps clients to distinguish a check that denied access from one that could not be
    /// performed, so use different errors for them.
    fn execute<'a>(
        &'a self,
        arguments: &'a JsonMap,
        object_data: &'a IndexMap<String, Arc<dyn SyncEngineObjectData>>,
        context: &'a Arc<dyn EngineExecutionContext>,
        checker_type: CheckerType,
    ) -> BoxFuture<'a, Result<CheckerResult, Throwable>>;
}

/// Provides the access checks of a schema. `None` means that no check is needed.
pub trait CheckerExecutorFactory: Send + Sync {
    /// The check for a field of an object type, or `None` if the field needs none.
    /// An `Err` fails the creation of the engine.
    fn checker_executor_for_field(
        &self,
        schema: &EngineSchema,
        type_name: &str,
        field_name: &str,
    ) -> Result<Option<Arc<dyn CheckerExecutor>>, Throwable>;
    /// The check for an object type, or `None` if the type needs none.
    /// An `Err` fails the creation of the engine.
    fn checker_executor_for_type(
        &self,
        schema: &EngineSchema,
        type_name: &str,
    ) -> Result<Option<Arc<dyn CheckerExecutor>>, Throwable>;
}

/// Creates the factory once the schema is known. Closures implement it.
pub trait CheckerExecutorFactoryCreator: Send + Sync {
    /// Creates the factory for `schema`, the full schema of the engine.
    fn create(&self, schema: &EngineSchema) -> Result<Arc<dyn CheckerExecutorFactory>, Throwable>;
}
impl<F> CheckerExecutorFactoryCreator for F
where
    F: Fn(&EngineSchema) -> Result<Arc<dyn CheckerExecutorFactory>, Throwable> + Send + Sync,
{
    fn create(&self, schema: &EngineSchema) -> Result<Arc<dyn CheckerExecutorFactory>, Throwable> {
        self(schema)
    }
}

/// The default, which checks nothing. A deployment that needs access control must replace it.
#[derive(Debug, Clone, Copy, Default)]
pub struct NoOpCheckerExecutorFactory;
impl CheckerExecutorFactory for NoOpCheckerExecutorFactory {
    fn checker_executor_for_field(
        &self,
        _schema: &EngineSchema,
        _type_name: &str,
        _field_name: &str,
    ) -> Result<Option<Arc<dyn CheckerExecutor>>, Throwable> {
        Ok(None)
    }
    fn checker_executor_for_type(
        &self,
        _schema: &EngineSchema,
        _type_name: &str,
    ) -> Result<Option<Arc<dyn CheckerExecutor>>, Throwable> {
        Ok(None)
    }
}
