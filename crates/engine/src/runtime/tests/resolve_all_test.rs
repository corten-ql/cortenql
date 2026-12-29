//! Resolvers that get everything of one place at once.
use std::sync::{Arc, Mutex};

use cortenql_errors::error::MessageError;
use serde_json::json;

use super::execution_test_helpers::{error, Setup, TestResolver};
use super::{failure, object_type, plain_schema};
use crate::api::engine_execution_context::EngineExecutionContext;
use crate::api::engine_object_data::SyncEngineObjectData;
use crate::api::resolved_engine_object_data::ResolvedEngineObjectData;
use crate::dataloader::request_tasks::RequestTasks;
use crate::runtime::execution::context::EngineExecutionContextImpl;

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
