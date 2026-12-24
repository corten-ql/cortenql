use cortenql_errors::throwable::{IllegalArgumentException, IllegalStateException};
use serde_json::{json, Value};

use super::{failure, map};
use crate::api::input_value_reader::InputValueReader;

fn read(path: &str, value: Value) -> Result<Option<Value>, IllegalStateException> {
    InputValueReader::new(path.split('.').map(str::to_owned).collect()).unwrap().read(&map(value))
}

#[test]
fn empty_path() {
    failure::<IllegalArgumentException>(InputValueReader::new(Vec::new()));
}
#[test]
fn paths_end_at_any_value() {
    assert_eq!(Ok(None), read("x", json!({})));
    assert_eq!(Ok(None), read("x.y", json!({ "x": {} })));
    for value in [json!(1), json!([1]), json!({ "a": "A" })] {
        assert_eq!(Ok(Some(value.clone())), read("x", json!({ "x": value })));
        assert_eq!(Ok(Some(value.clone())), read("x.y.z", json!({ "x": { "y": { "z": value } } })));
    }
}
#[test]
fn paths_go_only_through_objects() {
    assert_eq!(Ok(Some(Value::Null)), read("x.y", json!({ "x": null })));
    let error = failure::<IllegalStateException>(read("x.y", json!({ "x": 1 })));
    assert_eq!("Expected Map value but found: 1", (*error).to_string());
    failure::<IllegalStateException>(read("x.y", json!({ "x": [1] })));
}
