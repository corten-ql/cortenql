//! References that a resolver can return instead of an object, and how they are loaded.
//!
//! A reference only says where the object comes from: from the resolver of a node, or from a root field. It never changes,
//! so a resolver can keep it and return it again, also for other requests. `field_resolver` loads the object with the
//! selections of the field, and keeps it in the `ObjectEngineResult` of the place.
use std::any::Any;
use std::sync::Arc;

use cortenql_errors::error::Error;
use futures_util::future::{join_all, ready, BoxFuture, FutureExt};

use crate::api::caller::Caller;
use crate::api::engine_execution_context::{EngineExecutionContext, FieldExecutionScope};
use crate::api::engine_object_data::{EngineObject, EngineObjectData, GraphQLObjectType};
use crate::api::engine_selection_set::EngineSelectionSet;
use crate::api::engine_value::EngineValue;
use crate::api::JsonMap;
use crate::runtime::execution::context::StandardExecutionContext;
use crate::runtime::execution::field_helpers::internal_error;
use crate::runtime::execution::parameters::{too_many_operations, MAX_OPERATION_DEPTH};
use crate::runtime::resolvers::dispatcher::DispatcherRegistry;
use crate::runtime::resolvers::loaders::NodeResolverDispatcher;

/// Shared object data of any kind.
type ObjectData = Arc<dyn EngineObjectData>;

/// An object that the engine has to load before its fields can be read.
#[derive(Clone)]
pub enum LazyEngineObjectData {
    /// A node, to be loaded by the node resolver of its type.
    Node(Arc<NodeReference>),
    /// The value of a root field, to be loaded by executing that field.
    RootField(Arc<RootFieldReference>),
}
impl LazyEngineObjectData {
    /// The reference that object data is, if it is one of this engine's. `None` for loaded objects.
    pub fn of(data: &ObjectData) -> Option<Self> {
        let data: Arc<dyn Any + Send + Sync> = data.clone();
        match data.downcast() {
            Ok(node) => Some(Self::Node(node)),
            Err(data) => data.downcast().ok().map(Self::RootField),
        }
    }
    /// The reference as object data.
    pub fn data(self) -> ObjectData {
        match self {
            Self::Node(node) => node,
            Self::RootField(reference) => reference,
        }
    }
    /// Loads the object for these selections. `None` if it turns out to be null, which only a root field can be.
    pub async fn load(
        &self,
        selections: &Arc<dyn EngineSelectionSet>,
        context: &StandardExecutionContext,
    ) -> Result<Option<LoadedObject>, Error> {
        follow(self.clone().data(), Vec::new(), selections, context).await
    }
    /// Whether both lead to the same object.
    fn is_same(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Node(a), Self::Node(b)) => a.object_type.name == b.object_type.name && a.id == b.id,
            (Self::RootField(a), Self::RootField(b)) => a.root_field_path == b.root_field_path && a.args == b.args,
            _ => false,
        }
    }
}

/// What a reference leads to.
#[derive(Clone)]
pub struct LoadedObject {
    /// The object that the last resolver returned.
    pub data: ObjectData,
    /// The first node on the way there, if any. The `id` is read from it, since the object does not need to have it.
    pub node: Option<Arc<NodeReference>>,
}
impl LoadedObject {
    /// What this field is read from.
    pub fn source_of(self, field_name: &str) -> ObjectData {
        match self.node {
            Some(node) if field_name == "id" => node,
            _ => self.data,
        }
    }
}

