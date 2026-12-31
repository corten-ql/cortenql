// Ported from NodeEngineObjectDataImplTest.kt
use std::sync::{Arc, OnceLock};

use crate::api::errors::SubqueryExecutionError;
use cortenql_errors::error::MessageError;
use futures_util::future::{BoxFuture, FutureExt};
use serde_json::{json, Value as JsonValue};

use super::execution_test_helpers::{error, Setup};
use super::{failure, map};
use crate::api::engine_execution_context::EngineExecutionContext;
use crate::api::engine_object_data::EngineObjectData;
use crate::api::engine_value::EngineValue;
use crate::api::node_resolver_executor::{NodeResolverExecutor, NodeResults, NodeSelector};
use crate::api::resolved_engine_object_data::EngineObjectDataBuilder;
use crate::api::resolver_metadata::ResolverMetadata;
use crate::runtime::execution::context::StandardExecutionContext;
use crate::runtime::object_data::lazy::{LazyEngineObjectData, NodeReference};
use crate::runtime::resolvers::dispatcher::DispatcherRegistry;
use crate::runtime::resolvers::loaders::NodeResolverDispatcher;
use crate::runtime::select::create_selections_from_text;
use crate::runtime::value::Outcome;

type ObjectData = Arc<dyn EngineObjectData>;
type Resolve = Box<dyn Fn(&NodeSelector) -> Outcome<ObjectData> + Send + Sync>;

struct Resolver(ResolverMetadata, Resolve);
impl NodeResolverExecutor for Resolver {
    fn type_name(&self) -> &str {
        "Test"
    }
    fn metadata(&self) -> &ResolverMetadata {
        &self.0
    }
    fn is_selective(&self) -> bool {
        true
    }
    fn is_batching(&self) -> bool {
        false
    }
    fn resolve<'a>(
        &'a self,
        selectors: &'a [NodeSelector],
        _: &'a Arc<dyn EngineExecutionContext>,
    ) -> BoxFuture<'a, Outcome<NodeResults>> {
        let [selector] = selectors else { panic!("not batching") };
        async move { Ok(NodeResults::from_iter([(selector.clone(), (self.1)(selector))])) }.boxed()
    }
}

const SDL: &str = "type Query { empty: Int } type Test { id: ID! name: String age: Int }";

/// References to nodes of one type.
struct Nodes {
    registry: Arc<DispatcherRegistry>,
    context: StandardExecutionContext,
}
impl Nodes {
    fn new(resolve: impl Fn(&NodeSelector) -> Outcome<ObjectData> + Send + Sync + 'static) -> Self {
        let resolver = Resolver(ResolverMetadata::for_mock("test-node-resolver"), Box::new(resolve));
        let mut registry = DispatcherRegistry::default();
        registry.node_resolvers.insert("Test".into(), Arc::new(NodeResolverDispatcher::new(Arc::new(resolver))));
        Self::with(registry)
    }
    fn with(registry: DispatcherRegistry) -> Self {
        let context = StandardExecutionContext::new(Setup::new(SDL).request_state());
        Self { registry: Arc::new(registry), context }
    }
    fn reference(&self, id: &str) -> Arc<NodeReference> {
        let object_type = self.context.full_schema().schema().get_object("Test").unwrap().clone();
        Arc::new(NodeReference::new(id, object_type, self.registry.clone(), None))
    }
    async fn load(&self, node: &Arc<NodeReference>, field: &str) -> Outcome<ObjectData> {
        let schema = self.context.full_schema();
        let selections = create_selections_from_text(schema, "Test", field, Default::default()).unwrap();
        let loaded = LazyEngineObjectData::Node(node.clone()).load(&selections, &self.context).await?;
        Ok(loaded.expect("a node is not null").data)
    }
}
fn data(fields: JsonValue) -> ObjectData {
    let schema = super::plain_schema(SDL);
    let mut data = EngineObjectDataBuilder::from(schema.schema().get_object("Test").unwrap().clone());
    for (name, value) in map(fields) {
        data.put(name, EngineValue::from(value));
    }
    data.build()
}

/// Several places can have the same reference, and each needs what it selects.
#[tokio::test]
async fn each_load_gives_what_its_place_selects() {
    let nodes = Nodes::new(|selector| match &*selector.selections.selections()[0].field_name {
        "name" => Ok(data(json!({ "name": "Ada" }))),
        "age" => Ok(data(json!({ "age": 42 }))),
        other => Err(error(&format!("{other} failed"))),
    });
    let node = nodes.reference("1");
    failure::<MessageError>(nodes.load(&node, "id").await);
    for (field, value) in [("name", json!("Ada")), ("age", json!(42))] {
        let loaded = nodes.load(&node, field).await.unwrap();
        assert_eq!([field], loaded.fetch_selections().await.unwrap()[..]);
        assert_eq!(Some(value), loaded.fetch(field).await.unwrap().to_json());
    }
}

/// The engine loads the node only after the resolver returned the reference, so a resolver must not wait for it.
#[tokio::test]
async fn only_the_id_can_be_read_from_a_reference() {
    let nodes = Nodes::new(|_| Ok(data(json!({ "name": "Ada" }))));
    let node = nodes.reference("1");
    nodes.load(&node, "name").await.unwrap();
    assert_eq!(Some(json!("1")), node.fetch("id").await.unwrap().to_json());
    assert_eq!(["id"], node.fetch_selections().await.unwrap()[..]);
    let error = node.fetch("name").now_or_never().expect("does not wait").unwrap_err();
    assert_eq!("`name` cannot be read from a reference to Test, which is not loaded", error.to_string());
}

#[tokio::test]
async fn a_type_without_a_node_resolver() {
    let nodes = Nodes::with(DispatcherRegistry::default());
    let error = failure::<MessageError>(nodes.load(&nodes.reference("1"), "name").await);
    assert_eq!("No node resolver found for type Test", error.to_string());
}

/// The resolver returns a reference to the node that `next` gives for an id.
fn chain(next: fn(u32) -> u32) -> Arc<Nodes> {
    let nodes: Arc<OnceLock<std::sync::Weak<Nodes>>> = Arc::default();
    let own = nodes.clone();
    let chain = Arc::new(Nodes::new(move |selector| {
        let id = next(selector.id.parse().unwrap());
        Ok(own.get().unwrap().upgrade().unwrap().reference(&id.to_string()))
    }));
    assert!(nodes.set(Arc::downgrade(&chain)).is_ok());
    chain
}

#[tokio::test]
async fn references_that_lead_to_each_other() {
    let nodes = chain(|id| id % 3 + 1);
    let error = failure::<MessageError>(nodes.load(&nodes.reference("1"), "name").await);
    assert_eq!("Node resolver for Test(1) returned a cycle of lazy object references", error.to_string());
}

#[tokio::test]
async fn references_that_never_end() {
    let nodes = chain(|id| id + 1);
    let error = failure::<SubqueryExecutionError>(nodes.load(&nodes.reference("1"), "name").await);
    assert!(error.to_string().contains("100 operations within each other"), "{error}");
}
