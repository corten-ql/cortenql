// Ported from SyncProxyEngineObjectDataTest.kt
use apollo_compiler::collections::{IndexMap, IndexSet};
use serde_json::json;
use viaduct_errors::throwable::Throwable;

use super::execution_test_helpers::error;
use super::{object_type, plain_schema};
use crate::api::engine_object_data::{EngineObject, EngineObjectData, SyncEngineObjectData};
use crate::api::engine_value::EngineValue;
use crate::runtime::sync_engine_object_data::SyncProxyEngineObjectData;

/// `x` is 1, `empty` is null, reading `failed` fails, and `excluded` was not selected because of a directive.
fn data(failure: &Throwable, message: Option<&str>) -> SyncProxyEngineObjectData {
    let schema = plain_schema("type Query { x: Int }");
    let data = [
        ("x", Ok(json!(1).into())),
        ("empty", Ok(EngineValue::Null)),
        ("failed", Err(failure.clone())),
    ];
    let data: IndexMap<_, _> = data.into_iter().map(|(name, value)| (name.to_owned(), value)).collect();
    let excluded: IndexSet<_> = ["excluded".to_owned()].into_iter().collect();
    SyncProxyEngineObjectData::new(object_type(&schema, "Query"), data, message.map(Into::into), excluded)
}

#[tokio::test]
async fn values_and_failures() {
    let failure = error("denied");
    let data = data(&failure, None);
    for (name, expected) in [("x", json!(1)), ("empty", json!(null)), ("excluded", json!(null))] {
        for value in [data.get(name), data.get_or_null(name), data.fetch(name).await, data.fetch_or_null(name).await] {
            assert_eq!(expected, value.unwrap().to_json().unwrap(), "{name}");
        }
        assert!(data.is_present(name), "{name}");
    }
    let name = "failed";
    for value in [data.get(name), data.get_or_null(name), data.fetch(name).await, data.fetch_or_null(name).await] {
        assert!(failure.same(&value.unwrap_err()));
    }
    assert!(data.is_present("failed"));
    assert_eq!(["x", "empty", "failed"], data.get_selections().unwrap()[..]);
    assert_eq!(["x", "empty", "failed"], data.fetch_selections().await.unwrap()[..]);
    assert_eq!("Query", data.object_type().name.as_str());
    assert!(format!("{data:?}").starts_with("SyncProxyEngineObjectData(type=Query, data={"));
}

#[tokio::test]
async fn what_was_not_selected() {
    let failure = error("denied");
    for (message, expected) in [
        (None, "Please set a value for missing using the builder for Query"),
        (Some("add it to the selections"), "add it to the selections"),
    ] {
        let data = data(&failure, message);
        assert!(!data.is_present("missing"));
        for value in [data.get("missing"), data.fetch("missing").await] {
            let failure = value.unwrap_err();
            assert_eq!("UnsetFieldException", failure.class_name().rsplit(['.', ':']).next().unwrap());
            assert!(failure.to_string().contains(expected), "{failure}");
        }
        for value in [data.get_or_null("missing"), data.fetch_or_null("missing").await] {
            assert!(matches!(value.unwrap(), EngineValue::Null));
        }
    }
}
