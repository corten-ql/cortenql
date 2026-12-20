use cortenql_errors::unset_field_exception::UnsetFieldException;
use serde_json::{json, Value};

use super::{failure, query_type};
use crate::api::engine_value::EngineValue;
use crate::api::resolved_engine_object_data::{ResolvedEngineObjectData, TypeInfo};

#[tokio::test]
async fn properties() {
    let query = query_type("x: Int");
    let mut builder = ResolvedEngineObjectData::builder(query.clone());
    let data = builder.put("x", json!(1)).put("y", Value::Null).build();
    assert!(data.object_type().ptr_eq(&query));
    assert_eq!(Ok(json!(1).into()), data.get("x"));
    assert_eq!(Ok(EngineValue::Null), data.get("y"));
    assert_eq!(Ok(EngineValue::Null), data.get_or_null("unset"));
    assert_eq!(Ok(vec!["x".to_owned(), "y".to_owned()]), data.get_selections());
    assert_eq!([true, true, false], ["x", "y", "unset"].map(|selection| data.is_present(selection)));

    assert_eq!(Ok(json!(1).into()), data.fetch("x").await);
    assert_eq!(Ok(EngineValue::Null), data.fetch_or_null("unset").await);
    assert_eq!(data.get_selections(), data.fetch_selections().await);
    failure::<UnsetFieldException>(data.fetch("unset").await);
    let error = failure::<UnsetFieldException>(data.get("unset"));
    assert!(error.to_string().contains("Please set a value for unset using the builder for Query"), "{error}");
}
#[test]
fn built_objects_do_not_change() {
    let mut builder = ResolvedEngineObjectData::builder(query_type("x: Int"));
    let first = builder.put("x", json!(1)).build();
    let second = builder.put("x", json!(2)).build();
    assert_eq!(Ok(json!(1).into()), first.get("x"));
    assert_eq!(Ok(json!(2).into()), second.get("x"));
}
#[test]
fn unset_field_messages() {
    let query = query_type("x: Int");
    let message = |field, details| UnsetFieldException::new(field, &TypeInfo(&query), details).to_string();
    assert!(message("x", None).contains("field Query.x"));
    assert!(message("y", None).contains("aliased field y"));
    assert!(message("x", Some("DETAILS")).contains("DETAILS"));
}
