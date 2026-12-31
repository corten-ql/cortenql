//! What all parts of a request share: the schemas, the resolvers, the settings and the data loaders.
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use apollo_compiler::schema::ComponentName;
use apollo_compiler::Name;
use serde_json::Value as JsonValue;

use crate::api::caller::Caller;
use crate::api::engine_object_data::GraphQLObjectType;
use crate::api::engine_schema::{EngineSchema, FullSchema};
use crate::api::error_reporter::ErrorReporter;
use crate::api::execution_input::RequestContext;
use crate::api::field_resolver_executor::FieldResolverExecutor;
use crate::api::global_id_codec::GlobalIdCodec;
use crate::api::node_resolver_executor::NodeResolverExecutor;
use crate::api::JsonMap;
use crate::runtime::execution::object::Object;
use crate::runtime::execution::subscription::SubscriptionStep;
use crate::runtime::instrumentation::Instrumentation;
use crate::runtime::resolvers::dispatcher::DispatcherRegistry;
use crate::runtime::resolvers::error_handler::FieldErrorHandler;
use crate::runtime::resolvers::loaders::{FieldDataLoader, NodeDataLoader};

/// What all parts of a request share.
pub struct RequestState {
    /// The schema with everything in it. Resolvers work on this one.
    pub full_schema: FullSchema,
    /// The schema that the client of this request sees.
    pub scoped_schema: EngineSchema,
    /// The schema that the operation is executed against, normally the full one.
    pub active_schema: EngineSchema,
    /// The value that the service attached to the request for resolvers, if any.
    pub request_context: Option<RequestContext>,
    /// The resolvers and checkers of fields and nodes.
    pub dispatcher_registry: Arc<DispatcherRegistry>,
    /// The hooks around the request and what it does.
    pub instrumentation: Arc<dyn Instrumentation>,
    /// Turns the failures of fields into errors of the response.
    pub error_handler: Arc<FieldErrorHandler>,
    /// Gets the reports about selected fields that a resolver did not return.
    pub missing_field_reporter: Arc<dyn ErrorReporter>,
    /// Whether a selected field that a resolver did not return is an error of the response. It is reported
    /// either way.
    pub missing_field_errors_enabled: bool,
    /// Whether the response has the whole failure of a field, also what is not for clients. For development.
    pub error_details_enabled: bool,
    /// Whether the client accepts parts of the result later.
    pub incremental_execution_enabled: bool,
    /// What to do with the subscription field, if this executes a subscription.
    pub subscription: Option<Arc<SubscriptionStep>>,
    /// How many bytes the arguments of the operation can take together, where a variable counts for each use.
    pub max_argument_bytes: usize,
    /// How long the operation can take, including its deferred parts.
    pub timeout: Option<Duration>,
    /// Encodes and decodes global IDs.
    pub global_id_codec: Arc<dyn GlobalIdCodec>,
    /// What the request remembers while it runs.
    pub memory: RequestMemory,
}

/// What a request remembers while it runs. The default is empty.
#[derive(Default)]
pub struct RequestMemory {
    /// By the ID of the resolver.
    field_loaders: Mutex<HashMap<String, Arc<FieldDataLoader>>>,
    /// By the name of the node type.
    node_loaders: Mutex<HashMap<String, Arc<NodeDataLoader>>>,
    /// The node resolvers as callers, by the name of the type.
    node_callers: Mutex<HashMap<Name, Arc<Caller>>>,
    /// See [`RequestState::keep`].
    objects: Mutex<Vec<Object>>,
    is_released: AtomicBool,
    /// How many bytes of arguments were copied into the variables of required selections.
    pub copied_argument_bytes: AtomicUsize,
    /// How many operations resolvers started deep within others.
    pub nested_operations: AtomicUsize,
}

impl RequestState {
    /// The loader that batches the calls of a field resolver in this request, created on first use. There is
    /// one per resolver.
    pub fn field_data_loader(&self, resolver: &Arc<dyn FieldResolverExecutor>) -> Arc<FieldDataLoader> {
        let mut loaders = lock(&self.memory.field_loaders);
        let loader = loaders.entry(resolver.resolver_id().to_owned());
        loader.or_insert_with(|| Arc::new(FieldDataLoader::new(resolver.clone()))).clone()
    }
    /// The loader that batches the calls of a node resolver in this request, created on first use. There is
    /// one per node type.
    pub fn node_data_loader(&self, resolver: &Arc<dyn NodeResolverExecutor>) -> Arc<NodeDataLoader> {
        let mut loaders = lock(&self.memory.node_loaders);
        let loader = loaders.entry(resolver.type_name().to_owned());
        loader.or_insert_with(|| Arc::new(NodeDataLoader::new(resolver.clone()))).clone()
    }
    /// Forgets what the data loaders have loaded, since a mutation may have changed it. Loads that are running go on,
    /// and those who wait for them get their results.
    pub fn forget_loaded(&self) {
        lock(&self.memory.field_loaders).clear();
        lock(&self.memory.node_loaders).clear();
    }

