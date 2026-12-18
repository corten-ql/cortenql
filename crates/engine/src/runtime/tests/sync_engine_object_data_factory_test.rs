// Ported from SyncEngineObjectDataFactoryTest.kt. Upstream builds most results from a map, here they are
// written field by field.
use std::sync::{Arc, Mutex};
use std::time::Duration;

use futures_util::poll;
use serde_json::{json, Value as JsonValue};
use viaduct_errors::throwable::Throwable;

use super::execution_test_helpers::error;
use super::object_engine_result_test::Denied;
use super::{failure, key, key_with, object_type, schema, select, TestException};
use crate::api::checker_result::CheckerResult;
use crate::api::engine_object_data::{EngineObjectData, SyncEngineObjectData};
use crate::api::engine_schema::EngineSchema;
use crate::api::engine_selection_set::EngineSelectionSet;
use crate::api::engine_value::EngineValue;
use crate::api::graph_ql_error::GraphQLError;
use crate::api::result_path::ResultPath;
use crate::api::viaduct_resolver_instrumentation::{
    FetchSelectionInstrumentation, InstrumentFetchSelectionParameters, InstrumentationState, NoState,
    ResolverInstrumentationContext, ViaductResolverInstrumentation,
};
use crate::deferred::deferred::CompletableDeferred;
use crate::deferred::job::cancellation;
use crate::runtime::execution::field_resolution_result::{EngineResult, FieldErrorsException, FieldResolutionResult};
use crate::runtime::execution::object_engine_result::{
    new_cell_with, FieldCell, Key, ObjectEngineResult, SlotValue, ACCESS_CHECK_SLOT, RAW_VALUE_SLOT,
};
use crate::runtime::object_data::sync::{Reader, SyncProxyEngineObjectData};
use crate::runtime::value::Value;

type Slot = Value<SlotValue>;

const SDL: &str = "directive @bypassPolicyCheck on FIELD
    type Query { x: Int y: Int many(n: Int, all: Boolean): Int list: [Int] child: Child children: [Child] }
    type Child { name: String child: Child }";

fn result(engine_result: EngineResult) -> Slot {
    Value::Sync(SlotValue::Raw(Arc::new(FieldResolutionResult { engine_result, ..Default::default() })))
}
fn leaf(value: JsonValue) -> Slot {
    result(EngineResult::Leaf(value.into()))
}
fn allowed() -> Slot {
    Value::Sync(SlotValue::Checker(CheckerResult::Success))
}
fn denied() -> Slot {
    Value::Sync(SlotValue::Checker(CheckerResult::Error(Arc::new(Denied))))
}
fn item(raw: Slot, check: Slot) -> FieldCell {
    let cell = new_cell_with(|setter| {
        setter.set(RAW_VALUE_SLOT, raw)?;
        setter.set(ACCESS_CHECK_SLOT, check)
    });
    cell.unwrap()
}
fn list(items: Vec<FieldCell>) -> Slot {
    result(EngineResult::List(items.into()))
}
fn object(schema: &EngineSchema, type_name: &str, fields: Vec<(Key, Slot, Slot)>) -> ObjectEngineResult {
    let object = ObjectEngineResult::new(object_type(schema, type_name), None);
    for (key, raw, check) in fields {
        let written = object.compute_if_absent(&key, |setter| {
            setter.set(RAW_VALUE_SLOT, raw)?;
            setter.set(ACCESS_CHECK_SLOT, check)
        });
        written.unwrap();
    }
    object
}
fn child(schema: &EngineSchema, name: &str) -> EngineResult {
    EngineResult::Object(object(schema, "Child", vec![(key("name"), leaf(json!(name)), allowed())]))
}

const READER: Reader<'static> = Reader { error_message: "error", skip_access_check: false, instrumentation: None };

