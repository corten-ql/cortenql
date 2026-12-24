use std::sync::Arc;

use serde_json::json;

use super::{object_data, query_type};
use crate::api::engine_value::EngineValue;

fn opaque() -> EngineValue {
    EngineValue::Opaque(Arc::new("inner"))
}

#[test]
fn json_conversions() {
    let json = json!([1, null, ["a"], { "scalar": [true] }]);
    let value = EngineValue::from(json.clone());
    assert!(matches!(&value, EngineValue::List(items) if items[1].is_null()));
    assert_eq!(Some(json), value.to_json());
    assert_eq!(None, EngineValue::from(vec![value, opaque()]).to_json());
}
#[test]
fn objects_compare_by_identity_and_print_only_their_type() {
    let query = query_type("x: Int");
    let object = EngineValue::from(object_data(&query, json!({ "x": 12345 })));
    assert_eq!(object, object.clone());
    assert_ne!(object, EngineValue::from(object_data(&query, json!({ "x": 12345 }))));
    assert_eq!("[Object(Query), 1]", format!("{:?}", EngineValue::from(vec![object, json!(1).into()])));
}
