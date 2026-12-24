//! The engine as the service and tenant APIs see it: it executes operations, and selections for resolvers.
//!
//! `wiring::engine_impl` has the implementation. A resolver reaches its engine through the
//! `EngineExecutionContext`.
use std::sync::Arc;

use cortenql_errors::throwable::Throwable;
use futures_util::future::BoxFuture;

use crate::api::engine_execution_context::ExecutionHandle;
use crate::api::engine_object_data::{EngineObjectData, SyncEngineObjectData};
use crate::api::engine_schema::EngineSchema;
use crate::api::engine_selection_set::EngineSelectionSet;
use crate::api::execution_result::EngineExecutionResult;
use crate::api::options::{ResolveRootFieldReferenceOptions, ResolveSelectionSetOptions};
use crate::api::{ExecutionInput, JsonMap};

/// Executes GraphQL operations against a schema.
pub trait Engine: Send + Sync {
    /// The schema that clients of this engine see. Operations are validated against it.
    fn schema(&self) -> &EngineSchema;

    /// Whether [`execute`](Self::execute) can return an incremental result.
    fn supports_incremental_execution(&self) -> bool {
        false
    }

    /// Executes an operation. With `incremental_execution`, there can be several results: parts marked with `@defer`
    /// can arrive later, and a subscription gives a result for each event.
    ///
    /// Otherwise there is one complete result, as if there were no `@defer`. That of a subscription is an error, and
    /// its resolver is not called.
    fn execute(
        &self,
        execution_input: ExecutionInput,
        incremental_execution: bool,
    ) -> BoxFuture<'_, Result<EngineExecutionResult, Throwable>>;

    /// Executes selections for a resolver and waits for all their fields.
    /// Failures are `SubqueryExecutionException`s.
    fn resolve_selection_set<'a>(
        &'a self,
        execution_handle: &'a Arc<dyn ExecutionHandle>,
        selection_set: &'a Arc<dyn EngineSelectionSet>,
        options: ResolveSelectionSetOptions,
    ) -> BoxFuture<'a, Result<Arc<dyn SyncEngineObjectData>, Throwable>>;

    /// Resolves the object at a path from the query type, such as `["fooFactory", "create"]`, and
    /// returns what its resolver returned, or `None` for null.
    ///
    /// The selections are only passed to the resolver, in case it is selective. They are not resolved.
    fn resolve_root_field_reference<'a>(
        &'a self,
        execution_handle: &'a Arc<dyn ExecutionHandle>,
        root_field_path: &'a [String],
        arguments: &'a JsonMap,
        selection_set: &'a Arc<dyn EngineSelectionSet>,
        options: ResolveRootFieldReferenceOptions,
    ) -> BoxFuture<'a, Result<Option<Arc<dyn EngineObjectData>>, Throwable>>;
}

/// The root type that a resolver executes selections on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum OperationType {
    /// Selections on the query type.
    #[default]
    Query,
    /// Selections on the mutation type.
    Mutation,
}