async fn read(
    reader: &Reader<'_>,
    object: &ObjectEngineResult,
    schema: &EngineSchema,
    selections: &str,
    path: Option<&ResultPath>,
) -> SyncProxyEngineObjectData {
    let type_name = object.object_type().name.as_str();
    let variables = json!({"n": 1});
    let selections: Arc<dyn EngineSelectionSet> = Arc::new(select(schema, type_name, selections, variables));
    reader.read(object, Some(&selections), path).await.unwrap()
}
/// Reads one field of `Query`.
async fn read_x(reader: &Reader<'_>, raw: Slot, check: Slot) -> Result<EngineValue, Throwable> {
    let schema = schema(SDL);
    let object = object(&schema, "Query", vec![(key("x"), raw, check)]);
    read(reader, &object, &schema, "x", None).await.get("x")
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
    let data = READER.read(&nothing, None, None).await.unwrap();
    assert!(data.get_selections().unwrap().is_empty());
    assert!(data.get("x").unwrap_err().to_string().contains("error"));

    let inner = object(&schema, "Child", vec![(key("child"), result(child(&schema, "b")), allowed())]);
    let fields = vec![
        (key("x"), leaf(json!(1)), allowed()),
        (key_with("x", Some("other"), json!({})), leaf(json!(2)), allowed()),
        (key("y"), result(EngineResult::Null), Value::Sync(SlotValue::Null)),
        (key_with("many", None, json!({"n": 1})), leaf(json!(3)), allowed()),
        (key_with("many", Some("more"), json!({"n": 2, "all": true})), leaf(json!(4)), allowed()),
        (key("child"), result(EngineResult::Object(inner)), allowed()),
    ];
    let object = object(&schema, "Query", fields);
    let selections = "x other: x y many(n: $n) more: many(n: 2, all: true) child { child { name } }";
    let data = read(&READER, &object, &schema, selections, None).await;
    let values = ["x", "other", "y", "many", "more"].map(|name| json_of(data.get(name)));
    assert_eq!([json!(1), json!(2), json!(null), json!(3), json!(4)], values);
    assert_eq!(["x", "other", "y", "many", "more", "child"], data.get_selections().unwrap()[..]);
    let inner = child_of(&data, "child");
    let innermost = child_of(inner.as_sync().unwrap(), "child");
    assert_eq!(json!("b"), json_of(innermost.as_sync().unwrap().get("name")));

    // Only what is selected can be read, under its own name.
    let data = read(&READER, &object, &schema, "other: x", None).await;
    assert_eq!(json!(2), json_of(data.get("other")));
    assert_eq!(["other"], data.get_selections().unwrap()[..]);
    assert!(data.get("x").is_err());
}

#[tokio::test]
async fn failures_are_kept_for_the_one_who_reads_the_field() {
    let failed = error("field failed");
    let error = || GraphQLError::new("item failed");
    let raw = Value::Failed(failed.clone());
    // The failure of the field comes before that of its check.
    for check in [allowed(), denied(), Value::Failed(super::execution_test_helpers::error("checker failed"))] {
        assert!(failed.same(&read_x(&READER, raw.clone(), check).await.unwrap_err()));
    }
    failure::<TestException>(read_x(&READER, leaf(json!(1)), denied()).await);

    let schema = schema(SDL);
    let bad = Value::Sync(SlotValue::Raw(Arc::new(FieldResolutionResult::from_errors(vec![error()]))));
    let items = vec![item(leaf(json!(1)), allowed()), item(bad, allowed()), item(leaf(json!(3)), allowed())];
    let fields =
        vec![(key("list"), list(items), allowed()), (key("x"), leaf(json!(1)), allowed()), (key("y"), raw, allowed())];
    let object = object(&schema, "Query", fields);
    let data = read(&READER, &object, &schema, "list x y", None).await;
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
    let data = read(&READER, &object, &schema, "x @bypassPolicyCheck list @bypassPolicyCheck", None).await;
    assert_eq!((json!(1), json!([2])), (json_of(data.get("x")), json_of(data.get("list"))));
    let data = read(&READER, &object, &schema, "x list", None).await;
    failure::<TestException>(data.get("x"));
    failure::<TestException>(data.get("list"));
}

#[tokio::test]
async fn checks_can_be_skipped() {
    let never = CompletableDeferred::<SlotValue>::new(None);
    let check = || Value::from_deferred(never.deferred());
    let skipping = Reader { skip_access_check: true, ..READER };
    assert_eq!(json!(1), json_of(read_x(&skipping, leaf(json!(1)), check()).await));
    let waiting = read_x(&READER, leaf(json!(1)), check());
    assert!(tokio::time::timeout(Duration::from_millis(50), waiting).await.is_err());
}

