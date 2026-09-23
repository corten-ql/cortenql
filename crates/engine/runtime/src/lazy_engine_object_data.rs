//! Objects that a resolver can return before they are resolved.
use std::any::Any;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use futures_util::future::{ready, BoxFuture, FutureExt};
use vd_engine_api::caller::Caller;
use vd_engine_api::engine_execution_context::{EngineExecutionContext, FieldExecutionScope};
use vd_engine_api::engine_object_data::{
    EngineObject, EngineObjectData, GraphQLObjectType, NodeEngineObjectData, NodeReference, RootFieldReference,
};
use vd_engine_api::engine_selection_set::EngineSelectionSet;
use vd_engine_api::engine_value::EngineValue;
use vd_engine_api::JsonMap;
use vd_shared_deferred::deferred::CompletableDeferred;
use vd_shared_deferred::job::cancellation;
use vd_shared_errors::throwable::{IllegalStateException, Throwable};

use crate::dispatcher::DispatcherRegistry;
use crate::engine_execution_context::EngineExecutionContextImpl;

type ObjectData = Arc<dyn EngineObjectData>;

/// An object that the engine has to resolve before its fields can be read.
#[derive(Clone)]
pub enum LazyEngineObjectData {
    Node(Arc<NodeEngineObjectDataImpl>),
    RootField(Arc<ObjectRootFieldReference>),
}
impl LazyEngineObjectData {
    pub fn of(data: &ObjectData) -> Option<Self> {
        let data: Arc<dyn Any + Send + Sync> = data.clone();
        match data.downcast() {
            Ok(node) => Some(Self::Node(node)),
            Err(data) => data.downcast().ok().map(Self::RootField),
        }
    }
    /// `None` if the object turns out to be null.
    pub fn resolve_data<'a>(
        &'a self,
        selections: &'a Arc<dyn EngineSelectionSet>,
        context: &'a EngineExecutionContextImpl,
    ) -> BoxFuture<'a, Result<Option<ObjectData>, Throwable>> {
        match self {
            Self::Node(node) => async move { node.resolve_data(selections, context).await.map(Some) }.boxed(),
            Self::RootField(reference) => reference.resolve_data(selections, context).boxed(),
        }
    }
}

/// The object that a value stands for, if it is one. References made by this engine are objects too.
pub fn as_object_data(value: &EngineValue) -> Option<ObjectData> {
    match value {
        EngineValue::Object(data) => Some(data.clone()),
        EngineValue::NodeReference(node) => {
            let node: Arc<dyn Any + Send + Sync> = node.clone();
            Some(node.downcast::<NodeEngineObjectDataImpl>().ok()?)
        }
        EngineValue::RootFieldReference(reference) => {
            let reference: Arc<dyn Any + Send + Sync> = reference.clone();
            Some(reference.downcast::<ObjectRootFieldReference>().ok()?)
        }
        _ => None,
    }
}

/// The reference to a node that a value is, if it is one.
pub fn as_node(value: &EngineValue) -> Option<&dyn NodeReference> {
    match value {
        EngineValue::NodeReference(node) => Some(&**node),
        EngineValue::Object(data) => {
            let data: &dyn Any = &**data;
            data.downcast_ref::<NodeEngineObjectDataImpl>().map(|node| node as &dyn NodeReference)
        }
        _ => None,
    }
}

/// A node whose fields come from its node resolver. Reading a field waits until the engine has
/// resolved the node. Only the id is known from the start.
pub struct NodeEngineObjectDataImpl {
    id: String,
    object_type: GraphQLObjectType,
    registry: Arc<DispatcherRegistry>,
    /// The resolver that created the reference.
    caller: Option<Caller>,
    resolution_started: AtomicBool,
    state: Mutex<State>,
    /// Completed when the state is no longer pending.
    ready: CompletableDeferred<()>,
}

enum State {
    Pending,
    Failed(Throwable),
    /// The node can be resolved several times, with different selections. This keeps the order.
    Available(Vec<ObjectData>),
}

impl NodeEngineObjectDataImpl {
    pub fn new(
        id: &str,
        object_type: GraphQLObjectType,
        registry: Arc<DispatcherRegistry>,
        caller: Option<Caller>,
    ) -> Self {
        Self {
            id: id.to_owned(),
            object_type,
            registry,
            caller,
            resolution_started: AtomicBool::new(false),
            state: Mutex::new(State::Pending),
            ready: CompletableDeferred::new(None),
        }
    }

