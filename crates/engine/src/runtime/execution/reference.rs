//! References that a resolver can return instead of an object, and how they are loaded.
//!
//! A reference only says where the object comes from: from the resolver of a node, or from a field of the query type.
//! [`load`] gets the object when somebody asks for a field of it.
use std::any::Any;
use std::sync::Arc;

use cortenql_errors::error::Error;
use futures_util::future::{ready, BoxFuture, FutureExt};

use crate::api::caller::Caller;
use crate::api::checker_result::{CheckerResult, CheckerResultContext};
use crate::api::engine_execution_context::{EngineExecutionContext, FieldExecutionScope};
use crate::api::engine_object_data::{EngineObject, EngineObjectData, GraphQLObjectType};
use crate::api::engine_selection_set::EngineSelectionSet;
use crate::api::engine_value::EngineValue;
use crate::api::JsonMap;
use crate::runtime::execution::check::combined;
use crate::runtime::execution::context::{counted, StandardExecutionContext};
use crate::runtime::execution::object::{FieldValue, Object, Resolved};
use crate::runtime::execution::{internal_error, nested, resolve, told};
use crate::runtime::value::Outcome;

/// Shared object data of any kind.
type ObjectData = Arc<dyn EngineObjectData>;

/// A node whose fields come from its node resolver.
pub struct NodeReference {
    /// The id that the node resolver is called with.
    pub id: String,
    object_type: GraphQLObjectType,
    /// The resolver that created the reference.
    caller: Option<Arc<Caller>>,
}
impl NodeReference {
    /// A reference to the node with this id.
    pub fn new(id: &str, object_type: GraphQLObjectType, caller: Option<Arc<Caller>>) -> Self {
        Self { id: id.to_owned(), object_type, caller }
    }
}
impl EngineObject for NodeReference {
    fn object_type(&self) -> &GraphQLObjectType {
        &self.object_type
    }
}
impl EngineObjectData for NodeReference {
    /// Only the `id` can be read here.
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

/// The object that a field of the query type, or of an object in it, gives.
pub struct RootFieldReference {
    /// The names from the query type to the field, such as `["_factories", "translatedText", "create"]`.
    pub root_field_path: Vec<String>,
    object_type: GraphQLObjectType,
    /// The arguments of the field.
    pub arguments: JsonMap,
    /// The resolver that created the reference.
    pub caller: Option<Arc<Caller>>,
}
impl RootFieldReference {
    /// A reference to the value of a root field.
    pub fn new(
        root_field_path: Vec<String>,
        object_type: GraphQLObjectType,
        arguments: JsonMap,
        caller: Option<Arc<Caller>>,
    ) -> Self {
        Self { root_field_path, object_type, arguments, caller }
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

fn not_loaded(reference: &dyn EngineObject, selection: &str) -> Error {
    let type_name = &reference.object_type().name;
    Error::message(format!("`{selection}` cannot be read from a reference to {type_name}, which is not loaded"))
}

/// The object that a value stands for, if it is one. References are objects too.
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
        EngineValue::Object(data) => (&**data as &dyn Any).downcast_ref(),
        _ => None,
    }
}
/// The reference to a root field that a value is, if it is one.
fn as_root_field(value: &EngineValue) -> Option<&RootFieldReference> {
    match value {
        EngineValue::RootFieldReference(reference) => Some(reference),
        EngineValue::Object(data) => (&**data as &dyn Any).downcast_ref(),
        _ => None,
    }
}
/// Whether the value has to be loaded before its fields can be read.
pub fn is_reference(value: &EngineValue) -> bool {
    as_node(value).is_some() || as_root_field(value).is_some()
}

/// Loads the object that a reference leads to. Null if there is none, which only a root field can say.
pub async fn load(object: &Object) -> Outcome<EngineValue> {
    let field = &from(object)?.field;
    let request = &object.operation().request;
    let is_node = as_node(object.given_source()).is_some();
    // Whether the root field has a selective resolver only shows when it is resolved, so it is always told everything.
    let needs_all = !is_node || told::is_selective(request, field)?;
    let selections = field.told(request, needs_all)?;
    load_with(object, object.given_source().clone(), &selections.ok_or_else(no_selections)?).await
}

fn from(object: &Object) -> Outcome<&crate::runtime::execution::object::FromField> {
    object.from().ok_or_else(|| internal_error("The root of an operation is not a reference"))
}
fn no_selections() -> Error {
    internal_error("Expected selections for an object")
}

/// Follows references until there is an object. Fails if they lead in a circle.
async fn load_with(
    object: &Object,
    reference: EngineValue,
    selections: &Arc<dyn EngineSelectionSet>,
) -> Outcome<EngineValue> {
    let mut operation = object.operation().clone();
    let mut current = reference;
    let mut seen: Vec<String> = Vec::new();
    loop {
        if let Some(node) = as_node(&current) {
            let name = format!("{}({})", node.object_type.name, node.id);
            if seen.contains(&name) {
                let message = format!("Node resolver for {name} returned a cycle of lazy object references");
                return Err(Error::message(message));
            }
            let loaded = call_node_resolver(object, node, selections).await?;
            object.set_node_id(&node.id);
            current = loaded;
            seen.push(name);
        } else if let Some(root_field) = as_root_field(&current) {
            let path = root_field.root_field_path.join(".");
            let name = format!("{path}({})", serde_json::Value::Object(root_field.arguments.clone()));
            if seen.contains(&name) {
                return Err(Error::message(format!("The reference to the root field `{path}` leads to itself")));
            }
            operation = operation.of_references(&root_field.root_field_path, root_field.caller.clone())?;
            let value = counted(nested::resolve_root_field(&operation, root_field, selections).boxed()).await?;
            current = match &value.resolved {
                Resolved::Null => return value.missing.map_or(Ok(EngineValue::Null), Err),
                Resolved::Object(found) if as_root_field(found.given_source()).is_some() => {
                    found.given_source().clone()
                }
                Resolved::Object(found) => {
                    let source = loaded(found, &value).await;
                    found.node_id().into_iter().for_each(|id| object.set_node_id(id));
                    return source;
                }
                _ => {
                    let raw = &value.raw;
                    let message = format!("Expected object resolver to return EngineObjectData, found {raw:?}");
                    return Err(Error::message(message));
                }
            };
            seen.push(name);
        } else {
            return Ok(current);
        }
    }
}

/// Waits for an object that a root field gave, and for the access check of its type.
pub async fn loaded(object: &Object, value: &FieldValue) -> Outcome<EngineValue> {
    object.add(&nested::only_typename())?;
    match combined(None, &Ok(value.clone())).await? {
        CheckerResult::Error(error) if error.is_error_for_resolver(&CheckerResultContext::default()) => {
            Err(error.error())
        }
        _ => object.source().await.clone(),
    }
}

async fn call_node_resolver(
    object: &Object,
    node: &NodeReference,
    selections: &Arc<dyn EngineSelectionSet>,
) -> Outcome<EngineValue> {
    let type_name = &node.object_type.name;
    let registry = &object.operation().request.dispatcher_registry;
    let dispatcher = registry.node_resolvers.get(type_name.as_str());
    let dispatcher =
        dispatcher.ok_or_else(|| Error::message(format!("No node resolver found for type {type_name}")))?;
    let context: Arc<dyn EngineExecutionContext> = Arc::new(context_for_node(object, node)?);
    dispatcher.resolve(&node.id, selections.clone(), &context).await.map(EngineValue::Object)
}

/// The context for a node resolver, with the creator of the reference as the caller.
fn context_for_node(object: &Object, node: &NodeReference) -> Outcome<StandardExecutionContext> {
    let context = StandardExecutionContext::at(resolve::place_in_execution(object, from(object)?));
    let field_scope = FieldExecutionScope { caller: node.caller.clone(), ..context.field_scope().clone() };
    let mut context = context.with_field_scope(field_scope);
    context.current_resolver = context.request.node_caller(&node.object_type.name);
    Ok(context)
}
