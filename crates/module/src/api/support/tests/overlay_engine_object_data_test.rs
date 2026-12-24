// Ported from OverlayEngineObjectDataTest.kt
use std::sync::Arc;

use cortenql_engine::api::engine_object_data::{
    EngineObject, EngineObjectData, GraphQLObjectType, SyncEngineObjectData,
};
use cortenql_engine::api::engine_value::EngineValue;
use cortenql_engine::api::resolved_engine_object_data::EngineObjectDataBuilder;
use cortenql_errors::throwable::Throwable;
use cortenql_errors::unset_field_exception::UnsetFieldException;
use futures_util::future::{BoxFuture, FutureExt};
use serde_json::{json, Value};

use super::schema;
use crate::api::support::overlay_engine_object_data::OverlayEngineObjectData;

fn object_type() -> GraphQLObjectType {
    schema("type Query { a: String  b: Int  c: String }").schema().get_object("Query").unwrap().clone()
}
fn object(fields: &[(&str, Value)]) -> Arc<dyn SyncEngineObjectData> {
    let mut builder = EngineObjectDataBuilder::from(object_type());
    fields.iter().for_each(|(name, value)| _ = builder.put(*name, value.clone()));
    builder.build()
}

#[tokio::test]
async fn fields_come_from_the_overlay_first() {
    let base = object(&[("a", json!("base")), ("b", json!(10))]);
    let data = OverlayEngineObjectData::new(object(&[("a", json!(null)), ("c", json!("overlay"))]), base).unwrap();
    for (field, expected) in [("a", json!(null)), ("b", json!(10)), ("c", json!("overlay"))] {
        let expected = EngineValue::from(expected);
        assert!(data.is_present(field));
        assert_eq!(expected, data.get(field).unwrap());
        assert_eq!(expected, data.get_or_null(field).unwrap());
        assert_eq!(expected, data.fetch(field).await.unwrap());
        assert_eq!(expected, data.fetch_or_null(field).await.unwrap());
    }
    assert_eq!(["a", "c", "b"], data.fetch_selections().await.unwrap()[..]);
    assert!(!data.is_present("missing"));
    assert!(data.get("missing").unwrap_err().is::<UnsetFieldException>());
    assert!(data.fetch("missing").await.unwrap_err().is::<UnsetFieldException>());
    assert!(data.get_or_null("missing").unwrap().is_null());
}

/// Fails if it is read.
struct Unreadable(GraphQLObjectType);
impl EngineObject for Unreadable {
    fn object_type(&self) -> &GraphQLObjectType {
        &self.0
    }
}
impl EngineObjectData for Unreadable {
    fn fetch<'a>(&'a self, selection: &'a str) -> BoxFuture<'a, Result<EngineValue, Throwable>> {
        async move { self.get(selection) }.boxed()
    }
    fn fetch_or_null<'a>(&'a self, selection: &'a str) -> BoxFuture<'a, Result<EngineValue, Throwable>> {
        self.fetch(selection)
    }
    fn fetch_selections(&self) -> BoxFuture<'_, Result<Vec<String>, Throwable>> {
        unreachable!()
    }
    fn as_sync(&self) -> Option<&dyn SyncEngineObjectData> {
        Some(self)
    }
}
impl SyncEngineObjectData for Unreadable {
    fn get(&self, _: &str) -> Result<EngineValue, Throwable> {
        Err(Throwable::message("unreadable"))
    }
    fn get_or_null(&self, selection: &str) -> Result<EngineValue, Throwable> {
        self.get(selection)
    }
    fn is_present(&self, selection: &str) -> bool {
        selection != "c"
    }
    fn get_selections(&self) -> Result<Vec<String>, Throwable> {
        unreachable!()
    }
}

#[test]
fn the_base_is_only_read_for_fields_that_are_not_replaced() {
    let object_type = object_type();
    let base = Arc::new(Unreadable(object_type.clone()));
    let once = OverlayEngineObjectData::new(object(&[("a", json!("first"))]), base).unwrap();
    let twice = OverlayEngineObjectData::new(object(&[("a", json!("second"))]), Arc::new(once)).unwrap();
    assert_eq!(&object_type, twice.object_type());
    assert_eq!(EngineValue::from(json!("second")), twice.get("a").unwrap());
    assert!(twice.is_present("b") && !twice.is_present("c"));
    assert_eq!("unreadable", (*twice.get("b").unwrap_err()).to_string());
    assert_eq!("unreadable", (*twice.get_or_null("b").unwrap_err()).to_string());
}

/// Each copy used to keep the one before it, and dropping or reading a long chain of them overflows the stack.
#[test]
fn copies_of_copies_are_not_a_chain() {
    let mut data: Arc<dyn SyncEngineObjectData> = object(&[("a", json!("base")), ("c", json!("base"))]);
    let first = object(&[("a", json!(1))]);
    let others = [object(&[("b", json!(2))]), object(&[("b", json!(3))])];
    for overlay in [first].iter().chain(others.iter().cycle().take(100_000)) {
        data = Arc::new(OverlayEngineObjectData::new(overlay.clone(), data).unwrap());
    }
    let read = |field| data.get(field).unwrap();
    assert_eq!([json!(1), json!(3), json!("base")].map(EngineValue::from), ["a", "b", "c"].map(read));
}
