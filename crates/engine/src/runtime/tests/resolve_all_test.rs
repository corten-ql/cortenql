//! Resolvers that get everything of one place at once.
use std::sync::{Arc, Mutex};

use cortenql_errors::error::{Kind, MessageError};
use futures_util::future::FutureExt;
use serde_json::json;

use super::execution_test_helpers::{error, Setup, TestNodeResolver, TestResolver};
use super::{failure, object_type, plain_schema};
use crate::api::engine_execution_context::EngineExecutionContext;
use crate::api::engine_object_data::{EngineObjectData, SyncEngineObjectData};
use crate::api::resolved_engine_object_data::ResolvedEngineObjectData;
use crate::dataloader::request_tasks::RequestTasks;
use crate::runtime::execution::context::EngineExecutionContextImpl;
use crate::runtime::object_data::lazy::NodeReference;
use crate::runtime::select::create_selections_from_text;

const SDL: &str = "type Query { user: User } type User { id: ID! name: String size: Int } type Group { id: ID! }";

/// The IDs of each batch.
type Batches = Arc<Mutex<Vec<Vec<String>>>>;

fn object(type_name: &str, id: &str) -> Arc<dyn SyncEngineObjectData> {
    let mut object = ResolvedEngineObjectData::builder(object_type(&plain_schema(SDL), type_name));
    object.put("id", json!(id));
    object.build()
}

#[tokio::test]
async fn a_field_of_several_objects_is_one_call() {
    let batches = Batches::default();
    let seen = batches.clone();
    let size = TestResolver::batching(move |selectors| {
        seen.lock().unwrap().push(vec![selectors.len().to_string()]);
        let result = |index| if index == 1 { Err(error("it broke")) } else { Ok(json!(index).into()) };
        (0..selectors.len()).map(result).collect()
    });
    let setup = Setup::new(SDL).resolver("User.size", size.on_object("User", "id"));
    let context: Arc<dyn EngineExecutionContext> = Arc::new(EngineExecutionContextImpl::new(setup.request_state()));
    let resolver = setup.registry.field_resolver("User", "size").unwrap();
    let objects = ["a", "b", "c"].map(|id| object("User", id)).to_vec();
    let results = RequestTasks::default().run(resolver.resolve_all(&Arc::default(), objects, None, &context)).await;
    let [first, second, third] = <[_; 3]>::try_from(results).unwrap();
    assert_eq!(Some(json!(0)), first.unwrap().to_json());
    failure::<MessageError>(second);
    assert_eq!(Some(json!(2)), third.unwrap().to_json());
    assert_eq!(vec![vec!["3"]], *batches.lock().unwrap());
}

/// References to nodes, and the context to resolve them in. The node "b" fails.
fn nodes(ids: &[(&str, &str)]) -> (Vec<Arc<NodeReference>>, EngineExecutionContextImpl, Batches) {
    let batches = Batches::default();
    let resolver = |type_name: &'static str| {
        let seen = batches.clone();
        TestNodeResolver::batching(type_name, move |selectors| {
            seen.lock().unwrap().push(selectors.iter().map(|selector| selector.id.clone()).collect());
            let result = |id: &str| if id == "b" { Err(error("it broke")) } else { Ok(object(type_name, id) as _) };
            selectors.iter().map(|selector| result(&selector.id)).collect()
        })
    };
    let setup = Setup::new(SDL).node_resolver(resolver("User")).node_resolver(resolver("Group"));
    let context = EngineExecutionContextImpl::new(setup.request_state());
    let reference = |(type_name, id): &(&str, &str)| {
        let object_type = object_type(context.full_schema(), type_name);
        context.create_node_reference(id, &object_type)
    };
    (ids.iter().map(reference).collect(), context, batches)
}

#[tokio::test]
async fn several_nodes_are_one_call() {
    let (users, context, batches) = nodes(&[("User", "a"), ("User", "b"), ("User", "c")]);
    let selections = create_selections_from_text(context.full_schema(), "User", "id", Default::default()).unwrap();
    let results = RequestTasks::default().run(NodeReference::resolve_all(&users, &selections, &context)).await;
    let [first, second, third] = &results[..] else { panic!("{} results", results.len()) };
    assert_eq!(Some(json!("a")), first.as_ref().unwrap().fetch("id").await.unwrap().to_json());
    failure::<MessageError>(second.clone());
    assert_eq!(Some(json!("c")), third.as_ref().unwrap().fetch("id").await.unwrap().to_json());
    assert_eq!(vec![vec!["a", "b", "c"]], *batches.lock().unwrap());
    // Who reads a node gets what was loaded.
    assert_eq!(["id"], users[0].fetch_selections().await.unwrap()[..]);
    failure::<MessageError>(users[1].fetch_selections().await);
}

#[tokio::test]
async fn nodes_of_several_types_are_one_call_for_each() {
    let (nodes, context, batches) = nodes(&[("User", "a"), ("Group", "g"), ("User", "c")]);
    let selections = create_selections_from_text(context.full_schema(), "User", "id", Default::default()).unwrap();
    let results = RequestTasks::default().run(NodeReference::resolve_all(&nodes, &selections, &context)).await;
    let types = results.into_iter().map(|node| node.unwrap().object_type().name.to_string()).collect::<Vec<_>>();
    assert_eq!(["User", "Group", "User"], types[..]);
    assert_eq!(2, batches.lock().unwrap().len());
}

/// Nobody else finishes resolutions that were dropped.
#[tokio::test]
async fn readers_do_not_wait_for_dropped_resolutions() {
    let (users, context, _) = nodes(&[("User", "a"), ("User", "c")]);
    let selections = create_selections_from_text(context.full_schema(), "User", "id", Default::default()).unwrap();
    let resolve = RequestTasks::default();
    // The first poll only registers the batch.
    assert!(resolve.run(NodeReference::resolve_all(&users, &selections, &context)).now_or_never().is_none());
    for user in users {
        let error = user.fetch_selections().now_or_never().expect("still waits").unwrap_err();
        assert!(error.kind() == Kind::Cancelled, "{error:?}");
    }
}
