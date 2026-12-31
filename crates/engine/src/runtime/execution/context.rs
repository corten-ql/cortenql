//! What module code can reach while the request executes.
//!
//! `StandardExecutionContext` is the `EngineExecutionContext` that resolvers and access checks get: the request, and
//! the [`Place`] in it that the context was made for.
use std::any::Any;
use std::collections::HashMap;
use std::sync::{Arc, OnceLock};

use cortenql_errors::error::Error;
use futures_util::future::{BoxFuture, FutureExt};

use crate::api::batch_execution_context::BatchSelector;
use crate::api::caller::Caller;
use crate::api::engine_execution_context::{EngineExecutionContext, FieldExecutionScope};
use crate::api::engine_object_data::{GraphQLObjectType, SyncEngineObjectData};
use crate::api::engine_schema::{EngineSchema, FullSchema};
use crate::api::engine_selection_set::EngineSelectionSet;
use crate::api::errors::SubqueryExecutionError;
use crate::api::execution_attribution::ExecutionAttribution;
use crate::api::execution_input::RequestContext;
use crate::api::field_resolver_executor::FieldSelector;
use crate::api::global_id_codec::GlobalIdCodec;
use crate::api::node_resolver_executor::NodeSelector;
use crate::api::options::ResolveSelectionSetOptions;
use crate::api::resolver_metadata::ResolverType;
use crate::api::result_path::ResultPath;
use crate::api::JsonMap;
use crate::dataloader::loader::CallId;
use crate::runtime::execution::demand::{Asker, Origin};
use crate::runtime::execution::nested;
use crate::runtime::execution::operation::Operation;
use crate::runtime::execution::reference::{NodeReference, RootFieldReference};
use crate::runtime::execution::request::RequestState;
use crate::runtime::select::project_owned_selections;

/// The place in an operation that a context is for.
#[derive(Clone)]
pub struct Place {
    /// The operation.
    pub operation: Arc<Operation>,
    /// Where the selection of the field comes from.
    pub origin: Arc<Origin>,
    /// The resolver that is responsible for the object that the field is on, or that asked for the field.
    pub caller: Option<Arc<Caller>>,
    /// Whether the field is one of a mutation or a subscription.
    pub is_serial: bool,
}

/// The `EngineExecutionContext` of this engine.
///
/// Upstream has a wrapper that adds the inputs of a batch. Here these are an optional part of the same
/// context. Cheap to clone.
#[derive(Clone)]
pub struct StandardExecutionContext {
    /// The request that this context belongs to.
    pub request: Arc<RequestState>,
    /// The place of the execution that this context is for. `None` before execution starts; then the
    /// methods that execute selections fail.
    pub place: Option<Place>,
    /// The resolver that uses this context. References that it creates remember it.
    pub current_resolver: Option<Arc<Caller>>,
    /// The field that this context is for, if any.
    pub field_path: Option<ResultPath>,
    /// Set for the context of a batch: the contexts of its inputs.
    batch: Option<Arc<BatchContexts>>,
    /// The call of the resolver that has this context, once it is made. What the resolver executes is for that call.
    pub(crate) call: OnceLock<CallId>,
    /// The scope that was set, or else the one of the parameters, computed when first asked for.
    field_scope: OnceLock<FieldExecutionScope>,
}

/// The contexts that the inputs of a batch came from.
#[derive(Default)]
pub struct BatchContexts {
    /// The context of each input of a field resolver.
    pub fields: HashMap<Arc<FieldSelector>, Arc<dyn EngineExecutionContext>>,
    /// The context of each input of a node resolver.
    pub nodes: HashMap<NodeSelector, Arc<dyn EngineExecutionContext>>,
    /// The context of all inputs, if they have the same one.
    pub shared: Option<Arc<dyn EngineExecutionContext>>,
}

impl StandardExecutionContext {
    /// A context for a request whose execution has not started.
    pub fn new(request: Arc<RequestState>) -> Self {
        Self {
            request,
            place: None,
            current_resolver: None,
            field_path: None,
            batch: None,
            call: OnceLock::new(),
            field_scope: OnceLock::new(),
        }
    }
    /// A context for a place of the execution.
    pub fn at(place: Place) -> Self {
        Self { place: Some(place.clone()), ..Self::new(place.operation.request.clone()) }
    }
    /// The implementation behind a context. Fails for a context that is not from this engine.
    pub fn of(context: &Arc<dyn EngineExecutionContext>) -> Result<&Self, Error> {
        let context: &dyn Any = &**context;
        context
            .downcast_ref()
            .ok_or_else(|| Error::message("The EngineExecutionContext does not belong to this engine"))
    }

