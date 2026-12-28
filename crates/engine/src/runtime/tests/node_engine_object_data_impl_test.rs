// Ported from NodeEngineObjectDataImplTest.kt
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use cortenql_errors::throwable::{IllegalStateException, Kind};
use cortenql_errors::unset_field_exception::UnsetFieldException;
use futures_util::future::{join, BoxFuture, FutureExt};
use futures_util::poll;
use serde_json::{json, Value as JsonValue};

use super::execution_test_helpers::{error, Setup};
use super::{failure, map};
use crate::api::engine_execution_context::EngineExecutionContext;
use crate::api::engine_object_data::EngineObjectData;
use crate::api::engine_selection_set::EngineSelectionSet;
use crate::api::engine_value::EngineValue;
use crate::api::node_resolver_executor::{NodeResolverExecutor, NodeResults, NodeSelector};
use crate::api::resolved_engine_object_data::EngineObjectDataBuilder;
use crate::api::resolver_metadata::ResolverMetadata;
use crate::runtime::execution::context::EngineExecutionContextImpl;
use crate::runtime::object_data::lazy::NodeEngineObjectDataImpl;
use crate::runtime::resolvers::dispatcher::DispatcherRegistry;
use crate::runtime::resolvers::loaders::NodeResolverDispatcher;
use crate::runtime::select::create_selections_from_text;
use crate::runtime::value::Outcome;

type ObjectData = Arc<dyn EngineObjectData>;
type Resolve = Box<dyn Fn(String) -> BoxFuture<'static, Outcome<ObjectData>> + Send + Sync>;

/// Calls the closure with the first field that is selected.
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
        assert_eq!("testID", selector.id);
        let field = selector.selections.selections()[0].field_name.to_string();
        async move { Ok(NodeResults::from_iter([(selector.clone(), (self.1)(field).await)])) }.boxed()
    }
}

struct Node {
    data: Arc<NodeEngineObjectDataImpl>,
    context: EngineExecutionContextImpl,
}
const SDL: &str = "type Query { empty: Int } type Test { id: ID! name: String age: Int nickname: String }";

