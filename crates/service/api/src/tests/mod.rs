mod code_injector_test;
mod error_builder_test;
mod error_reporter_test;
mod execution_input_test;
mod global_id_codec_default_test;
mod graph_ql_error_test;
mod input_stream_source_test;
mod resolver_error_builder_test;
mod schema_id_test;
mod tenant_module_injector_factory_test;

use serde_json::{Map, Value};
use vd_shared_graphql::source_location::SourceLocation;

use crate::graph_ql_error::PathSegment;

fn location(line: i32, column: i32) -> SourceLocation {
    SourceLocation::new(line, column, None)
}

fn object(value: Value) -> Map<String, Value> {
    match value {
        Value::Object(map) => map,
        other => panic!("not an object: {other}"),
    }
}

/// `response_path![ "user", 0 ]`
macro_rules! response_path {
    ($($segment:expr),*) => { vec![$($crate::graph_ql_error::PathSegment::from($segment)),*] };
}
use response_path;

#[test]
fn path_segments_convert_to_json_and_text() {
    let path = response_path!["users", 2, String::from("name")];
    let json: Vec<Value> = path.iter().map(Value::from).collect();
    assert_eq!(serde_json::json!(["users", 2, "name"]), Value::from(json));
    let text: Vec<String> = path.iter().map(PathSegment::to_string).collect();
    assert_eq!("users.2.name", text.join("."));
}
