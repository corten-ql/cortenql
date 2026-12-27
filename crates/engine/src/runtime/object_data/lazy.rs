//! Objects that a resolver can return before they are resolved.
//!
//! A resolver can return a reference to a node (by id) or to a root field instead of an object. The
//! values here stand for such references. `field_resolver` finds them with `LazyEngineObjectData::of`,
//! resolves them with the selections of the field, and marks the `ObjectEngineResult` of the object as
//! resolved, null or failed. Module code that reads a field from a reference waits for that.
use std::any::Any;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock, PoisonError, Weak};

use cortenql_errors::throwable::Throwable;
use cortenql_errors::unset_field_exception::UnsetFieldException;
use futures_util::future::{ready, BoxFuture, FutureExt};
use tokio::sync::SetOnce;

use crate::api::caller::Caller;
use crate::api::engine_execution_context::{EngineExecutionContext, FieldExecutionScope};
use crate::api::engine_object_data::{
    EngineObject, EngineObjectData, GraphQLObjectType, NodeEngineObjectData, NodeReference, RootFieldReference,
};
use crate::api::engine_selection_set::EngineSelectionSet;
use crate::api::engine_value::EngineValue;
use crate::api::JsonMap;
use crate::runtime::execution::check_waits::Awaited;
use crate::runtime::execution::context::{EngineExecutionContextImpl, RequestState};
use crate::runtime::execution::field_helpers::{illegal_state, is_selective};
use crate::runtime::resolvers::dispatcher::DispatcherRegistry;
use crate::runtime::value::cancellation;

/// Shared object data of any kind.
type ObjectData = Arc<dyn EngineObjectData>;