impl Node {
    fn new<F>(resolve: impl Fn(String) -> F + Send + Sync + 'static) -> Self
    where
        F: std::future::Future<Output = Outcome<ObjectData>> + Send + 'static,
    {
        let resolve: Resolve = Box::new(move |field| resolve(field).boxed());
        let resolver = Resolver(ResolverMetadata::for_mock("test-node-resolver"), resolve);
        let mut registry = DispatcherRegistry::default();
        registry.node_resolvers.insert("Test".into(), Arc::new(NodeResolverDispatcher::new(Arc::new(resolver))));
        Self::with(registry)
    }
    fn with(registry: DispatcherRegistry) -> Self {
        let context = EngineExecutionContextImpl::new(Setup::new(SDL).request_state());
        let object_type = context.full_schema().schema().get_object("Test").unwrap().clone();
        Self { data: Arc::new(NodeEngineObjectDataImpl::new("testID", object_type, Arc::new(registry), None)), context }
    }
    fn selections(&self, field: &str) -> Arc<dyn EngineSelectionSet> {
        create_selections_from_text(self.context.full_schema(), "Test", field, Default::default()).unwrap()
    }
    async fn resolve(&self, field: &str) -> Outcome<ObjectData> {
        self.data.resolve_data(&self.selections(field), &self.context).await
    }
    async fn read(&self, field: &str) -> Outcome<JsonValue> {
        Ok(self.data.fetch(field).await?.to_json().unwrap())
    }
    async fn fields(&self) -> Vec<String> {
        self.data.fetch_selections().await.unwrap()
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
/// The fields of the test node, each in an object of its own.
async fn each_field(field: String) -> Outcome<ObjectData> {
    Ok(match &*field {
        "name" => data(json!({"name": "testName"})),
        "age" => data(json!({"age": 42})),
        "nickname" => data(json!({"nickname": null})),
        other => return Err(error(&format!("{other} failed"))),
    })
}

#[tokio::test]
async fn reads_what_was_resolved() {
    let node = Node::new(each_field);
    assert_eq!(json!("testID"), node.read("id").await.unwrap());
    let mut reads = Box::pin(join(node.read("name"), node.read("age")));
    assert!(poll!(&mut reads).is_pending());

    let resolved = node.resolve("name").await.unwrap();
    assert_eq!(Some(json!("testName")), resolved.fetch("name").await.unwrap().to_json());
    let (name, age) = reads.await;
    assert_eq!(json!("testName"), name.unwrap());
    failure::<UnsetFieldException>(age);
    assert!(node.data.fetch_or_null("age").await.unwrap().is_null());

    // Later resolutions add fields, and one that fails takes none away.
    node.resolve("age").await.unwrap();
    failure::<IllegalStateException>(node.resolve("id").await);
    assert_eq!(json!(42), node.read("age").await.unwrap());
    assert_eq!(json!("testName"), node.read("name").await.unwrap());
    assert_eq!(["name", "age"], node.fields().await[..]);

    // Null is not the same as unset.
    node.resolve("nickname").await.unwrap();
    assert_eq!(json!(null), node.read("nickname").await.unwrap());
    assert!(node.fields().await.contains(&"nickname".into()));
}

#[tokio::test]
async fn the_first_value_of_a_field_counts() {
    let calls = AtomicUsize::new(0);
    let node = Node::new(move |_| {
        let name = ["first", "second"][calls.fetch_add(1, Ordering::SeqCst)];
        async move { Ok(data(json!({ "name": name }))) }
    });
    // The same selections would get the first result again.
    for (selections, expected) in [("name", "first"), ("name age", "second")] {
        let resolved = node.resolve(selections).await.unwrap();
        assert_eq!(Some(json!(expected)), resolved.fetch("name").await.unwrap().to_json());
    }
    assert_eq!(json!("first"), node.read("name").await.unwrap());
    assert_eq!(["name"], node.fields().await[..]);
}

#[tokio::test]
async fn a_success_counts_more_than_the_failure_of_the_first() {
    // One after the other, and with the failure last.
    let node = Node::new(each_field);
    failure::<IllegalStateException>(node.resolve("id").await);
    failure::<IllegalStateException>(node.read("age").await);
    node.resolve("age").await.unwrap();
    assert_eq!(json!(42), node.read("age").await.unwrap());
    assert_eq!(["age"], node.fields().await[..]);

    let release = Arc::new(tokio::sync::Notify::new());
    let released = release.clone();
    let node = Node::new(move |field| {
        let released = released.clone();
        async move {
            if field == "id" {
                released.notified().await;
            }
            each_field(field).await
        }
    });
    let mut first = Box::pin(node.resolve("id"));
    assert!(poll!(&mut first).is_pending());
    let mut read = Box::pin(node.read("age"));
    assert!(poll!(&mut read).is_pending());
    node.resolve("age").await.unwrap();
    assert_eq!(json!(42), read.await.unwrap());
    release.notify_one();
    failure::<IllegalStateException>(first.await);
    assert_eq!(json!(42), node.read("age").await.unwrap());
}

#[tokio::test]
async fn resolutions_that_can_not_succeed() {
    let node = Node::with(DispatcherRegistry::default());
    failure::<IllegalStateException>(node.resolve("name").await);
    failure::<IllegalStateException>(node.read("name").await);

    // The resolver gives a reference whose resolver gives the same reference.
    let inner: Arc<std::sync::OnceLock<ObjectData>> = Arc::default();
    let given = inner.clone();
    let node = Node::new(move |_| {
        let given = given.get().unwrap().clone();
        async move { Ok(given) }
    });
    assert!(inner.set(node.data.clone()).is_ok());
    let error = failure::<IllegalStateException>(node.resolve("name").await);
    let expected = "Node resolver for Test(testID) returned a cycle of lazy object references";
    assert_eq!(expected, (*error).to_string());
}

/// Nobody else finishes a resolution that was dropped.
#[tokio::test]
async fn readers_do_not_wait_for_a_dropped_resolution() {
    let node = Node::new(|_| std::future::pending());
    assert!(node.resolve("name").now_or_never().is_none());
    let error = node.read("name").now_or_never().expect("still waits").unwrap_err();
    assert!(error.kind() == Kind::Cancelled, "{error:?}");
}

/// The data refers to the request, so nothing keeps it after the end.
#[tokio::test]
async fn reads_after_the_request_ended_are_cancelled() {
    let node = Node::new(each_field);
    node.resolve("name").await.unwrap();
    node.context.request.release();
    let error = node.read("name").await.unwrap_err();
    assert!(error.kind() == Kind::Cancelled, "{error:?}");

    // A resolution can also end after the request.
    node.resolve("age").await.unwrap();
    let error = node.read("age").await.unwrap_err();
    assert!(error.kind() == Kind::Cancelled, "{error:?}");
}
