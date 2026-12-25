// Ported from SyncEngineObjectDataFactoryTest.kt. Upstream builds most results from a map, here they are
// written field by field.
use std::sync::Arc;
use std::time::Duration;

use cortenql_errors::throwable::Throwable;
use serde_json::{json, Value as JsonValue};

use super::execution_test_helpers::error;
use super::object_engine_result_test::Denied;
use super::{failure, key, key_with, object_type, schema, select, TestException};
use crate::api::checker_result::CheckerResult;
use crate::api::engine_object_data::{EngineObjectData, SyncEngineObjectData};
use crate::api::engine_schema::EngineSchema;
use crate::api::engine_selection_set::EngineSelectionSet;
use crate::api::engine_value::EngineValue;
use crate::api::graphql_error::GraphQLError;
use crate::runtime::execution::field_resolution_result::{EngineResult, FieldErrorsException, FieldResolutionResult};
use crate::runtime::execution::object_engine_result::{FieldCell, Key, ObjectEngineResult, SlotValue};
use crate::runtime::object_data::sync::{Reader, SyncProxyEngineObjectData};
use crate::runtime::value::Value;

type Slot = Value<SlotValue>;

const SDL: &str = "directive @bypassPolicyCheck on FIELD
    type Query { x: Int y: Int many(n: Int, all: Boolean): Int list: [Int] child: Child children: [Child] }
    type Child { name: String child: Child }";

fn result(engine_result: EngineResult) -> Slot {
    Value::Ready(SlotValue::Raw(Arc::new(FieldResolutionResult { engine_result, ..Default::default() })))
}
fn leaf(value: JsonValue) -> Slot {
    result(EngineResult::Leaf(value.into()))
}
fn allowed() -> Slot {
    Value::Ready(SlotValue::Checker(CheckerResult::Success))
}
fn denied() -> Slot {
    Value::Ready(SlotValue::Checker(CheckerResult::Error(Arc::new(Denied))))
}
fn item(raw: Slot, check: Slot) -> FieldCell {
    FieldCell::from([raw, check])
}
fn list(items: Vec<FieldCell>) -> Slot {
    result(EngineResult::List(items.into()))
}
fn object(schema: &EngineSchema, type_name: &str, fields: Vec<(Key, Slot, Slot)>) -> ObjectEngineResult {
    let object = ObjectEngineResult::new(object_type(schema, type_name));
    for (key, raw, check) in fields {
        object.compute_if_absent(&key, || Ok([raw, check])).unwrap();
    }
    object
}
fn child(schema: &EngineSchema, name: &str) -> EngineResult {
    EngineResult::Object(object(schema, "Child", vec![(key("name"), leaf(json!(name)), allowed())]))
}

const READER: Reader<'static> = Reader { error_message: "error", skip_access_check: false, fails_without_value: false };

async fn read(
    reader: &Reader<'_>,
    object: &ObjectEngineResult,
    schema: &EngineSchema,
    selections: &str,
) -> SyncProxyEngineObjectData {
    let type_name = object.object_type().name.as_str();
    let variables = json!({"n": 1});
    let selections: Arc<dyn EngineSelectionSet> = Arc::new(select(schema, type_name, selections, variables));
    reader.read(object, Some(&selections)).await.unwrap()
}
/// Reads one field of `Query`.
async fn read_x(reader: &Reader<'_>, raw: Slot, check: Slot) -> Result<EngineValue, Throwable> {
    let schema = schema(SDL);
    let object = object(&schema, "Query", vec![(key("x"), raw, check)]);
    read(reader, &object, &schema, "x").await.get("x")
}
fn json_of(value: Result<EngineValue, Throwable>) -> JsonValue {
    value.unwrap().to_json().unwrap()
}
fn child_of(data: &dyn SyncEngineObjectData, name: &str) -> Arc<dyn EngineObjectData> {
    match data.get(name).unwrap() {
        EngineValue::Object(child) => child,
        other => panic!("expected an object, got {other:?}"),
    }
}