/// An object that the engine has to resolve before its fields can be read.
#[derive(Clone)]
pub enum LazyEngineObjectData {
    /// A node, to be resolved by the node resolver of its type.
    Node(Arc<NodeEngineObjectDataImpl>),
    /// The value of a root field, to be resolved by executing that field.
    RootField(Arc<ObjectRootFieldReference>),
}
impl LazyEngineObjectData {
    /// The reference that object data is, if it is one of this engine's. `None` for resolved objects.
    pub fn of(data: &ObjectData) -> Option<Self> {
        let data: Arc<dyn Any + Send + Sync> = data.clone();
        match data.downcast() {
            Ok(node) => Some(Self::Node(node)),
            Err(data) => data.downcast().ok().map(Self::RootField),
        }
    }
    /// The reference to use in a request instead of this one. A resolver can keep a reference and give it again for later
    /// requests, for each event of a subscription, or for the next mutation of a request. What it leads to can depend on
    /// the user and change, so it belongs to the first of them that uses it, and each other one gets a copy.
    pub fn in_request(self, request: &RequestState) -> Self {
        let owner = match &self {
            Self::Node(node) => &node.owner,
            Self::RootField(reference) => &reference.owner,
        };
        let this = request.reference_owner();
        if owner.get_or_init(|| this.clone()).ptr_eq(&this) {
            return self;
        }
        request.copy_of(self)
    }
    /// A copy that nothing is known about yet.
    pub fn copy(&self) -> Self {
        match self {
            Self::Node(node) => {
                let (object_type, registry, caller) = (&node.object_type, &node.registry, &node.caller);
                let copy =
                    NodeEngineObjectDataImpl::new(&node.id, object_type.clone(), registry.clone(), caller.clone());
                Self::Node(Arc::new(copy))
            }
            Self::RootField(reference) => {
                let (path, object_type) = (reference.root_field_path.clone(), reference.object_type.clone());
                let (args, caller) = (reference.args.clone(), reference.caller.clone());
                Self::RootField(Arc::new(ObjectRootFieldReference::new(path, object_type, args, caller)))
            }
        }
    }
    /// Tells this reference from all others that exist at the same time.
    pub fn address(&self) -> usize {
        match self {
            Self::Node(node) => Arc::as_ptr(node) as usize,
            Self::RootField(reference) => Arc::as_ptr(reference) as usize,
        }
    }
    /// The reference as object data.
    pub fn data(self) -> ObjectData {
        match self {
            Self::Node(node) => node,
            Self::RootField(reference) => reference,
        }
    }
    /// Resolves the reference for these selections. `None` if the object turns out to be null, which
    /// only a root field can be.
    pub fn resolve_data<'a>(
        &'a self,
        selections: &'a Arc<dyn EngineSelectionSet>,
        context: &'a EngineExecutionContextImpl,
    ) -> BoxFuture<'a, Result<Option<ObjectData>, Throwable>> {
        match self {
            Self::Node(node) => async move { node.resolve_data(selections, context).await.map(Some) }.boxed(),
            Self::RootField(reference) => {
                async move { reference.resolve_data(selections, context).await.map(|(data, _)| data) }.boxed()
            }
        }
    }
    /// Like [`resolve_data`](Self::resolve_data), but also waits until it is known whether there is an object, since a
    /// root field can give another reference.
    ///
    /// Two places can have the same reference, and only the first one has it resolved. If there is a selective resolver
    /// behind it, that one was told what the first place needs, so it is asked again for this place.
    pub async fn resolve_to_object(
        &self,
        selections: &Arc<dyn EngineSelectionSet>,
        context: &EngineExecutionContextImpl,
    ) -> Result<Option<ObjectData>, Throwable> {
        let Self::RootField(reference) = self else { return self.resolve_data(selections, context).await };
        let mut reference = reference.clone();
        let mut seen = Vec::new();
        loop {
            let (data, is_of_other_place) = reference.resolve_data(selections, context).await?;
            let Some(data) = data else { return Ok(None) };
            match Self::of(&data) {
                Some(Self::RootField(next)) if is_of_other_place => {
                    if seen.is_empty() && !is_called(context) {
                        // The other place goes first. Its failure can be about its selections, so it does not count.
                        let _ = Self::existing(data).await;
                    }
                    next.add_to(&mut seen)?;
                    reference = next;
                }
                _ => return Self::existing(data).await,
            }
        }
    }
    /// Waits until it is known whether there is an object, if this one is a reference that a root field gave. `None` if
    /// it leads to null. Fails if it leads to a failure, such as that of an access check.
    ///
    /// The place of the root field resolves the reference.
    async fn existing(data: ObjectData) -> Result<Option<ObjectData>, Throwable> {
        let end = match Self::of(&data) {
            Some(Self::RootField(reference)) => reference.object().await?,
            _ => Some(data.clone()),
        };
        let Some(end) = end else { return Ok(None) };
        if let Some(Self::Node(node)) = Self::of(&end) {
            node.materialized().await?;
        }
        Ok(Some(data))
    }
    /// Forgets the data that the reference was resolved to, at the end of the request.
    ///
    /// Objects can share a reference. If one was reached from a field of another, the context of the data refers
    /// to that field and so to the reference, and then nothing else frees either.
    pub fn clear(&self) {
        match self {
            Self::Node(node) => {
                let mut state = node.state.lock().unwrap_or_else(PoisonError::into_inner);
                let data = std::mem::replace(&mut *state, State::Failed(cancelled()));
                drop(state);
                // Dropping it can run code of modules, so not under the lock.
                drop(data);
            }
            Self::RootField(reference) => {
                let mut result = reference.result.lock().unwrap_or_else(PoisonError::into_inner);
                let data = result.replace(Err(cancelled()));
                drop(result);
                drop(data);
                let _ = reference.ready.set(());
            }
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
    /// The id that the node resolver is called with.
    id: String,
    object_type: GraphQLObjectType,
    /// Where the node resolver of the type is looked up.
    registry: Arc<DispatcherRegistry>,
    /// The resolver that created the reference.
    caller: Option<Caller>,
    /// Whether `resolve_data` was called. The outcome of the first call decides a pending state.
    resolution_started: AtomicBool,
    /// See [`LazyEngineObjectData::in_request`].
    owner: OnceLock<Weak<()>>,
    state: Mutex<State>,
    /// Completed when the state is no longer pending.
    ready: SetOnce<()>,
}

/// What is known about the node.
enum State {
    /// The first resolution has not finished.
    Pending,
    /// The first resolution failed or was dropped. A later one that succeeds replaces this.
    Failed(Throwable),
    /// The node can be resolved several times, with different selections. This keeps the order.
    Available(Vec<ObjectData>),
}

impl NodeEngineObjectDataImpl {
    /// A reference to the node with this id. Nothing is resolved until the engine calls `resolve_data`.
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
            owner: OnceLock::new(),
            state: Mutex::new(State::Pending),
            ready: SetOnce::new(),
        }
    }

    /// Calls the node resolver for these selections and keeps the data for reads.
    ///
    /// Can be called several times, with different selections. Only the failure of the first call fails
    /// the reads that wait. If the first call is dropped before it is done, they fail as cancelled.
    pub async fn resolve_data(
        self: &Arc<Self>,
        selections: &Arc<dyn EngineSelectionSet>,
        context: &EngineExecutionContextImpl,
    ) -> Result<ObjectData, Throwable> {
        let is_first = !self.resolution_started.swap(true, Ordering::AcqRel);
        if is_first {
            context.request.add_reference(LazyEngineObjectData::Node(self.clone()));
        }
        let _fail_if_dropped = OnDrop(|| {
            let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            if is_first && matches!(*state, State::Pending) {
                *state = State::Failed(cancelled());
                drop(state);
                let _ = self.ready.set(());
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
        // The request can have ended meanwhile, and then nothing else would clear what was just stored.
        if context.request.is_released() {
            LazyEngineObjectData::Node(self.clone()).clear();
        }
        let _ = self.ready.set(());
        result
    }

    /// Calls the node resolver of the type, with the creator of the reference as the caller. If the
    /// resolver returns another reference, that is resolved too, until there is an object.
    ///
    /// Fails if the type has no node resolver, or if the references form a cycle or end in null.
    async fn call_resolver(
        self: &Arc<Self>,
        selections: &Arc<dyn EngineSelectionSet>,
        context: &EngineExecutionContextImpl,
    ) -> Result<ObjectData, Throwable> {
        let type_name = &self.object_type.name;
        let resolver = self.registry.node_resolver(type_name);
        let resolver = resolver.ok_or_else(|| illegal_state(format!("No node resolver found for type {type_name}")))?;
        let field_scope = FieldExecutionScope { caller: self.caller.clone(), ..context.field_scope().clone() };
        let module = resolver.resolver_metadata().module_metadata.as_ref();
        let context = context.clone().with_field_scope(field_scope).with_resolver(Caller {
            module_name: module.and_then(|module| module.name.clone()),
            type_name: type_name.to_string(),
            field_name: None,
        });
        let shared: Arc<dyn EngineExecutionContext> = Arc::new(context.clone());
        let mut current = resolver.resolve(&self.id, selections.clone(), &shared).await?;

        // The resolver may have returned another reference.
        let this: ObjectData = self.clone();
        let mut seen = vec![this];
        while let Some(lazy) = LazyEngineObjectData::of(&current) {
            let lazy = lazy.in_request(&context.request);
            current = lazy.clone().data();
            let describe =
                |what: &str| illegal_state(format!("Node resolver for {type_name}({}) returned a {what}", self.id));
            if seen.iter().any(|other| std::ptr::addr_eq(Arc::as_ptr(other), Arc::as_ptr(&current))) {
                return Err(describe("cycle of lazy object references"));
            }
            seen.push(current);
            let next = lazy.resolve_data(selections, &context).await?;
            current = next.ok_or_else(|| describe("null lazy object reference"))?;
        }
        Ok(current)
    }

    /// Waits until the node is resolved. Gives the data of all resolutions so far, in their order, or
    /// the failure of the first one.
    async fn materialized(&self) -> Result<Vec<ObjectData>, Throwable> {
        self.ready.wait().await;
        match &*self.state.lock().unwrap_or_else(PoisonError::into_inner) {
            State::Available(data) => Ok(data.clone()),
            State::Failed(failure) => Err(failure.clone()),
            State::Pending => Err(illegal_state("The node is not resolved")),
        }
    }
    /// The first resolution that has the selection, if any, together with all resolutions. If there is only one, it
    /// is given even if it does not have the selection. It then reads as null or fails as unset by itself.
    async fn first_with(&self, selection: &str) -> Result<(Option<ObjectData>, Vec<ObjectData>), Throwable> {
        let all = self.materialized().await?;
        // Usually there is only one, and then nothing depends on whether it has the selection.
        if let [only] = &all[..] {
            return Ok((Some(only.clone()), all));
        }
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
    /// `id` is known at once. Other selections wait until the node is resolved, and are read from the
    /// first resolution that has them. If none has, the first resolution reports the missing field.
    fn fetch<'a>(&'a self, selection: &'a str) -> BoxFuture<'a, Result<EngineValue, Throwable>> {
        if selection == "id" {
            return ready(Ok(EngineValue::Scalar(self.id.as_str().into()))).boxed();
        }
        async move {
            let (source, all) = self.first_with(selection).await?;
            // The first one explains best what is missing.
            let source = source.or_else(|| all.first().cloned());
            source.ok_or_else(|| illegal_state("The node is not resolved"))?.fetch(selection).await
        }
        .boxed()
    }
    /// Like `fetch`, but a selection that no resolution has reads as null.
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
    /// Reads the first resolution that has the field.
    fn fetch_field<'a>(
        &'a self,
        field_name: &'a str,
        arguments: &'a JsonMap,
        key: &'a str,
    ) -> BoxFuture<'a, Result<Option<EngineValue>, Throwable>> {
        if field_name == "id" {
            return ready(Ok(Some(EngineValue::Scalar(self.id.as_str().into())))).boxed();
        }
        async move {
            let mut unset = None;
            for data in self.materialized().await? {
                match data.fetch_field(field_name, arguments, key).await {
                    Ok(None) => {}
                    // The next one can have it.
                    Err(failure) if failure.is::<UnsetFieldException>() => unset = unset.or(Some(failure)),
                    found => return found,
                }
            }
            unset.map_or(Ok(None), Err)
        }
        .boxed()
    }
    /// The selections of all resolutions so far, without duplicates. Waits until the node is resolved.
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

/// What a root field was resolved to: an object, or `None` if the field is null.
type RootFieldResult = Result<Option<ObjectData>, Throwable>;

/// An object that is the value of a root field. The engine resolves that field once, or once for each place that the
/// reference is at if the resolver looks at the selections.
pub struct ObjectRootFieldReference {
    /// The names of the fields from the root type to the field.
    root_field_path: Vec<String>,
    object_type: GraphQLObjectType,
    /// The arguments of the field.
    args: JsonMap,
    /// The resolver that created the reference.
    caller: Option<Caller>,
    /// See [`LazyEngineObjectData::in_request`].
    owner: OnceLock<Weak<()>>,
    /// Whether the field is resolved. Locked by the place that resolves it, while the others wait. If that one is
    /// dropped, the next one goes on.
    is_resolved: tokio::sync::Mutex<bool>,
    /// The field that the resolving place is for.
    resolving: Mutex<Option<Awaited>>,
    /// What the field was resolved to. Fails as cancelled if the resolution was dropped, until another place has
    /// resolved it. `None` as long as the field is not resolved.
    result: Mutex<Option<RootFieldResult>>,
    /// Set when there is a result.
    ready: SetOnce<()>,
}

impl ObjectRootFieldReference {
    /// A reference to the value of a root field. Nothing is resolved until the engine calls
    /// `resolve_data`.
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
            owner: OnceLock::new(),
            is_resolved: tokio::sync::Mutex::new(false),
            resolving: Mutex::default(),
            result: Mutex::default(),
            ready: SetOnce::new(),
        }
    }

    /// Resolves the field with these selections, only for the caller. What fails here says nothing about other places.
    async fn resolve_alone(
        &self,
        selections: &Arc<dyn EngineSelectionSet>,
        context: &EngineExecutionContextImpl,
    ) -> RootFieldResult {
        let (path, caller) = (&self.root_field_path, self.caller.clone());
        context.resolve_root_field_reference(path, &self.args, selections, caller).await
    }
    /// Resolves the field with these selections, and keeps the result for those who read the reference.
    async fn resolve(
        self: &Arc<Self>,
        selections: &Arc<dyn EngineSelectionSet>,
        context: &EngineExecutionContextImpl,
    ) -> RootFieldResult {
        context.request.add_reference(LazyEngineObjectData::RootField(self.clone()));
        let _fail_if_dropped = OnDrop(|| {
            // Has no effect on a result.
            let mut result = self.result.lock().unwrap_or_else(PoisonError::into_inner);
            result.get_or_insert_with(|| Err(cancelled()));
            drop(result);
            let _ = self.ready.set(());
        });
        let result = self.resolve_alone(selections, context).await;
        {
            // Those who read the reference get what the first place has, or the next one if that gave up.
            let mut first = self.result.lock().unwrap_or_else(PoisonError::into_inner);
            if first.as_ref().is_none_or(|first| first.as_ref().is_err_and(|failure| failure.is_cancellation())) {
                *first = Some(result.clone());
            }
        }
        // The request can have ended meanwhile, and then nothing else would clear what was just stored.
        if context.request.is_released() {
            LazyEngineObjectData::RootField(self.clone()).clear();
        }
        let _ = self.ready.set(());
        result
    }
    /// Whether the resolver of the field, or of the node that it gives, looks at the selections.
    fn is_selective(&self, request: &RequestState) -> Result<bool, Throwable> {
        let schema = request.full_schema.schema();
        let mut owner = schema.schema_definition.query.as_ref().map(|query| &query.name);
        let Some((field, namespaces)) = self.root_field_path.split_last() else { return Ok(false) };
        for namespace in namespaces {
            let definition = owner.and_then(|owner| schema.type_field(owner, namespace).ok());
            owner = definition.map(|definition| definition.ty.inner_named_type());
        }
        // If there is no such field, resolving it fails.
        owner.map_or(Ok(false), |owner| is_selective(request, owner, field, &self.object_type.name))
    }
    /// Waits for the result.
    async fn result(&self) -> RootFieldResult {
        self.ready.wait().await;
        let result = self.result.lock().unwrap_or_else(PoisonError::into_inner).clone();
        result.unwrap_or_else(|| Err(illegal_state("The root field is not resolved")))
    }
    /// Waits for the object at the end, since a root field can be another reference. Fails if they lead in a circle:
    /// the request resolves a root field once for the same arguments, so the value of one can be itself.
    async fn object(&self) -> RootFieldResult {
        let mut result = self.result().await?;
        let mut seen: Vec<Arc<Self>> = Vec::new();
        while let Some(LazyEngineObjectData::RootField(next)) = result.as_ref().and_then(LazyEngineObjectData::of) {
            next.add_to(&mut seen)?;
            result = next.result().await?;
        }
        Ok(result)
    }
    /// Notes that a chain of references went through this one. Fails if it did before.
    fn add_to(self: &Arc<Self>, seen: &mut Vec<Arc<Self>>) -> Result<(), Throwable> {
        if seen.iter().any(|seen| Arc::ptr_eq(seen, self)) {
            let path = self.root_field_path.join(".");
            return Err(illegal_state(format!("The reference to the root field `{path}` leads to itself")));
        }
        seen.push(self.clone());
        Ok(())
    }

    /// Resolves the field with the selections of this place, unless another place did already and it makes no
    /// difference. Gives `None` if the field is null, and whether the result is that of another place.
    async fn resolve_data(
        self: &Arc<Self>,
        selections: &Arc<dyn EngineSelectionSet>,
        context: &EngineExecutionContextImpl,
    ) -> Result<(Option<ObjectData>, bool), Throwable> {
        if self.is_selective(&context.request)? {
            // The request resolves the field once for equal selections.
            return Ok((self.resolve(selections, context).await?, false));
        }
        let field = context.execution.as_ref().filter(|place| place.field.is_some());
        let field = field.map(|place| Awaited::value(place)).transpose()?;
        let resolving = || self.resolving.lock().unwrap_or_else(PoisonError::into_inner);
        let other = resolving().clone().filter(|other| field.as_ref() != Some(other));
        if other.is_some() && !self.ready.initialized() && is_called(context) {
            return Ok((self.resolve_alone(selections, context).await?, false));
        }
        let waiting = field.clone().zip(other);
        let waiting = waiting.map(|(field, other)| context.request.caches.check_waits.wait(vec![field], other));
        let waiting = waiting.transpose()?;
        let mut is_resolved = self.is_resolved.lock().await;
        drop(waiting);
        if *is_resolved {
            return Ok((self.result().await?, true));
        }
        *resolving() = field;
        let result = self.resolve(selections, context).await;
        *is_resolved = true;
        Ok((result?, false))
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
/// Reads wait until the field is resolved. If it is null, every selection reads as null.
impl EngineObjectData for ObjectRootFieldReference {
    fn fetch<'a>(&'a self, selection: &'a str) -> BoxFuture<'a, Result<EngineValue, Throwable>> {
        async move {
            match self.object().await? {
                Some(data) => data.fetch(selection).await,
                None => Ok(EngineValue::Null),
            }
        }
        .boxed()
    }
    fn fetch_or_null<'a>(&'a self, selection: &'a str) -> BoxFuture<'a, Result<EngineValue, Throwable>> {
        async move {
            match self.object().await? {
                Some(data) => data.fetch_or_null(selection).await,
                None => Ok(EngineValue::Null),
            }
        }
        .boxed()
    }
    fn fetch_field<'a>(
        &'a self,
        field_name: &'a str,
        arguments: &'a JsonMap,
        key: &'a str,
    ) -> BoxFuture<'a, Result<Option<EngineValue>, Throwable>> {
        async move {
            match self.object().await? {
                Some(data) => data.fetch_field(field_name, arguments, key).await,
                None => Ok(Some(EngineValue::Null)),
            }
        }
        .boxed()
    }
    fn fetch_selections(&self) -> BoxFuture<'_, Result<Vec<String>, Throwable>> {
        async move {
            match self.object().await? {
                Some(data) => data.fetch_selections().await,
                None => Ok(Vec::new()),
            }
        }
        .boxed()
    }
}

/// Whether a resolver waits for this place. Another place can wait for the batch that the resolver is in, so this one must
/// not wait for another place.
fn is_called(context: &EngineExecutionContextImpl) -> bool {
    context.execution.as_ref().is_some_and(|place| place.plan.for_call.is_some())
}

/// Runs a function when dropped.
///
/// Nobody else finishes a resolution that its caller gave up, so those who wait for it must know.
struct OnDrop<F: FnMut()>(F);
impl<F: FnMut()> Drop for OnDrop<F> {
    fn drop(&mut self) {
        (self.0)();
    }
}
/// The failure for reads of an object whose resolution was dropped.
fn cancelled() -> Throwable {
    cancellation("The resolution of the object was cancelled")
}