    /// The node resolver of a type as the caller of what it executes. `None` if the type has none.
    pub fn node_caller(&self, type_name: &Name) -> Option<Arc<Caller>> {
        let mut callers = lock(&self.memory.node_callers);
        if let Some(caller) = callers.get(type_name) {
            return Some(caller.clone());
        }
        let dispatcher = self.dispatcher_registry.node_resolvers.get(type_name.as_str())?;
        let caller = Arc::new(dispatcher.resolver.metadata().caller(type_name, None));
        callers.insert(type_name.clone(), caller.clone());
        Some(caller)
    }

    /// Whether this is the name of the query type.
    pub fn is_query_type(&self, type_name: &str) -> bool {
        is_named(&self.active_schema.schema().schema_definition.query, type_name)
    }
    /// Whether this is the name of the subscription type.
    pub fn is_subscription_type(&self, type_name: &str) -> bool {
        is_named(&self.active_schema.schema().schema_definition.subscription, type_name)
    }
    /// Whether the fields of this type run one after the other: those of mutations and subscriptions, and of objects
    /// that only group mutations.
    pub fn is_serial(&self, type_name: &str) -> bool {
        is_named(&self.active_schema.schema().schema_definition.mutation, type_name)
            || self.is_subscription_type(type_name)
            || self.full_schema.is_mutation_namespace_type(type_name)
    }

    /// Whether this is `node` or `nodes` of the query type, for an object of a type that the client does not see as a
    /// node. The built-in resolver refuses that to the client, but not to a resolver.
    pub fn asks_for_hidden_node(&self, object_type: &GraphQLObjectType, field_name: &str, arguments: &JsonMap) -> bool {
        let argument = match field_name {
            "node" => "id",
            "nodes" => "ids",
            _ => return false,
        };
        if self.scoped_schema == *self.full_schema || !self.is_query_type(&object_type.name) {
            return false;
        }
        let is_hidden = |id: &JsonValue| {
            let id = id.as_str().and_then(|id| self.global_id_codec.deserialize(id).ok());
            id.is_some_and(|id| !is_node_type(&self.scoped_schema, &id.type_name))
        };
        arguments.get(argument).is_some_and(|ids| match ids {
            JsonValue::Array(ids) => ids.iter().any(is_hidden),
            id => is_hidden(id),
        })
    }

    /// Keeps an object until the request ends: the root of an operation, or one that a `@parent` field in it leads back
    /// to.
    pub fn keep(&self, object: &Object) {
        lock(&self.memory.objects).push(object.clone());
        if self.memory.is_released.load(SeqCst) {
            self.release();
        }
    }
    /// Drops the results and the data loaders. Must be called at the end of a request, because the results can refer to
    /// the request: through a `@parent` field, or if a resolver returned something that has its context.
    pub fn release(&self) {
        self.memory.is_released.store(true, SeqCst);
        let objects = std::mem::take(&mut *lock(&self.memory.objects));
        objects.iter().for_each(Object::clear);
        self.forget_loaded();
    }
}

/// Releases the request when dropped, so also if the request is cancelled.
pub(crate) struct Release {
    pub request: Arc<RequestState>,
}
impl Drop for Release {
    fn drop(&mut self) {
        self.request.release();
    }
}

fn is_named(root: &Option<ComponentName>, type_name: &str) -> bool {
    root.as_ref().is_some_and(|root| root.name == type_name)
}

/// Whether the schema has an object type with this name that implements `Node`.
pub fn is_node_type(schema: &EngineSchema, type_name: &str) -> bool {
    let object_type = schema.schema().get_object(type_name);
    object_type.is_some_and(|it| it.implements_interfaces.iter().any(|interface| interface.name == "Node"))
}

/// Locks even if another thread panicked while it held the lock.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}
