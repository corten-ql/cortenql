//! What the tests of selective resolvers share.
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use futures_util::future::FutureExt;
use serde_json::{json, Value as JsonValue};

use super::harness::*;
use crate::api::engine_selection_set::EngineSelectionSet;
use crate::api::engine_value::EngineValue;
use crate::runtime::instrumentation::{Call, Instrumentation, ResolverCall};

pub type Selections = Arc<dyn EngineSelectionSet>;

/// Counts calls. Clones share the count.
#[derive(Clone, Default)]
pub struct Count(Arc<AtomicUsize>);
impl Count {
    /// The number of calls before this one.
    pub fn next(&self) -> usize {
        self.0.fetch_add(1, Ordering::SeqCst)
    }
    pub fn get(&self) -> usize {
        self.0.load(Ordering::SeqCst)
    }
}

/// Those of the fields that are selected, also in the objects below.
pub fn pick(selections: &Selections, type_name: &str, fields: JsonValue) -> JsonValue {
    let object_type = selections.schema().schema().get_object(type_name).unwrap().clone();
    let is_selected = |(name, _): &(String, JsonValue)| selections.contains_field(type_name, name).unwrap();
    let fields = map(fields).into_iter().filter(is_selected).map(|(name, value)| {
        let field_type = object_type.fields[name.as_str()].ty.inner_named_type();
        let pick_below = |value: JsonValue| match value {
            JsonValue::Object(_) => {
                pick(&selections.selection_set_for_field(type_name, &name).unwrap(), field_type, value)
            }
            other => other,
        };
        let value = match value {
            JsonValue::Array(items) => items.into_iter().map(pick_below).collect(),
            other => pick_below(other),
        };
        (name, value)
    });
    JsonValue::Object(fields.collect())
}

/// Requires a number from the object, and multiplies it.
pub fn times(type_name: &str, field: &'static str, factor: i64) -> Resolver {
    Resolver::new(move |call| std::future::ready(call.object.int(field).map(|value| json!(value * factor))))
        .object(required(type_name, field))
}
/// Refers to the node with this ID.
pub fn refer(type_name: &'static str, id: &'static str) -> Resolver {
    Resolver::new(move |call| std::future::ready(Ok(call.node(type_name, id))))
}
pub fn selective_node(
    type_name: &'static str,
    resolve: impl Fn(&str, &Selections) -> Outcome<JsonValue> + Send + Sync + 'static,
) -> NodeResolver {
    NodeResolver::new(move |selector, context| {
        let fields = resolve(&selector.id, &selector.selections);
        std::future::ready(fields.map(|fields| object(context.full_schema(), type_name, fields)))
    })
    .selective()
}

/// Where a `Foo` comes from that has only the selected fields.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Source {
    Field,
    Node,
}
pub const SOURCES: [Source; 2] = [Source::Field, Source::Node];
impl Source {
    /// `Query.foo` gives the `Foo` with these fields. `Foo` becomes a node if needed.
    pub fn module(
        self,
        sdl: &str,
        resolve: impl Fn(&Selections) -> Outcome<JsonValue> + Send + Sync + 'static,
    ) -> Module {
        if self == Source::Node {
            let sdl = sdl.replace("type Foo {", "type Foo implements Node { id: ID!,");
            let foo = selective_node("Foo", move |_, selections| resolve(selections));
            return module(&sdl).field("Query.foo", refer("Foo", "foo")).node("Foo", foo);
        }
        let foo = Resolver::new(move |call| {
            let fields = resolve(call.selections.as_ref().unwrap());
            std::future::ready(fields.map(|fields| call.new_object("Foo", fields)))
        });
        module(sdl).field("Query.foo", foo.selective())
    }
}

/// Checks the data and the only error. The message has to contain the given one.
#[track_caller]
pub fn assert_fails<'a>(
    runner: &'a Runner,
    query: &'a str,
    expected: JsonValue,
    path: &'a str,
    message: &'a str,
) -> impl std::future::Future<Output = ()> + 'a {
    let caller = std::panic::Location::caller();
    async move {
        let result = runner.run(query).await;
        let errors = errors(&result);
        assert_eq!(expected, data(&result), "at {caller}: {errors:?}");
        assert_eq!(vec![path.to_owned()], error_paths(&result), "at {caller}: {errors:?}");
        assert!(errors[0].contains(message), "at {caller}: {errors:?}");
    }
}

/// Records the calls of resolvers, and the messages of those that failed.
#[derive(Default)]
pub struct Recording(Mutex<Vec<(String, Option<String>)>>);
impl Recording {
    /// How the calls of a resolver ended. `resolver` is like `Type.field` or `Node:Type`.
    pub fn calls(&self, resolver: &str) -> Vec<Option<String>> {
        let calls = self.0.lock().unwrap();
        calls.iter().filter(|(name, _)| name == resolver).map(|(_, failure)| failure.clone()).collect()
    }
}
impl Instrumentation for Recording {
    fn around_resolver<'a>(&'a self, resolver: ResolverCall<'a>, call: Call<'a, EngineValue>) -> Call<'a, EngineValue> {
        async move {
            let result = call.await;
            let name = resolver.coordinate.map(|(type_name, field_name)| format!("{type_name}.{field_name}"));
            let name = name.unwrap_or_else(|| resolver.metadata.name.clone());
            self.0.lock().unwrap().push((name, result.as_ref().err().map(ToString::to_string)));
            result
        }
        .boxed()
    }
}
