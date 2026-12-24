use std::sync::Arc;

use cortenql_errors::throwable::IllegalArgumentException;
use serde_json::json;

use super::{failure, object_data, query_type};
use crate::api::engine_value::{EngineValue, ParentManagedValue, StandardResolutionValue};

fn opaque() -> EngineValue {
    EngineValue::Opaque(Arc::new("inner"))
}
fn managed() -> EngineValue {
    EngineValue::ParentManaged(ParentManagedValue::new(opaque()).unwrap())
}
fn standard() -> EngineValue {
    EngineValue::StandardResolution(StandardResolutionValue::new(opaque()).unwrap())
}

#[test]
fn wrappers_keep_their_value() {
    for inner in [opaque(), EngineValue::Null] {
        assert_eq!(inner, *ParentManagedValue::new(inner.clone()).unwrap().value());
        assert_eq!(inner, *StandardResolutionValue::new(inner.clone()).unwrap().value());
    }
}
#[test]
fn wrappers_cannot_be_nested() {
    for inner in [managed(), standard()] {
        failure::<IllegalArgumentException>(ParentManagedValue::new(inner.clone()));
        failure::<IllegalArgumentException>(StandardResolutionValue::new(inner));
    }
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
