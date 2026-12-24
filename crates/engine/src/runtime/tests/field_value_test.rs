use cortenql_errors::throwable::{CancellationException, IllegalStateException, Throwable};
use futures_util::future::{ready, BoxFuture, FutureExt};
use serde_json::json;

use super::{map, object_type, plain_schema};
use crate::api::engine_object_data::{EngineObject, EngineObjectData, GraphQLObjectType, SyncEngineObjectData};
use crate::api::engine_value::EngineValue;
use crate::api::resolved_engine_object_data::ResolvedEngineObjectData;
use crate::runtime::mat::{read_field, read_field_if_ready, ReadResult};

fn query_type() -> GraphQLObjectType {
    object_type(&plain_schema("type Query { name: String }"), "Query")
}

/// Returns the same for every selection. Without `selections`, listing them is a mistake.
struct TestObject {
    object_type: GraphQLObjectType,
    is_sync: bool,
    value: Result<EngineValue, Throwable>,
    selections: Option<Result<Vec<String>, Throwable>>,
}
impl TestObject {
    fn new(value: Result<EngineValue, Throwable>, selections: Option<Result<Vec<String>, Throwable>>) -> Self {
        Self { object_type: query_type(), is_sync: true, value, selections }
    }
}
impl EngineObject for TestObject {
    fn object_type(&self) -> &GraphQLObjectType {
        &self.object_type
    }
}
impl EngineObjectData for TestObject {
    fn fetch<'a>(&'a self, _: &'a str) -> BoxFuture<'a, Result<EngineValue, Throwable>> {
        unimplemented!()
    }
    fn fetch_or_null<'a>(&'a self, selection: &'a str) -> BoxFuture<'a, Result<EngineValue, Throwable>> {
        ready(self.get_or_null(selection)).boxed()
    }
    fn fetch_selections(&self) -> BoxFuture<'_, Result<Vec<String>, Throwable>> {
        ready(self.get_selections()).boxed()
    }
    fn as_sync(&self) -> Option<&dyn SyncEngineObjectData> {
        self.is_sync.then_some(self)
    }
}
impl SyncEngineObjectData for TestObject {
    fn get(&self, _: &str) -> Result<EngineValue, Throwable> {
        unimplemented!()
    }
    fn get_or_null(&self, _: &str) -> Result<EngineValue, Throwable> {
        self.value.clone()
    }
    fn is_present(&self, _: &str) -> bool {
        unimplemented!()
    }
    fn get_selections(&self) -> Result<Vec<String>, Throwable> {
        self.selections.clone().expect("the selections are not needed")
    }
}

fn failed(message: &str) -> Throwable {
    IllegalStateException(message.into()).into()
}
fn cancelled() -> Throwable {
    CancellationException { message: "cancelled".into(), cause: None }.into()
}

/// Reads with both functions, which must agree.
async fn read(source: &dyn EngineObjectData, field: &str) -> Result<ReadResult, Throwable> {
    let result = read_field(source, field).await;
    assert_eq!(result, read_field_if_ready(source, field).map(Option::unwrap));
    result
}

#[tokio::test]
async fn values_nulls_and_missing_fields() {
    let fields = map(json!({ "name": "Ada", "present": null })).into_iter();
    let fields = fields.map(|(name, value)| (name, value.into())).collect();
    let source = ResolvedEngineObjectData::new(query_type(), fields);
    let result = |value: EngineValue, field_is_missing| Ok(ReadResult { value, field_is_missing });
    assert_eq!(result(json!("Ada").into(), false), read(&source, "name").await);
    assert_eq!(result(EngineValue::Null, false), read(&source, "present").await);
    assert_eq!(result(EngineValue::Null, true), read(&source, "missing").await);
}
#[tokio::test]
async fn a_value_is_read_without_listing_selections() {
    let source = TestObject::new(Ok(json!("Ada").into()), None);
    assert!(!read(&source, "name").await.unwrap().field_is_missing);
}
#[tokio::test]
async fn failed_reads() {
    for error in [failed("getter"), cancelled()] {
        assert_eq!(Err(error.clone()), read(&TestObject::new(Err(error), None), "name").await);
    }
}
#[tokio::test]
async fn failed_listing_is_tolerated_unless_cancelled() {
    let source = TestObject::new(Ok(EngineValue::Null), Some(Err(failed("unsupported"))));
    assert!(!read(&source, "name").await.unwrap().field_is_missing);
    let error = cancelled();
    let source = TestObject::new(Ok(EngineValue::Null), Some(Err(error.clone())));
    assert_eq!(Err(error), read(&source, "name").await);
}

#[test]
fn not_ready() {
    let source = TestObject { is_sync: false, ..TestObject::new(Err(failed("unused")), None) };
    assert_eq!(Ok(None), read_field_if_ready(&source, "name"));
}