#[tokio::test]
async fn fields_of_objects() {
    let schema = schema(SDL);
    let nothing = object(&schema, "Query", vec![]);
    let data = READER.read(&nothing, None).await.unwrap();
    assert!(data.get_selections().unwrap().is_empty());
    assert!(data.get("x").unwrap_err().to_string().contains("error"));

    let inner = object(&schema, "Child", vec![(key("child"), result(child(&schema, "b")), allowed())]);
    let fields = vec![
        (key("x"), leaf(json!(1)), allowed()),
        (key_with("x", Some("other"), json!({})), leaf(json!(2)), allowed()),
        (key("y"), result(EngineResult::Null), Value::Ready(SlotValue::Null)),
        (key_with("many", None, json!({"n": 1})), leaf(json!(3)), allowed()),
        (key_with("many", Some("more"), json!({"n": 2, "all": true})), leaf(json!(4)), allowed()),
        (key("child"), result(EngineResult::Object(inner)), allowed()),
    ];
    let object = object(&schema, "Query", fields);
    let selections = "x other: x y many(n: $n) more: many(n: 2, all: true) child { child { name } }";
    let data = read(&READER, &object, &schema, selections).await;
    let values = ["x", "other", "y", "many", "more"].map(|name| json_of(data.get(name)));
    assert_eq!([json!(1), json!(2), json!(null), json!(3), json!(4)], values);
    assert_eq!(["x", "other", "y", "many", "more", "child"], data.get_selections().unwrap()[..]);
    let inner = child_of(&data, "child");
    let innermost = child_of(inner.as_sync().unwrap(), "child");
    assert_eq!(json!("b"), json_of(innermost.as_sync().unwrap().get("name")));

    // Only what is selected can be read, under its own name.
    let data = read(&READER, &object, &schema, "other: x").await;
    assert_eq!(json!(2), json_of(data.get("other")));
    assert_eq!(["other"], data.get_selections().unwrap()[..]);
    assert!(data.get("x").is_err());
}

// Not from upstream, which waits forever for the field with the argument of the interface.
#[tokio::test]
async fn arguments_have_the_defaults_of_the_object_type() {
    let schema = schema(
        "type Query { named: [Named] }
        interface Named { name(size: Int = 1): String }
        type User implements Named { name(size: Int): String }",
    );
    let user = object(&schema, "User", vec![(key("name"), leaf(json!("Ada")), allowed())]);
    let users = list(vec![item(result(EngineResult::Object(user)), allowed())]);
    let query = object(&schema, "Query", vec![(key("named"), users, allowed())]);
    let data = tokio::time::timeout(Duration::from_secs(1), read(&READER, &query, &schema, "named { name }")).await;
    let EngineValue::List(users) = data.expect("the field has a result").get("named").unwrap() else {
        panic!("expected a list");
    };
    let EngineValue::Object(user) = &users[0] else { panic!("expected an object") };
    assert_eq!(json!("Ada"), json_of(user.as_sync().unwrap().get("name")));
}

#[tokio::test]
async fn failures_are_kept_for_the_one_who_reads_the_field() {
    let failed = error("field failed");
    let error = || GraphQLError::new("item failed");
    let raw = Value::Failed(failed.clone());
    assert!(failed.same(&read_x(&READER, raw.clone(), allowed()).await.unwrap_err()));
    // The failure of the check hides that of the field.
    failure::<TestException>(read_x(&READER, raw.clone(), denied()).await);
    let of_check = super::execution_test_helpers::error("checker failed");
    assert!(of_check.same(&read_x(&READER, raw.clone(), Value::Failed(of_check.clone())).await.unwrap_err()));
    failure::<TestException>(read_x(&READER, leaf(json!(1)), denied()).await);

    let schema = schema(SDL);
    let bad = Value::Ready(SlotValue::Raw(Arc::new(FieldResolutionResult::from_errors(vec![error()]))));
    let items = vec![item(leaf(json!(1)), allowed()), item(bad, allowed()), item(leaf(json!(3)), allowed())];
    let fields =
        vec![(key("list"), list(items), allowed()), (key("x"), leaf(json!(1)), allowed()), (key("y"), raw, allowed())];
    let object = object(&schema, "Query", fields);
    let data = read(&READER, &object, &schema, "list x y").await;
    assert_eq!(json!(1), json_of(data.get("x")));
    assert!(data.get("y").is_err() && data.is_present("y"));
    let failure = failure::<FieldErrorsException>(data.get("list"));
    assert_eq!(vec![error()], failure.downcast_ref::<FieldErrorsException>().unwrap().errors);
}

#[tokio::test]
async fn a_directive_of_the_field_can_allow_what_was_denied() {
    let schema = schema(SDL);
    let fields = vec![
        (key("x"), leaf(json!(1)), denied()),
        (key("list"), list(vec![item(leaf(json!(2)), denied())]), allowed()),
    ];
    let object = object(&schema, "Query", fields);
    let data = read(&READER, &object, &schema, "x @bypassPolicyCheck list @bypassPolicyCheck").await;
    assert_eq!((json!(1), json!([2])), (json_of(data.get("x")), json_of(data.get("list"))));
    let data = read(&READER, &object, &schema, "x list").await;
    failure::<TestException>(data.get("x"));
    failure::<TestException>(data.get("list"));
}

#[tokio::test]
async fn checks_can_be_skipped() {
    let check = || Value::pending(std::future::pending());
    let skipping = Reader { skip_access_check: true, ..READER };
    assert_eq!(json!(1), json_of(read_x(&skipping, leaf(json!(1)), check()).await));
    let waiting = read_x(&READER, leaf(json!(1)), check());
    assert!(tokio::time::timeout(Duration::from_millis(50), waiting).await.is_err());
}