    /// Calls the node resolver. Only the failure of the first call fails the reads that wait.
    pub async fn resolve_data(
        self: &Arc<Self>,
        selections: &Arc<dyn EngineSelectionSet>,
        context: &EngineExecutionContextImpl,
    ) -> Result<ObjectData, Throwable> {
        let is_first = !self.resolution_started.swap(true, Ordering::AcqRel);
        let _fail_if_dropped = OnDrop(|| {
            let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            if is_first && matches!(*state, State::Pending) {
                *state = State::Failed(cancelled());
                drop(state);
                self.ready.complete(());
            }
        });
        let result = self.call_resolver(selections, context).await;
        {
            let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            match (&result, &mut *state) {
                (Ok(data), State::Available(all)) => all.push(data.clone()),
                (Ok(data), _) => *state = State::Available(vec![data.clone()]),
                (Err(failure), State::Pending) if is_first => *state = State::Failed(failure.clone()),
                (Err(_), _) => return result,
            }
        }
        self.ready.complete(());
        result
    }

    async fn call_resolver(
        self: &Arc<Self>,
        selections: &Arc<dyn EngineSelectionSet>,
        context: &EngineExecutionContextImpl,
    ) -> Result<ObjectData, Throwable> {
        let type_name = &self.object_type.name;
        let resolver = self.registry.node_resolver(type_name);
        let resolver = resolver.ok_or_else(|| illegal_state(format!("No node resolver found for type {type_name}")))?;
        let field_scope = FieldExecutionScope { caller: self.caller.clone(), ..context.field_scope().clone() };
        let tenant = resolver.resolver_metadata().tenant_metadata.as_ref();
        let context = context.clone().with_field_scope(field_scope).with_resolver(Caller {
            tenant_name: tenant.and_then(|tenant| tenant.name.clone()),
            type_name: type_name.to_string(),
            field_name: None,
        });
        let shared: Arc<dyn EngineExecutionContext> = Arc::new(context.clone());
        let mut current = resolver.resolve(&self.id, selections.clone(), &shared, None).await?;

        // The resolver may have returned another reference.
        let this: ObjectData = self.clone();
        let mut seen = vec![this];
        while let Some(lazy) = LazyEngineObjectData::of(&current) {
            let describe = |what: &str| {
                illegal_state(format!("Node resolver for {type_name}({}) returned a {what}", self.id))
            };
            if seen.iter().any(|other| std::ptr::addr_eq(Arc::as_ptr(other), Arc::as_ptr(&current))) {
                return Err(describe("cycle of lazy object references"));
            }
            seen.push(current);
            let next = lazy.resolve_data(selections, &context).await?;
            current = next.ok_or_else(|| describe("null lazy object reference"))?;
        }
        Ok(current)
    }

    async fn materialized(&self) -> Result<Vec<ObjectData>, Throwable> {
        self.ready.deferred().await?;
        match &*self.state.lock().unwrap_or_else(PoisonError::into_inner) {
            State::Available(data) => Ok(data.clone()),
            State::Failed(failure) => Err(failure.clone()),
            State::Pending => Err(illegal_state("The node is not resolved".into())),
        }
    }
    async fn first_with(&self, selection: &str) -> Result<(Option<ObjectData>, Vec<ObjectData>), Throwable> {
        let all = self.materialized().await?;
        for data in &all {
            if data.fetch_selections().await?.iter().any(|own| own == selection) {
                return Ok((Some(data.clone()), all));
            }
        }
        Ok((None, all))
    }
}