    /// Sets the resolver that uses this context.
    #[must_use]
    pub fn with_resolver(mut self, resolver: Arc<Caller>) -> Self {
        self.current_resolver = Some(resolver);
        self
    }
    /// Replaces the scope that the parameters would give.
    #[must_use]
    pub fn with_field_scope(mut self, field_scope: FieldExecutionScope) -> Self {
        self.field_scope = OnceLock::from(field_scope);
        self
    }
    /// Changes what kind of work the context stands for, and keeps the rest of its scope.
    #[must_use]
    pub fn with_attribution(self, attribution: ExecutionAttribution) -> Self {
        let field_scope = FieldExecutionScope { attribution, ..self.field_scope().clone() };
        self.with_field_scope(field_scope)
    }
    /// A context for a call that resolves a batch. `contexts` are those of its inputs.
    ///
    /// The inputs can be from different fields, so nothing here may be specific to one of them: the result
    /// has no resolver or field path, and a default scope.
    #[must_use]
    pub fn for_batch(&self, contexts: BatchContexts) -> Self {
        let batch = Self { place: self.place.clone(), ..Self::new(self.request.clone()) };
        Self { batch: Some(Arc::new(contexts)), ..batch.with_field_scope(FieldExecutionScope::default()) }
    }

    /// The same context, but what it executes goes on if the part of the request that it is from is cancelled.
    #[must_use]
    pub fn outside_of_part(mut self) -> Self {
        if let Some(place) = &mut self.place {
            place.operation = place.operation.outside_of_part();
        }
        self
    }

    /// The name of the operation of the client, if it has one. `None` before execution starts.
    pub fn operation_name(&self) -> Option<&str> {
        self.place.as_ref()?.operation.client_name.as_deref()
    }
    /// How many operations this is within.
    pub fn operation_depth(&self) -> usize {
        self.place.as_ref().map_or(0, |place| place.operation.depth)
    }
    /// Whether the client asks for the field of this context, and not a resolver or an access check.
    pub fn is_from_client(&self) -> bool {
        self.place.as_ref().is_some_and(|place| place.origin.asker == Asker::Client)
    }
    /// The place of the execution. Fails with a `SubqueryExecutionError` before execution starts.
    pub fn require_place(&self) -> Result<&Place, Error> {
        self.place.as_ref().ok_or_else(|| SubqueryExecutionError::invalid_execution_handle().into())
    }
}

/// Counts the operations within operations in the metric `cortenql.subquery.execution`, by whether they
/// succeeded.
pub async fn counted<T>(operation: BoxFuture<'_, Result<T, Error>>) -> Result<T, Error> {
    let result = operation.await;
    metrics::counter!("cortenql.subquery.execution", "success" => result.is_ok().to_string()).increment(1);
    result
}

impl EngineExecutionContext for StandardExecutionContext {
    fn full_schema(&self) -> &FullSchema {
        &self.request.full_schema
    }
    fn scoped_schema(&self) -> &EngineSchema {
        &self.request.scoped_schema
    }
    fn active_schema(&self) -> &EngineSchema {
        &self.request.active_schema
    }
    fn global_id_codec(&self) -> &Arc<dyn GlobalIdCodec> {
        &self.request.global_id_codec
    }
    fn request_context(&self) -> Option<&RequestContext> {
        self.request.request_context.as_ref()
    }
    fn field_scope(&self) -> &FieldExecutionScope {
        let scope = || {
            let Some(place) = &self.place else { return FieldExecutionScope::default() };
            FieldExecutionScope {
                fragments: place.origin.fragments.clone(),
                variables: place.origin.variables.clone().unwrap_or_default(),
                attribution: place.origin.attribution.clone(),
                caller: place.caller.clone(),
            }
        };
        self.field_scope.get_or_init(scope)
    }

    fn resolve_selection_set<'a>(
        &'a self,
        selection_set: &'a Arc<dyn EngineSelectionSet>,
        options: ResolveSelectionSetOptions,
    ) -> BoxFuture<'a, Result<Arc<dyn SyncEngineObjectData>, Error>> {
        async move {
            self.require_place()?;
            let options = ResolveSelectionSetOptions { attribution: self.field_scope().attribution.clone(), ..options };
            counted(nested::resolve_selections(self, selection_set, options).boxed()).await
        }
        .boxed()
    }

    fn project_owned_selections(
        &self,
        selection_set: &Arc<dyn EngineSelectionSet>,
        resolver_type: ResolverType,
    ) -> Result<Arc<dyn EngineSelectionSet>, Error> {
        project_owned_selections(selection_set, &self.request.dispatcher_registry, resolver_type)
    }

    fn create_node_reference(&self, id: &str, object_type: &GraphQLObjectType) -> Arc<NodeReference> {
        Arc::new(NodeReference::new(id, object_type.clone(), self.current_resolver.clone()))
    }

    fn create_root_field_reference(
        &self,
        root_field_path: Vec<String>,
        object_type: &GraphQLObjectType,
        args: JsonMap,
    ) -> Arc<RootFieldReference> {
        let caller = self.current_resolver.clone();
        Arc::new(RootFieldReference::new(root_field_path, object_type.clone(), args, caller))
    }

    fn context_of_input(&self, selector: BatchSelector<'_>) -> Result<Option<Arc<dyn EngineExecutionContext>>, Error> {
        let Some(batch) = &self.batch else { return Ok(None) };
        if batch.shared.is_some() {
            return Ok(batch.shared.clone());
        }
        let context = match selector {
            // An `Arc` is looked up by what is in it.
            BatchSelector::Field(selector) => batch.fields.get(selector),
            BatchSelector::Node(selector) => batch.nodes.get(selector),
        };
        let missing = || Error::message("No invocation context was captured for the selector");
        Ok(Some(context.cloned().ok_or_else(missing)?))
    }
}
