//! The execution context: what a resolver or a checker can reach while a request executes.
//!
//! The runtime creates one for every resolver call. Module APIs wrap it into their own contexts.
use std::any::Any;
use std::sync::Arc;

use cortenql_errors::throwable::{MessageException, Throwable};
use cortenql_graphql::parsed_selections::FragmentDefinitions;
use futures_util::future::BoxFuture;

use crate::api::batch_execution_context::BatchExecutionContext;
use crate::api::caller::Caller;
use crate::api::engine::Engine;
use crate::api::engine_object_data::{GraphQLObjectType, NodeReference, RootFieldReference, SyncEngineObjectData};
use crate::api::engine_schema::{EngineSchema, FullSchema};
use crate::api::engine_selection_set::{EngineSelectionSet, EngineSelectionSetFactory};
use crate::api::execution_attribution::ExecutionAttribution;
use crate::api::execution_input::RequestContext;
use crate::api::execution_result::ExecutionResult;
use crate::api::global_id_codec::GlobalIDCodec;
use crate::api::options::{CompleteSelectionSetOptions, ResolveSelectionSetOptions};
use crate::api::required_selection_set::RequiredSelectionSet;
use crate::api::resolution_policy::ResolutionPolicy;
use crate::api::resolver_metadata::ResolverType;
use crate::api::JsonMap;

/// What module APIs can reach while a request executes.
///
/// The schemas and factories are shared between requests, the request context belongs to one
/// request, and the [`field_scope`](Self::field_scope) changes from field to field.
pub trait EngineExecutionContext: Any + Send + Sync {
    /// The schema used for planning and execution. It can have fields that clients do not see.
    fn full_schema(&self) -> &FullSchema;
    /// The schema that the client of this engine sees.
    fn scoped_schema(&self) -> &EngineSchema;
    /// The schema that the operation is executed against: the full schema, or the scoped one for an
    /// introspection operation, so that questions about the schema get what the client may see.
    fn active_schema(&self) -> &EngineSchema;
    /// Creates selection sets from text, parsed selections or the field that is being fetched.
    fn engine_selection_set_factory(&self) -> &Arc<dyn EngineSelectionSetFactory>;
    /// Shared by all module APIs, so they can read each other's IDs.
    fn global_id_codec(&self) -> &Arc<dyn GlobalIDCodec>;
    /// The value that the service attached to the request, if any.
    fn request_context(&self) -> Option<&RequestContext>;
    /// The engine that is executing the request.
    fn engine(&self) -> &Arc<dyn Engine>;
    /// Ties this context to the running execution. `None` before execution starts.
    fn execution_handle(&self) -> Option<Arc<dyn ExecutionHandle>>;
    /// The fragments, variables and attribution that apply to the current field.
    fn field_scope(&self) -> &FieldExecutionScope;

    /// Executes selections on a root type and waits for all their fields. Fails with a
    /// `SubqueryExecutionException` before execution starts, if the schema does not have the root
    /// type, or if a field cannot be resolved.
    fn resolve_selection_set<'a>(
        &'a self,
        selection_set: &'a Arc<dyn EngineSelectionSet>,
        options: ResolveSelectionSetOptions,
    ) -> BoxFuture<'a, Result<Arc<dyn SyncEngineObjectData>, Throwable>>;

    /// The part of the selections that the current resolver is responsible for. It stops at fields
    /// and nodes that have their own resolvers.
    fn project_owned_selections(
        &self,
        _selection_set: &Arc<dyn EngineSelectionSet>,
        _resolver_type: ResolverType,
    ) -> Result<Arc<dyn EngineSelectionSet>, Throwable> {
        let message = "Owned selection projection is not available in this engine context";
        Err(MessageException(message.into()).into())
    }

    /// Completes selections on the parent object whose fields are already being resolved, for
    /// example because a resolver requires them. Does not start resolvers itself.
    ///
    /// `arguments` are those of the field, for the variables of the selections. Fails with a
    /// `SubqueryExecutionException` before execution starts.
    fn complete_selection_set<'a>(
        &'a self,
        selection_set: &'a Arc<RequiredSelectionSet>,
        arguments: &'a JsonMap,
        options: CompleteSelectionSetOptions,
    ) -> BoxFuture<'a, Result<ExecutionResult, Throwable>>;

    /// A reference to the node with this serialized global ID. Its fields are resolved by the node
    /// resolver of the type when the engine needs them.
    fn create_node_reference(&self, id: &str, object_type: &GraphQLObjectType) -> Arc<dyn NodeReference>;

    /// A reference to a root field that the engine resolves when it is needed. The path starts at
    /// the query type, such as `["foo", "myRootField"]`.
    fn create_root_field_reference(
        &self,
        root_field_path: Vec<String>,
        object_type: &GraphQLObjectType,
        args: JsonMap,
    ) -> Arc<dyn RootFieldReference>;

    /// Whether a node resolver is registered for the type.
    fn has_modern_node_resolver(&self, type_name: &str) -> bool;

    /// This context if it belongs to a batch. See
    /// [`invocation_context_for`](crate::api::batch_execution_context::invocation_context_for).
    fn as_batch(&self) -> Option<&dyn BatchExecutionContext> {
        None
    }
}

/// Opaque outside the engine. Lets more work join the running execution.
pub trait ExecutionHandle: Any + Send + Sync {}

/// The part of the context that changes while the engine goes through the selections.
#[derive(Debug, Clone, Default)]
pub struct FieldExecutionScope {
    /// The fragments of the current query plan.
    pub fragments: Arc<FragmentDefinitions>,
    /// The coerced variables of the current query plan.
    pub variables: Arc<JsonMap>,
    /// Set by the value of the parent field.
    pub resolution_policy: ResolutionPolicy,
    /// What kind of work this is: an operation, a resolver or a policy check.
    pub attribution: ExecutionAttribution,
    /// Which resolver asked for this work, if any. Do not use this for authorization, because the
    /// engine can reuse a value that was resolved for a different caller.
    pub caller: Option<Caller>,
}
