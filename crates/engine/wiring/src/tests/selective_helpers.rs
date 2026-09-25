//! What the tests of selective resolvers share.
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use serde_json::{json, Value as JsonValue};
use vd_engine_api::engine_selection_set::EngineSelectionSet;
use vd_engine_api::engine_value::EngineValue;
use vd_engine_runtime::data_fetcher::DataFetchingEnvironment;
use vd_engine_runtime::instrumentation::{Instrumentation, NodeFetchingParameters, Observation, Observer};
use vd_shared_errors::throwable::Throwable;

use super::harness::*;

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

/// Something that was observed, and how it ended.
pub struct Observed<T> {
    pub subject: T,
    is_dispatched: AtomicBool,
    result: Mutex<Option<Result<(), String>>>,
}
impl<T> Observed<T> {
    /// The message of the failure, if any. It has to be dispatched and completed.
    pub fn failure(&self) -> Option<String> {
        assert!(self.is_dispatched.load(Ordering::SeqCst), "not dispatched");
        self.result.lock().unwrap().clone().expect("not completed").err()
    }
}
impl<T: Send + Sync, V> Observer<V> for Observed<T> {
    fn on_dispatched(&self) -> Outcome<()> {
        self.is_dispatched.store(true, Ordering::SeqCst);
        Ok(())
    }
    fn on_completed(&self, result: Result<&V, &Throwable>) -> Outcome<()> {
        let result = result.map(|_| ()).map_err(|failure| failure.to_string());
        assert!(self.result.lock().unwrap().replace(result).is_none(), "completed twice");
        Ok(())
    }
}

type Log<T> = Mutex<Vec<Arc<Observed<T>>>>;
/// Records the fetching of fields and nodes.
#[derive(Default)]
pub struct Recording {
    fields: Log<(String, EngineValue)>,
    nodes: Log<NodeFetchingParameters>,
}
fn record<T>(log: &Log<T>, subject: T) -> Arc<Observed<T>> {
    let observed = Arc::new(Observed { subject, is_dispatched: AtomicBool::new(false), result: Mutex::new(None) });
    log.lock().unwrap().push(observed.clone());
    observed
}
impl Recording {
    /// The fetches of a field, with the path and the source.
    pub fn fields(&self, path: &str) -> Vec<Arc<Observed<(String, EngineValue)>>> {
        self.fields.lock().unwrap().iter().filter(|field| field.subject.0 == path).cloned().collect()
    }
    pub fn nodes(&self, type_name: &str) -> Vec<Arc<Observed<NodeFetchingParameters>>> {
        let is_wanted = |node: &&Arc<Observed<NodeFetchingParameters>>| {
            node.subject.resolver_metadata.as_ref().is_some_and(|data| data.name == format!("Node:{type_name}"))
        };
        self.nodes.lock().unwrap().iter().filter(is_wanted).cloned().collect()
    }
}
impl Instrumentation for Recording {
    fn begin_field_fetching(&self, environment: &Arc<DataFetchingEnvironment>) -> Outcome<Observation<EngineValue>> {
        let parameters = &environment.parameters;
        let subject = (parameters.step_info.path.to_string(), parameters.source.clone());
        Ok(Some(record(&self.fields, subject)))
    }
    fn begin_node_fetching(&self, parameters: &NodeFetchingParameters) -> Outcome<Observation<()>> {
        let NodeFetchingParameters { required_by, resolver_metadata } = parameters;
        let subject =
            NodeFetchingParameters { required_by: required_by.clone(), resolver_metadata: resolver_metadata.clone() };
        Ok(Some(record(&self.nodes, subject)))
    }
}