#[derive(Default)]
struct Recorder {
    started: Mutex<Vec<String>>,
    finished: Mutex<Vec<(String, Option<Throwable>)>>,
}
/// Kept apart because the callbacks need to own the recorder.
struct Recording(Arc<Recorder>);
impl ViaductResolverInstrumentation for Recording {
    fn begin_fetch_selection(
        &self,
        parameters: &InstrumentFetchSelectionParameters,
        _: Option<&Arc<dyn InstrumentationState>>,
    ) -> FetchSelectionInstrumentation {
        let InstrumentFetchSelectionParameters { selection, parent_type_name, result_path } = parameters;
        let path = result_path.as_ref().map(ToString::to_string).unwrap_or_default();
        let place = format!("{}.{selection} {path}", parent_type_name.as_deref().unwrap());
        self.0.started.lock().unwrap().push(place);
        let (recorder, selection) = (self.0.clone(), selection.clone());
        Box::new(move |failure| recorder.finished.lock().unwrap().push((selection, failure.cloned())))
    }
}
fn recording() -> (Arc<Recorder>, ResolverInstrumentationContext) {
    let recorder = Arc::new(Recorder::default());
    let instrumentation = Arc::new(Recording(recorder.clone()));
    (recorder, ResolverInstrumentationContext { instrumentation, state: Arc::new(NoState) })
}

#[tokio::test]
async fn selections_are_observed_with_their_paths() {
    let schema = schema(SDL);
    let items = ["a", "b"].map(|name| item(result(child(&schema, name)), allowed()));
    let inner = object(&schema, "Child", vec![(key("child"), result(child(&schema, "c")), allowed())]);
    let fields = vec![
        (key("children"), list(items.into()), allowed()),
        (key("child"), result(EngineResult::Object(inner)), allowed()),
    ];
    let object = object(&schema, "Query", fields);
    let selections = "children { name } child { child { name } }";
    let path = ResultPath::root().segment("query");
    for (path, expected) in [
        (
            Some(&path),
            [
                "Query.children /query/children",
                "Query.child /query/child",
                "Child.name /query/children[0]/name",
                "Child.name /query/children[1]/name",
                "Child.child /query/child/child",
                "Child.name /query/child/child/name",
            ],
        ),
        (None, ["Query.children ", "Query.child ", "Child.name ", "Child.name ", "Child.child ", "Child.name "]),
    ] {
        let (recorder, context) = recording();
        let reader = Reader { instrumentation: Some(&context), ..READER };
        read(&reader, &object, &schema, selections, path).await;
        assert_eq!(expected, recorder.started.lock().unwrap()[..]);
        assert_eq!(6, recorder.finished.lock().unwrap().len());
    }
}

#[tokio::test]
async fn observers_learn_when_the_values_are_there() {
    let failed = error("slot failed");
    for outcome in [Ok(json!(1)), Err(failed.clone()), Err(cancellation("slot cancelled"))] {
        let (recorder, context) = recording();
        let reader = Reader { instrumentation: Some(&context), ..READER };
        let raw = CompletableDeferred::<SlotValue>::new(None);
        let reading = read_x(&reader, Value::from_deferred(raw.deferred()), allowed());
        let mut reading = std::pin::pin!(reading);
        assert!(poll!(&mut reading).is_pending());
        assert_eq!(1, recorder.started.lock().unwrap().len());
        assert!(recorder.finished.lock().unwrap().is_empty());
        match &outcome {
            Ok(value) => {
                let Value::Sync(value) = leaf(value.clone()) else { unreachable!() };
                assert!(raw.complete(value));
            }
            Err(failure) if failure.is_cancellation() => {
                raw.deferred().cancel(failure.clone());
            }
            Err(failure) => assert!(raw.complete_exceptionally(failure.clone())),
        }
        let value = reading.await;
        let finished = recorder.finished.lock().unwrap();
        let [(selection, cause)] = &finished[..] else { panic!("expected one call") };
        assert_eq!("x", selection);
        match outcome {
            Ok(expected) => {
                assert_eq!(expected, json_of(value));
                assert!(cause.is_none());
            }
            Err(failure) if failure.is_cancellation() => {
                assert!(value.unwrap_err().is_cancellation() && cause.as_ref().unwrap().is_cancellation());
            }
            Err(failure) => assert!(failure.same(&value.unwrap_err()) && failure.same(cause.as_ref().unwrap())),
        }
    }
}
