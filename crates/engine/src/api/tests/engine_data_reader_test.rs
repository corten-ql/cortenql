use std::sync::Arc;

use cortenql_errors::throwable::{IllegalArgumentException, IllegalStateException, Throwable};
use serde_json::{json, Value};

use super::{failure, object_data, query_type};
use crate::api::engine_data_reader::EngineDataReader;
use crate::api::engine_object_data::SyncEngineObjectData;
use crate::api::engine_value::EngineValue;
use crate::api::resolved_engine_object_data::ResolvedEngineObjectData;

const FIELDS: &str = "int: Int ints: [Int] query: Query";

fn data(values: Value) -> Arc<dyn SyncEngineObjectData> {
    object_data(&query_type(FIELDS), values)
}
fn read(path: &[&str], data: &Arc<dyn SyncEngineObjectData>) -> Result<EngineValue, Throwable> {
    EngineDataReader::new(path.iter().map(|step| step.to_string()).collect()).unwrap().read(data)
}

#[test]
fn empty_path_gives_the_root() {
    let data = data(json!({}));
    assert_eq!(EngineValue::from(data.clone()), read(&[], &data).unwrap());
}
#[test]
fn paths_cannot_have_empty_steps() {
    failure::<IllegalArgumentException>(EngineDataReader::new(vec![String::new()]));
}
#[test]
fn reads_fields() {
    let data = data(json!({ "int": 1, "ints": [1, 2] }));
    assert_eq!(Some(json!(1)), read(&["int"], &data).unwrap().to_json());
    assert_eq!(Some(json!([1, 2])), read(&["ints"], &data).unwrap().to_json());
}
#[test]
fn null_ends_the_path() {
    let data = data(json!({ "int": null, "query": null }));
    assert!(read(&["int"], &data).unwrap().is_null());
    assert!(read(&["query", "int"], &data).unwrap().is_null());
}
#[test]
fn reads_through_objects() {
    let mut outer = ResolvedEngineObjectData::builder(query_type(FIELDS));
    outer.put("query", data(json!({ "int": 1 })));
    assert_eq!(Some(json!(1)), read(&["query", "int"], &outer.build()).unwrap().to_json());
}
#[test]
fn does_not_read_through_other_values() {
    let data = data(json!({ "int": 1, "ints": [1] }));
    let error = failure::<IllegalStateException>(read(&["int", "x"], &data));
    assert!(error.to_string().ends_with("at step 1 of path int.x, but found 1"), "{error}");
    failure::<IllegalStateException>(read(&["ints", "x"], &data));
}