/// Loads what `data` leads to, until there is an object. `seen` are the references that led to `data`.
///
/// Fails if they lead in a circle, never end, or lead from a node to null.
async fn follow(
    mut data: ObjectData,
    mut seen: Vec<LazyEngineObjectData>,
    selections: &Arc<dyn EngineSelectionSet>,
    context: &StandardExecutionContext,
) -> Result<Option<LoadedObject>, Error> {
    let mut context = context.clone();
    while let Some(reference) = LazyEngineObjectData::of(&data) {
        if seen.iter().any(|earlier| earlier.is_same(&reference)) {
            return Err(leads_to_itself(&reference));
        }
        if seen.len() == MAX_OPERATION_DEPTH {
            return Err(too_many_operations(MAX_OPERATION_DEPTH));
        }
        seen.push(reference.clone());
        data = match reference {
            LazyEngineObjectData::Node(node) => {
                context = node.resolver_context(&context);
                node.call_resolver(selections, &context).await?
            }
            LazyEngineObjectData::RootField(reference) => match reference.resolve(selections, &context).await? {
                Some(data) => data,
                None => return null_after(&seen),
            },
        };
    }
    Ok(Some(LoadedObject { data, node: first_node(&seen).cloned() }))
}
/// The first of these references that is a node.
fn first_node(references: &[LazyEngineObjectData]) -> Option<&Arc<NodeReference>> {
    references.iter().find_map(|reference| match reference {
        LazyEngineObjectData::Node(node) => Some(node),
        LazyEngineObjectData::RootField(_) => None,
    })
}
/// The outcome if the last of these references leads to null. A node cannot be null.
fn null_after(seen: &[LazyEngineObjectData]) -> Result<Option<LoadedObject>, Error> {
    match first_node(seen) {
        Some(node) => Err(node.returned("a null lazy object reference")),
        None => Ok(None),
    }
}
fn leads_to_itself(reference: &LazyEngineObjectData) -> Error {
    match reference {
        LazyEngineObjectData::Node(node) => node.returned("a cycle of lazy object references"),
        LazyEngineObjectData::RootField(reference) => {
            let path = reference.root_field_path.join(".");
            Error::message(format!("The reference to the root field `{path}` leads to itself"))
        }
    }
}

/// The object that a value stands for, if it is one. References made by this engine are objects too.
pub fn as_object_data(value: &EngineValue) -> Option<ObjectData> {
    match value {
        EngineValue::Object(data) => Some(data.clone()),
        EngineValue::NodeReference(node) => Some(node.clone()),
        EngineValue::RootFieldReference(reference) => Some(reference.clone()),
        _ => None,
    }
}

/// The reference to a node that a value is, if it is one.
pub fn as_node(value: &EngineValue) -> Option<&NodeReference> {
    match value {
        EngineValue::NodeReference(node) => Some(node),
        EngineValue::Object(data) => as_node_reference(data),
        _ => None,
    }
}
/// The reference to a node that object data is, if it is one.
pub fn as_node_reference(data: &ObjectData) -> Option<&NodeReference> {
    let data: &dyn Any = &**data;
    data.downcast_ref()
}

/// A node whose fields come from its node resolver. Only the `id` can be read from the reference.
pub struct NodeReference {
    /// The id that the node resolver is called with.
    pub id: String,
    object_type: GraphQLObjectType,
    /// Where the node resolver of the type is looked up.
    registry: Arc<DispatcherRegistry>,
    /// The resolver that created the reference.
    caller: Option<Arc<Caller>>,
}

impl NodeReference {
    /// A reference to the node with this id.
    pub fn new(
        id: &str,
        object_type: GraphQLObjectType,
        registry: Arc<DispatcherRegistry>,
        caller: Option<Arc<Caller>>,
    ) -> Self {
        Self { id: id.to_owned(), object_type, registry, caller }
    }

    /// Loads several nodes of the same place, with the results in their order. The resolver gets all of them at once, so
    /// it must be batching.
    pub async fn resolve_all(
        nodes: &[Arc<Self>],
        selections: &Arc<dyn EngineSelectionSet>,
        context: &StandardExecutionContext,
    ) -> Vec<Result<ObjectData, Error>> {
        let Some(first) = nodes.first() else { return Vec::new() };
        let load = |data: ObjectData, seen: Vec<LazyEngineObjectData>| async move {
            let loaded = follow(data, seen, selections, context).await?;
            loaded.map(|loaded| loaded.data).ok_or_else(|| internal_error("A node cannot be null"))
        };
        let is_like_first =
            |node: &Arc<Self>| node.object_type.name == first.object_type.name && node.caller == first.caller;
        let resolver = first.resolver().ok().filter(|_| nodes.iter().all(is_like_first));
        let Some(resolver) = resolver else {
            return join_all(nodes.iter().map(|node| load(node.clone(), Vec::new()))).await;
        };
        let shared: Arc<dyn EngineExecutionContext> = Arc::new(first.resolver_context(context));
        let ids = nodes.iter().map(|node| node.id.as_str());
        let loaded = resolver.resolve_all(ids, selections, &shared).await;
        let results = nodes.iter().zip(loaded).map(|(node, data)| async move {
            // It can be another reference.
            load(data?, vec![LazyEngineObjectData::Node(node.clone())]).await
        });
        join_all(results).await
    }

