//! The operations of a request: that of the client, and those that resolvers start within it.
use std::collections::HashMap;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex, OnceLock, PoisonError, Weak};

use apollo_compiler::ast::OperationType;
use cortenql_errors::error::Error;
use serde_json::Value as JsonValue;

use crate::api::caller::Caller;
use crate::api::engine_object_data::GraphQLObjectType;
use crate::api::engine_value::EngineValue;
use crate::api::errors::SubqueryExecutionError;
use crate::api::result_path::ResultPath;
use crate::dataloader::loader::CallId;
use crate::runtime::execution::demand::{Demand, Part};
use crate::runtime::execution::internal_error;
use crate::runtime::execution::object::{NewObject, Object, WeakObject};
use crate::runtime::execution::request::RequestState;
use crate::runtime::execution::request_scope::RequestScope;
use crate::runtime::execution::wanted;
use crate::runtime::value::Outcome;

/// How many operations of resolvers can be within each other. One that has no end would take all memory.
const MAX_OPERATION_DEPTH: usize = 100;
/// How many operations a request can have that are started within `FREE_OPERATION_DEPTH` others. If a resolver leads to
/// itself through a list, each level has more of them, and there would be billions before the depth is reached.
const MAX_NESTED_OPERATIONS: usize = 10_000;
const FREE_OPERATION_DEPTH: usize = 3;

/// An operation that is executed.
pub struct Operation {
    /// The request that it is a part of.
    pub request: Arc<RequestState>,
    /// The name that the client gave its operation, if it did. Also for the operations within it.
    pub client_name: Option<Arc<str>>,
    /// Whether a null that is not allowed makes the object around it null.
    pub propagates_nulls: bool,
    /// Where the asynchronous work is started.
    pub scope: RequestScope,
    /// How many other operations this one is within.
    pub depth: usize,
    /// The call of a resolver that executes this and waits for it, if one does.
    pub for_call: Option<CallId>,
    /// Replaces the caller that follows from the place in the operation.
    pub caller: Option<Arc<Caller>>,
    /// The object of the query type, for what resolvers require of it. Set right after this is made.
    query: OnceLock<WeakObject>,
    /// What will be required of the query object, for selective resolvers. See `wanted`.
    expected: Arc<Mutex<Vec<Part>>>,
    /// Whether this resolves what references lead to.
    is_of_reference: bool,
    /// The operations that resolve what references of this one lead to, by the path of the root field. A list of
    /// references does not load everything again for each. Those operations share this with the one that they are in.
    of_references: Arc<Mutex<HashMap<Vec<String>, Weak<Operation>>>>,
}

impl Operation {
    /// The operation of the client.
    pub fn of_client(
        request: Arc<RequestState>,
        name: Option<Arc<str>>,
        propagates_nulls: bool,
        scope: RequestScope,
    ) -> Outcome<Arc<Self>> {
        Self::with_query(Self {
            request,
            client_name: name,
            propagates_nulls,
            scope,
            depth: 0,
            for_call: None,
            caller: None,
            query: OnceLock::new(),
            expected: Arc::default(),
            is_of_reference: false,
            of_references: Arc::default(),
        })
    }
    fn with_query(operation: Self) -> Outcome<Arc<Self>> {
        let operation = Arc::new(operation);
        let query = operation.new_root(OperationType::Query, None)?;
        let _ = operation.query.set(query.downgrade());
        Ok(operation)
    }
    /// The same, except for the object of the query type.
    fn copy(&self) -> Self {
        Self {
            request: self.request.clone(),
            client_name: self.client_name.clone(),
            propagates_nulls: self.propagates_nulls,
            scope: self.scope.clone(),
            depth: self.depth,
            for_call: self.for_call,
            caller: self.caller.clone(),
            query: OnceLock::new(),
            expected: self.expected.clone(),
            is_of_reference: false,
            of_references: Arc::default(),
        }
    }

    /// The same operation, but what is required of the query type from here on is resolved again.
    pub fn with_new_query(&self) -> Outcome<Arc<Self>> {
        Self::with_query(self.copy())
    }
    /// The same operation, with work that goes on if the part of the request that it is in is cancelled.
    pub fn outside_of_part(self: &Arc<Self>) -> Arc<Self> {
        let Some(scope) = self.scope.of_request() else { return self.clone() };
        Arc::new(Self {
            scope,
            query: self.query.clone(),
            is_of_reference: self.is_of_reference,
            of_references: self.of_references.clone(),
            ..self.copy()
        })
    }

