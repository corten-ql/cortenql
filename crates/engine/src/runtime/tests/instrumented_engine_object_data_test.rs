// Ported from InstrumentedEngineObjectDataTest.kt
use std::any::Any;
use std::sync::{Arc, Mutex};

use serde_json::json;

use super::execution_test_helpers::error;
use super::{object_type, plain_schema};
use crate::api::engine_object_data::{EngineObjectData, SyncEngineObjectData};
use crate::api::engine_value::EngineValue;
use crate::api::resolved_engine_object_data::ResolvedEngineObjectData;
use crate::api::viaduct_resolver_instrumentation::{
    InstrumentFetchSelectionParameters, InstrumentationState, NoState, ResolverInstrumentationContext,
    SyncFetchFunction, ViaductResolverInstrumentation,
};
use crate::runtime::instrumentation::engine_object_data::InstrumentedEngineObjectData;

/// Writes down the reads, like `Foo.x`. Reading `forbidden` fails.
#[derive(Default)]
struct Reads(Mutex<Vec<String>>);
impl ViaductResolverInstrumentation for Reads {
    fn instrument_read_selection<'a>(
        &'a self,
        fetch: SyncFetchFunction<'a>,
        parameters: &'a InstrumentFetchSelectionParameters,
        _: Option<&'a Arc<dyn InstrumentationState>>,
    ) -> SyncFetchFunction<'a> {
        let (type_name, selection) = (parameters.parent_type_name.as_deref().unwrap(), &parameters.selection);
        self.0.lock().unwrap().push(format!("{type_name}.{selection}"));
        if selection == "forbidden" {
            return Box::new(|| Err(error("instrumentation failed")));
        }
        fetch
    }
}
impl Reads {
    fn take(&self) -> Vec<String> {
        std::mem::take(&mut *self.0.lock().unwrap())
    }
}

fn data(type_name: &str, fields: Vec<(&str, EngineValue)>) -> Arc<dyn SyncEngineObjectData> {
    let schema = plain_schema("type Query { x: Int } type Foo { x: Int } type Bar { y: Int }");
    let mut builder = ResolvedEngineObjectData::builder(object_type(&schema, type_name));
    for (name, value) in fields {
        builder.put(name, value);
    }
    builder.build()
}
fn instrumented(fields: Vec<(&str, EngineValue)>) -> (Arc<Reads>, Arc<dyn SyncEngineObjectData>) {
    let reads = Arc::new(Reads::default());
    let context = ResolverInstrumentationContext { instrumentation: reads.clone(), state: Arc::new(NoState) };
    (reads, InstrumentedEngineObjectData::wrap(data("Foo", fields), &context))
}
fn bar() -> EngineValue {
    EngineValue::from(data("Bar", vec![("y", json!(1).into())]))
}
fn is_wrapped(data: &Arc<dyn EngineObjectData>) -> bool {
    (&**data as &dyn Any).is::<InstrumentedEngineObjectData>()
}
fn json_of(value: EngineValue) -> serde_json::Value {
    value.to_json().unwrap()
}

#[tokio::test]
async fn reads_are_observed() {
    let (reads, foo) = instrumented(vec![("x", json!(1).into()), ("forbidden", json!(2).into())]);
    assert_eq!(json!(1), json_of(foo.get("x").unwrap()));
    assert_eq!(json!(1), json_of(foo.get_or_null("x").unwrap()));
    assert_eq!(json!(1), json_of(foo.fetch("x").await.unwrap()));
    assert_eq!(json!(1), json_of(foo.fetch_or_null("x").await.unwrap()));
    assert_eq!(["Foo.x"; 4], reads.take()[..]);

    assert!(foo.is_present("x") && !foo.is_present("missing"));
    assert_eq!(["x", "forbidden"], foo.get_selections().unwrap()[..]);
    assert_eq!("Foo", foo.object_type().name.as_str());
    assert!(reads.take().is_empty());

    // Also if they fail.
    assert!(foo.get("missing").unwrap_err().to_string().contains("missing"));
    assert!(foo.get("forbidden").unwrap_err().to_string().contains("instrumentation failed"));
    assert_eq!(["Foo.missing", "Foo.forbidden"], reads.take()[..]);
}

#[tokio::test]
async fn objects_in_the_data_are_observed() {
    let list = EngineValue::from(vec![EngineValue::Null, bar(), EngineValue::from(vec![bar()])]);
    let (reads, foo) = instrumented(vec![("bar", bar()), ("list", list)]);
    let EngineValue::Object(bar) = foo.get("bar").unwrap() else { panic!("expected an object") };
    let EngineValue::List(items) = foo.get("list").unwrap() else { panic!("expected a list") };
    let [EngineValue::Null, EngineValue::Object(item), EngineValue::List(nested)] = &*items else {
        panic!("expected the same items")
    };
    let [EngineValue::Object(nested)] = &**nested else { panic!("expected an object") };
    reads.take();
    for object in [&bar, item, nested] {
        assert_eq!(json!(1), json_of(object.fetch("y").await.unwrap()));
        assert_eq!(["Bar.y"], reads.take()[..]);
    }
}

#[test]
fn nothing_is_wrapped_without_need() {
    // A list of scalars is not copied.
    let list: EngineValue = vec![EngineValue::from(json!(1))].into();
    let EngineValue::List(original) = &list else { unreachable!() };
    let original = original.clone();
    let (_, foo) = instrumented(vec![("list", list)]);
    let EngineValue::List(read) = foo.get("list").unwrap() else { panic!("expected a list") };
    assert!(Arc::ptr_eq(&original, &read));

    // Data is only instrumented once, with the first context.
    let (first, foo) = instrumented(vec![("x", json!(1).into())]);
    let second = Arc::new(Reads::default());
    let context = ResolverInstrumentationContext { instrumentation: second.clone(), state: Arc::new(NoState) };
    let again = InstrumentedEngineObjectData::wrap(foo.clone(), &context);
    assert!(Arc::ptr_eq(&foo, &again));
    again.get("x").unwrap();
    assert_eq!((1, 0), (first.take().len(), second.take().len()));

    let (_, outer) = instrumented(vec![("foo", EngineValue::from(foo))]);
    let EngineValue::Object(inner) = outer.get("foo").unwrap() else { panic!("expected an object") };
    assert!(is_wrapped(&inner));
    let reads = |object: &Arc<dyn EngineObjectData>| object.as_sync().unwrap().get("x").map(json_of).unwrap();
    assert_eq!(json!(1), reads(&inner));
    assert_eq!(1, first.take().len());
}