    /// What the node resolver of the type returns, which can be another reference. Fails if the type has none.
    async fn call_resolver(
        &self,
        selections: &Arc<dyn EngineSelectionSet>,
        context: &StandardExecutionContext,
    ) -> Result<ObjectData, Error> {
        let shared: Arc<dyn EngineExecutionContext> = Arc::new(context.clone());
        self.resolver()?.resolve(&self.id, selections.clone(), &shared).await
    }
    fn resolver(&self) -> Result<&Arc<NodeResolverDispatcher>, Error> {
        let type_name = &self.object_type.name;
        let resolver = self.registry.node_resolvers.get(type_name.as_str());
        resolver.ok_or_else(|| Error::message(format!("No node resolver found for type {type_name}")))
    }
    /// The context for the node resolver, with the creator of the reference as the caller.
    fn resolver_context(&self, context: &StandardExecutionContext) -> StandardExecutionContext {
        let field_scope = FieldExecutionScope { caller: self.caller.clone(), ..context.field_scope().clone() };
        let mut context = context.clone().with_field_scope(field_scope);
        context.current_resolver = context.request.node_caller(&self.object_type.name);
        context
    }
    /// The error for a node resolver that returned something wrong.
    fn returned(&self, what: &str) -> Error {
        Error::message(format!("Node resolver for {}({}) returned {what}", self.object_type.name, self.id))
    }
}
impl EngineObject for NodeReference {
    fn object_type(&self) -> &GraphQLObjectType {
        &self.object_type
    }
}
impl EngineObjectData for NodeReference {
    fn fetch<'a>(&'a self, selection: &'a str) -> BoxFuture<'a, Result<EngineValue, Error>> {
        ready(match selection {
            "id" => Ok(EngineValue::Scalar(self.id.as_str().into())),
            _ => Err(not_loaded(self, selection)),
        })
        .boxed()
    }
    fn fetch_selections(&self) -> BoxFuture<'_, Result<Vec<String>, Error>> {
        ready(Ok(vec!["id".to_owned()])).boxed()
    }
}

/// An object that is the value of a root field. Nothing can be read from the reference.
pub struct RootFieldReference {
    /// The names from the query type to the field, such as `["_factories", "translatedText", "create"]`.
    pub root_field_path: Vec<String>,
    object_type: GraphQLObjectType,
    /// The arguments of the field.
    args: JsonMap,
    /// The resolver that created the reference.
    caller: Option<Arc<Caller>>,
}

impl RootFieldReference {
    /// A reference to the value of a root field.
    pub fn new(
        root_field_path: Vec<String>,
        object_type: GraphQLObjectType,
        args: JsonMap,
        caller: Option<Arc<Caller>>,
    ) -> Self {
        Self { root_field_path, object_type, args, caller }
    }

    /// What the root field gives, which can be another reference. `None` if it is null. The request resolves the field
    /// once for all places, or once for each selection if the resolver is selective.
    async fn resolve(
        &self,
        selections: &Arc<dyn EngineSelectionSet>,
        context: &StandardExecutionContext,
    ) -> Result<Option<ObjectData>, Error> {
        let (path, caller) = (&self.root_field_path, self.caller.clone());
        context.resolve_root_field_reference(path, &self.args, selections, caller).await
    }
}
impl EngineObject for RootFieldReference {
    fn object_type(&self) -> &GraphQLObjectType {
        &self.object_type
    }
}
impl EngineObjectData for RootFieldReference {
    fn fetch<'a>(&'a self, selection: &'a str) -> BoxFuture<'a, Result<EngineValue, Error>> {
        ready(Err(not_loaded(self, selection))).boxed()
    }
    fn fetch_selections(&self) -> BoxFuture<'_, Result<Vec<String>, Error>> {
        ready(Ok(Vec::new())).boxed()
    }
}

/// The error for reading a field from the reference and not from the object that it leads to.
fn not_loaded(reference: &dyn EngineObject, selection: &str) -> Error {
    let type_name = &reference.object_type().name;
    Error::message(format!("`{selection}` cannot be read from a reference to {type_name}, which is not loaded"))
}
