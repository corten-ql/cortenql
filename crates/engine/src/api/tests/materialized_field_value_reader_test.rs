use cortenql_errors::throwable::{CancellationException, IllegalStateException, Throwable};
use futures_util::future::{ready, BoxFuture, FutureExt};
use serde_json::json;

use super::{object_data, query_type};
use crate::api::engine_object_data::{EngineObject, EngineObjectData, GraphQLObjectType, SyncEngineObjectData};
use crate::api::engine_value::EngineValue;
use crate::api::materialized_field_value_reader::{
    DefaultMaterializedFieldValueReader as Default_, MaterializedFieldValueReader, ReadResult,
};
use crate::api::resolution_policy::ResolutionPolicy;

/// Returns the same for every selection. Without `selections`, listing them is a mistake.
struct TestObject {
    object_type: GraphQLObjectType,
    is_sync: bool,
    value: Result<EngineValue, Throwable>,
    selections: Option<Result<Vec<String>, Throwable>>,
}
impl TestObject {
    fn new(value: Result<EngineValue, Throwable>, selections: Option<Result<Vec<String>, Throwable>>) -> Self {
        Self { object_type: query_type("name: String"), is_sync: true, value, selections }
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

/// Reads with all three methods, which must agree.
async fn read(source: &dyn EngineObjectData, field: &str) -> Result<ReadResult, Throwable> {
    let result = Default_.read(source, field, "alias").await;
    assert_eq!(result, Default_.read_if_ready(source, field, "alias").map(Option::unwrap));
    assert_eq!(result, Default_.read_for_coverage(source, field, "alias").await.map(Option::unwrap));
    result
}

#[tokio::test]
async fn values_nulls_and_missing_fields() {
    let source = object_data(&query_type("name: String"), json!({ "name": "Ada", "present": null }));
    let result = |value: EngineValue, field_is_missing| Ok(ReadResult { value, field_is_missing });
    assert_eq!(result(json!("Ada").into(), false), read(&*source, "name").await);
    assert_eq!(result(EngineValue::Null, false), read(&*source, "present").await);
    assert_eq!(result(EngineValue::Null, true), read(&*source, "missing").await);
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

struct CustomReader;
impl MaterializedFieldValueReader for CustomReader {
    fn read<'a>(
        &'a self,
        _: &'a dyn EngineObjectData,
        _: &'a str,
        _: &'a str,
    ) -> BoxFuture<'a, Result<ReadResult, Throwable>> {
        unimplemented!()
    }
}
#[test]
fn not_ready() {
    let source = TestObject { is_sync: false, ..TestObject::new(Err(failed("unused")), None) };
    assert_eq!(Ok(None), Default_.read_if_ready(&source, "name", "alias"));
    let ready = object_data(&query_type("name: String"), json!({ "name": "Ada" }));
    assert_eq!(Ok(None), CustomReader.read_if_ready(&*ready, "name", "alias"));
}
#[test]
fn inherits_the_policy() {
    let source = object_data(&query_type("name: String"), json!({}));
    for policy in [ResolutionPolicy::Standard, ResolutionPolicy::ParentManaged] {
        assert_eq!(policy, Default_.resolution_policy(&*source, policy));
    }
}