    /// An operation that a resolver executes within this one. Fails if there are too many within each other.
    pub fn within(
        &self,
        scope: RequestScope,
        for_call: Option<CallId>,
        caller: Option<Arc<Caller>>,
    ) -> Outcome<Arc<Self>> {
        Self::with_query(self.new_within(scope, for_call, caller)?)
    }
    fn new_within(&self, scope: RequestScope, for_call: Option<CallId>, caller: Option<Arc<Caller>>) -> Outcome<Self> {
        let depth = self.depth + 1;
        if depth > MAX_OPERATION_DEPTH {
            return Err(too_many_operations(MAX_OPERATION_DEPTH));
        }
        if depth > FREE_OPERATION_DEPTH {
            self.count_nested()?;
        }
        let for_call = for_call.or(self.for_call);
        let caller = caller.or_else(|| self.caller.clone());
        // What the client chooses for its own answer changes nothing.
        Ok(Self { propagates_nulls: true, scope, depth, for_call, caller, expected: Arc::default(), ..self.copy() })
    }
    /// Fails if there are too many operations deep within others.
    fn count_nested(&self) -> Outcome<()> {
        let nested = &self.request.memory.nested_operations;
        match nested.fetch_add(1, Ordering::Relaxed) >= MAX_NESTED_OPERATIONS {
            true => Err(too_many_operations(MAX_NESTED_OPERATIONS)),
            false => Ok(()),
        }
    }

    /// The operation that resolves the root field at this path, for all references to it in this operation, and in those
    /// that resolve other references of it.
    ///
    /// Its query object is not that of this operation. A batch can wait for the reference, while the root field waits
    /// for that batch.
    pub fn of_references(&self, path: &[String], caller: Option<Arc<Caller>>) -> Outcome<Arc<Self>> {
        let mut all = self.of_references.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(known) = all.get(path).and_then(Weak::upgrade) {
            if self.is_of_reference {
                // It can lead to itself, and then there is no new operation that is too deep.
                self.count_nested()?;
            }
            return Ok(known);
        }
        let of_references = self.of_references.clone();
        let new = Self { is_of_reference: true, of_references, ..self.new_within(self.scope.clone(), None, caller)? };
        let new = Self::with_query(new)?;
        all.insert(path.to_vec(), Arc::downgrade(&new));
        Ok(new)
    }

    /// Finds out what a demand on an object of this operation leads to on its query object. Must be called before the
    /// demand is added.
    pub fn expect(&self, demand: &Arc<Demand>, object_type: &GraphQLObjectType) -> Outcome<()> {
        let found = wanted::of_query(&self.request, demand, object_type)?;
        self.expected.lock().unwrap_or_else(PoisonError::into_inner).extend(found);
        Ok(())
    }
    /// A demand on the query object, together with what will be wanted of it later.
    pub fn with_expected(&self, demand: &Arc<Demand>) -> Arc<Demand> {
        let expected = self.expected.lock().unwrap_or_else(PoisonError::into_inner);
        match expected.is_empty() {
            true => demand.clone(),
            false => Arc::new(demand.with_later(expected.clone())),
        }
    }

    /// The object of the query type. Fails if the request is over.
    pub fn query(&self) -> Outcome<Object> {
        self.query.get().ok_or_else(|| internal_error("The operation has no query object"))?.upgrade()
    }

    /// An object of a root type. Nothing can be read from it, so each field needs a resolver.
    pub fn new_root(self: &Arc<Self>, operation_type: OperationType, caller: Option<Arc<Caller>>) -> Outcome<Object> {
        let root = Object::new(NewObject {
            object_type: self.root_type(operation_type)?,
            path: ResultPath::root(),
            operation: self.clone(),
            source: EngineValue::Scalar(JsonValue::Object(Default::default())),
            from: None,
            caller,
        });
        self.request.keep(&root);
        Ok(root)
    }
    /// The root type of the schema for this kind of operation. Fails if it has none.
    pub fn root_type(&self, operation_type: OperationType) -> Outcome<GraphQLObjectType> {
        let schema = self.request.active_schema.schema();
        let object_type = schema.root_operation(operation_type).and_then(|root| schema.get_object(root));
        let missing =
            || Error::from(SubqueryExecutionError::new(format!("Schema does not have a {operation_type} type"), None));
        object_type.cloned().ok_or_else(missing)
    }
}

fn too_many_operations(maximum: usize) -> Error {
    let message = format!(
        "Resolvers started more than {maximum} operations within each other. Probably a resolver leads to itself, \
         through `ctx.query`, `ctx.mutation` or a reference to a field"
    );
    SubqueryExecutionError::new(message, None).into()
}