impl EngineObject for NodeEngineObjectDataImpl {
    fn object_type(&self) -> &GraphQLObjectType {
        &self.object_type
    }
}
impl NodeReference for NodeEngineObjectDataImpl {
    fn id(&self) -> &str {
        &self.id
    }
}
impl NodeEngineObjectData for NodeEngineObjectDataImpl {
    fn id(&self) -> &str {
        &self.id
    }
}
impl EngineObjectData for NodeEngineObjectDataImpl {
    fn fetch<'a>(&'a self, selection: &'a str) -> BoxFuture<'a, Result<EngineValue, Throwable>> {
        if selection == "id" {
            return ready(Ok(EngineValue::Scalar(self.id.as_str().into()))).boxed();
        }
        async move {
            let (source, all) = self.first_with(selection).await?;
            // The first one explains best what is missing.
            let source = source.or_else(|| all.first().cloned());
            source.ok_or_else(|| illegal_state("The node is not resolved".into()))?.fetch(selection).await
        }
        .boxed()
    }
    fn fetch_or_null<'a>(&'a self, selection: &'a str) -> BoxFuture<'a, Result<EngineValue, Throwable>> {
        if selection == "id" {
            return ready(Ok(EngineValue::Scalar(self.id.as_str().into()))).boxed();
        }
        async move {
            match self.first_with(selection).await?.0 {
                Some(source) => source.fetch_or_null(selection).await,
                None => Ok(EngineValue::Null),
            }
        }
        .boxed()
    }
    fn fetch_selections(&self) -> BoxFuture<'_, Result<Vec<String>, Throwable>> {
        async move {
            let mut selections: Vec<String> = Vec::new();
            for data in self.materialized().await? {
                for selection in data.fetch_selections().await? {
                    if !selections.contains(&selection) {
                        selections.push(selection);
                    }
                }
            }
            Ok(selections)
        }
        .boxed()
    }
}

/// An object that is the value of a root field. The engine resolves that field once.
pub struct ObjectRootFieldReference {
    root_field_path: Vec<String>,
    object_type: GraphQLObjectType,
    args: JsonMap,
    caller: Option<Caller>,
    resolution_started: AtomicBool,
    result: CompletableDeferred<Option<ObjectData>>,
}

impl ObjectRootFieldReference {
    pub fn new(
        root_field_path: Vec<String>,
        object_type: GraphQLObjectType,
        args: JsonMap,
        caller: Option<Caller>,
    ) -> Self {
        Self {
            root_field_path,
            object_type,
            args,
            caller,
            resolution_started: AtomicBool::new(false),
            result: CompletableDeferred::new(None),
        }
    }

    /// The first call resolves the field, and the others wait for it.
    pub async fn resolve_data(
        &self,
        selections: &Arc<dyn EngineSelectionSet>,
        context: &EngineExecutionContextImpl,
    ) -> Result<Option<ObjectData>, Throwable> {
        if !self.resolution_started.swap(true, Ordering::AcqRel) {
            let _fail_if_dropped = OnDrop(|| {
                // Has no effect on a result.
                self.result.complete_exceptionally(cancelled());
            });
            let caller = self.caller.clone();
            let path = &self.root_field_path;
            let result = context.resolve_root_field_reference(path, &self.args, selections, caller).await;
            self.result.complete_with(result);
        }
        self.result.deferred().await
    }
}
impl EngineObject for ObjectRootFieldReference {
    fn object_type(&self) -> &GraphQLObjectType {
        &self.object_type
    }
}
impl RootFieldReference for ObjectRootFieldReference {
    fn root_field_path(&self) -> &[String] {
        &self.root_field_path
    }
    fn args(&self) -> &JsonMap {
        &self.args
    }
}
impl EngineObjectData for ObjectRootFieldReference {
    fn fetch<'a>(&'a self, selection: &'a str) -> BoxFuture<'a, Result<EngineValue, Throwable>> {
        async move {
            match self.result.deferred().await? {
                Some(data) => data.fetch(selection).await,
                None => Ok(EngineValue::Null),
            }
        }
        .boxed()
    }
    fn fetch_or_null<'a>(&'a self, selection: &'a str) -> BoxFuture<'a, Result<EngineValue, Throwable>> {
        async move {
            match self.result.deferred().await? {
                Some(data) => data.fetch_or_null(selection).await,
                None => Ok(EngineValue::Null),
            }
        }
        .boxed()
    }
    fn fetch_selections(&self) -> BoxFuture<'_, Result<Vec<String>, Throwable>> {
        async move {
            match self.result.deferred().await? {
                Some(data) => data.fetch_selections().await,
                None => Ok(Vec::new()),
            }
        }
        .boxed()
    }
}

/// Nobody else finishes a resolution that its caller gave up, so those who wait for it must know.
struct OnDrop<F: FnMut()>(F);
impl<F: FnMut()> Drop for OnDrop<F> {
    fn drop(&mut self) {
        (self.0)();
    }
}
fn cancelled() -> Throwable {
    cancellation("The resolution of the object was cancelled")
}

fn illegal_state(message: String) -> Throwable {
    IllegalStateException(message).into()
}
