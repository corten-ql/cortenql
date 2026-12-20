// Ported from DeferExecutionTest.kt, ExecutionGroupsContract.kt and IncrementalExecutionContract.kt.
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use cortenql_errors::throwable::Throwable;
use futures_util::StreamExt;
use serde_json::{json, Value as JsonValue};
use tokio::sync::Semaphore;

use super::harness::*;
use crate::api::engine_object_data::EngineObjectData;
use crate::api::execution_result::{
    EngineExecutionResult, ExecutionResult, IncrementalEntry, IncrementalUpdate, PendingEntry, UpdateStream,
};
use crate::api::graphql_error::GraphQLError;
use crate::api::node_resolver_executor::NodeSelector;
use crate::api::resolver_error::PathSegment;
use crate::api::result_path::ResultPath;
use crate::api::ExecutionInput;
use crate::runtime::execution::parameters::ExecutionParameters;
use crate::runtime::instrumentation::{IncrementalObserver, Instrumentation};

const SDL: &str = "extend type Query { hero: Hero a: A g: G }
    type Hero { id: ID name: String nonNullName: String! friends: [Friend] nested: Nested other: Nested }
    type Friend { id: ID name: String nonNullName: String! }
    type Nested { deeper: Deeper name: String } type Deeper { foo: String bar: String baz: String bak: String }
    type A { b: B some: String } type B { c: C e: E } type C { d: String broken: String! } type E { f: String }
    type G { h: String }";

fn hero() -> JsonValue {
    let deeper = json!({ "foo": "foo", "bar": "bar", "baz": "baz", "bak": "bak" });
    let friend = |id: &str, name: &str| json!({ "id": id, "name": name, "nonNullName": null });
    json!({
        "id": "1", "name": "Luke", "nonNullName": null,
        "friends": [friend("2", "Han"), friend("3", "Leia"), friend("4", "C-3PO")],
        "nested": { "deeper": deeper, "name": null }, "other": { "deeper": deeper, "name": null },
    })
}
fn a() -> JsonValue {
    json!({ "b": { "c": { "d": "d", "broken": null }, "e": { "f": "f" } }, "some": "some" })
}
fn fixture() -> Module {
    module(SDL).object("Query.hero", hero()).object("Query.a", a()).object("Query.g", json!({ "h": "h" }))
}
/// Each field has its own resolver, and they end in an order that depends on the seed.
fn slow_fixture(seed: usize) -> Module {
    let mut module = module(SDL).object("Query.g", json!({ "h": "h" }));
    let (hero, a) = (hero(), a());
    let fields = [
        ("Query.hero", "Hero", &json!({})),
        ("Hero.id", "", &hero["id"]),
        ("Hero.name", "", &hero["name"]),
        ("Hero.nonNullName", "", &JsonValue::Null),
        ("Hero.friends", "Friend", &hero["friends"]),
        ("Hero.nested", "Nested", &json!({ "name": null })),
        ("Hero.other", "Nested", &json!({ "name": null })),
        ("Nested.deeper", "Deeper", &hero["nested"]["deeper"]),
        ("Deeper.bar", "", &json!("bar")),
        ("Query.a", "A", &json!({})),
        ("A.b", "B", &json!({})),
        ("A.some", "", &a["some"]),
        ("B.c", "C", &json!({})),
        ("B.e", "E", &a["b"]["e"]),
        ("C.d", "", &json!("d")),
        ("C.broken", "", &JsonValue::Null),
    ];
    for (index, (coordinate, type_name, value)) in fields.into_iter().enumerate() {
        let (type_name, value) = (type_name.to_owned(), value.clone());
        let turns = seed * (index + 3) % 7;
        let resolver = Resolver::new(move |call| {
            let (type_name, value) = (type_name.clone(), value.clone());
            async move {
                for _ in 0..turns {
                    tokio::task::yield_now().await;
                }
                Ok(match value {
                    JsonValue::Object(_) => call.new_object(&type_name, value),
                    JsonValue::Array(items) => {
                        items.into_iter().map(|item| call.new_object(&type_name, item)).collect::<Vec<_>>().into()
                    }
                    other => other.into(),
                })
            }
        });
        module = module.field(coordinate, resolver);
    }
    module
}

/// Puts the parts of a result together, as a client does, and checks that they fit.
struct Client {
    data: JsonValue,
    /// Groups that were announced and are not complete.
    open: HashMap<String, PendingEntry>,
    known: HashSet<String>,
    errors: usize,
    /// Like `/hero {"name":"Luke"}`, with the paths of errors after a `!`.
    patches: Vec<String>,
    /// Like `/hero label`.
    completed: Vec<String>,
    has_next: bool,
    updates: Option<UpdateStream>,
}
fn with_errors(text: String, errors: &[GraphQLError]) -> String {
    let paths = errors.iter().map(|error| error.path.as_ref().map(ToString::to_string).unwrap_or_default());
    std::iter::once(text).chain(paths).collect::<Vec<_>>().join(" ! ")
}
impl Client {
    async fn start(runner: &Runner, query: &str) -> Self {
        let result = runner.run_incrementally(query, json!({})).await;
        let initial = result.result().clone();
        let mut client = Self {
            data: data(&initial),
            open: HashMap::new(),
            known: HashSet::new(),
            errors: initial.errors.len(),
            patches: Vec::new(),
            completed: Vec::new(),
            has_next: false,
            updates: None,
        };
        if let EngineExecutionResult::Incremental(result) = result {
            assert!(result.has_next && !result.pending.is_empty());
            client.has_next = true;
            client.announce(&result.pending);
            client.updates = Some(result.into_updates());
        }
        client
    }
    fn announce(&mut self, pending: &[PendingEntry]) {
        for entry in pending {
            assert!(self.known.insert(entry.id.clone()), "announced twice: {entry:?}");
            self.open.insert(entry.id.clone(), entry.clone());
        }
    }
    /// Receives one payload. `false` if there is none.
    async fn next(&mut self) -> bool {
        let Some(updates) = &mut self.updates else { return false };
        let update = tokio::time::timeout(Duration::from_secs(10), updates.next()).await.expect("the updates hang");
        let Some(update) = update else {
            assert!(!self.has_next, "the last payload was missing");
            return false;
        };
        assert!(self.has_next, "a payload after the last one");
        let update = update.unwrap();
        self.has_next = update.has_next;
        self.announce(&update.pending);
        for IncrementalEntry::Object { id, data, errors, sub_path } in &update.incremental {
            let group = self.open[id].path.to_vec();
            let path: Vec<_> = group.into_iter().chain(sub_path.iter().flat_map(ResultPath::to_vec)).collect();
            let mut target = &mut self.data;
            for segment in &path {
                target = match segment {
                    PathSegment::Key(key) => &mut target[key.as_str()],
                    PathSegment::Index(index) => &mut target[*index],
                };
            }
            let target = target.as_object_mut().expect("the object was delivered before");
            for (key, value) in data {
                assert!(target.insert(key.clone(), value.clone()).is_none(), "{key} was delivered twice");
            }
            self.errors += errors.len();
            let path: ResultPath = path.into_iter().collect();
            self.patches.push(with_errors(format!("{path} {}", JsonValue::Object(data.clone())), errors));
        }
        for entry in &update.completed {
            let group = self.open.remove(&entry.id).expect("only what was announced is completed");
            self.errors += entry.errors.len();
            let label = group.label.map(|label| format!(" {label}")).unwrap_or_default();
            self.completed.push(with_errors(format!("{}{label}", group.path), &entry.errors));
        }
        assert!(self.has_next || self.open.is_empty(), "not completed: {:?}", self.open);
        true
    }
    async fn finish(&mut self) {
        while self.next().await {}
    }
    /// Their order depends on the resolvers, so it is not compared.
    #[track_caller]
    fn assert(&self, patches: &[&str], completed: &[&str]) {
        fn sorted<S: ToString>(items: &[S]) -> Vec<String> {
            let mut items: Vec<_> = items.iter().map(S::to_string).collect();
            items.sort();
            items
        }
        assert_eq!(sorted(patches), sorted(&self.patches));
        assert_eq!(sorted(completed), sorted(&self.completed));
    }
}

/// The first data and the parts after it.
async fn assert_parts(runner: &Runner, query: &str, initial: JsonValue, patches: &[&str], completed: &[&str]) {
    let mut client = Client::start(runner, query).await;
    assert_eq!(initial, client.data, "{query}");
    client.finish().await;
    client.assert(patches, completed);
    if client.errors == 0 {
        assert_eq!(data(&runner.run(query).await), client.data, "{query}");
    }
}

fn gate() -> Arc<Semaphore> {
    Arc::new(Semaphore::new(0))
}
async fn wait(gate: &Semaphore) {
    gate.acquire().await.unwrap().forget();
}
/// Has this value once the gate is open. Each call uses one permit.
fn behind(gate: &Arc<Semaphore>, value: impl Into<JsonValue>) -> Resolver {
    let (gate, value) = (gate.clone(), value.into());
    Resolver::new(move |_| {
        let (gate, value) = (gate.clone(), value.clone());
        async move {
            wait(&gate).await;
            Ok(value)
        }
    })
}

type Case = (&'static str, JsonValue, &'static [&'static str], &'static [&'static str]);

fn cases() -> Vec<Case> {
    let luke = json!({ "hero": { "name": "Luke" } });
    let names = json!({ "hero": { "friends": [{ "name": "Han" }, { "name": "Leia" }, { "name": "C-3PO" }] } });
    vec![
        (
            "{ hero { id ...F @defer } } fragment F on Hero { name }",
            json!({ "hero": { "id": "1" } }),
            &[r#"/hero {"name":"Luke"}"#],
            &["/hero"],
        ),
        ("{ hero { ...F @defer(if: false) } } fragment F on Hero { name }", luke.clone(), &[], &[]),
        (
            "query ($v: Boolean) { hero { id ... @defer(if: $v) { name } } }",
            json!({ "hero": { "id": "1" } }),
            &[r#"/hero {"name":"Luke"}"#],
            &["/hero"],
        ),
        ("{ ... @defer(label: \"q\") { hero { id } } }", json!({}), &[r#" {"hero":{"id":"1"}}"#], &[" q"]),
        (
            "{ hero { ... @defer(label: \"top\") { id ... @defer(label: \"nested\") { friends { name } } } } }",
            json!({ "hero": {} }),
            &[r#"/hero {"id":"1"}"#, r#"/hero {"friends":[{"name":"Han"},{"name":"Leia"},{"name":"C-3PO"}]}"#],
            &["/hero top", "/hero nested"],
        ),
        // What is also selected without `@defer` is not deferred.
        ("{ hero { ...F @defer ...F } } fragment F on Hero { name }", luke.clone(), &[], &[]),
        ("{ hero { ...F ...F @defer } } fragment F on Hero { name }", luke, &[], &[]),
        ("{ hero { ... @defer { name @skip(if: true) } } }", json!({ "hero": {} }), &[], &[]),
        // The outer one has nothing to deliver.
        (
            "{ hero { ... @defer(label: \"a\") { ... @defer(label: \"b\") { name } } } }",
            json!({ "hero": {} }),
            &[r#"/hero {"name":"Luke"}"#],
            &["/hero b"],
        ),
        (
            "{ hero { ... @defer(label: \"a\") { id } ... @defer(label: \"b\") { name } } }",
            json!({ "hero": {} }),
            &[r#"/hero {"id":"1"}"#, r#"/hero {"name":"Luke"}"#],
            &["/hero a", "/hero b"],
        ),
        // Both need the object.
        (
            "{ ... @defer(label: \"a\") { hero { id } } ... @defer(label: \"b\") { hero { name } } }",
            json!({}),
            &[r#" {"hero":{}}"#, r#"/hero {"id":"1"}"#, r#"/hero {"name":"Luke"}"#],
            &[" a", " b"],
        ),
        (
            "{ hero { ... @defer(label: \"a\") { id } } ... @defer(label: \"b\") { hero { name } } }",
            json!({ "hero": {} }),
            &[r#"/hero {"id":"1"}"#, r#"/hero {"name":"Luke"}"#],
            &["/hero a", " b"],
        ),
        (
            "{ ... @defer(label: \"a\") { hero { name ... @defer(label: \"b\") { id } } } }",
            json!({}),
            &[r#" {"hero":{"name":"Luke"}}"#, r#"/hero {"id":"1"}"#],
            &[" a", "/hero b"],
        ),
        (
            "{ hero { friends { ... @defer { ...F ... @defer { ...F ... @defer { ...F } } } } } }
                fragment F on Friend { id name }",
            json!({ "hero": { "friends": [{}, {}, {}] } }),
            &[
                r#"/hero/friends[0] {"id":"2","name":"Han"}"#,
                r#"/hero/friends[1] {"id":"3","name":"Leia"}"#,
                r#"/hero/friends[2] {"id":"4","name":"C-3PO"}"#,
            ],
            &["/hero/friends[0]", "/hero/friends[1]", "/hero/friends[2]"],
        ),
        (
            "{ hero { nested { deeper { foo } } other { deeper { foo } }
                ... @defer { nested { deeper { bar } } other { deeper { foo } } } } }",
            json!({ "hero": { "nested": { "deeper": { "foo": "foo" } }, "other": { "deeper": { "foo": "foo" } } } }),
            &[r#"/hero/nested/deeper {"bar":"bar"}"#],
            &["/hero"],
        ),
        (
            "{ hero { ... @defer { nested { deeper { foo ... @defer { foo bar } } } } } }",
            json!({ "hero": {} }),
            &[r#"/hero {"nested":{"deeper":{"foo":"foo"}}}"#, r#"/hero/nested/deeper {"bar":"bar"}"#],
            &["/hero", "/hero/nested/deeper"],
        ),
        (
            "{ hero { nested { deeper { foo } } ... @defer { nested { deeper { foo bar }
                ... @defer { deeper { foo bar baz ... @defer { foo bar baz bak } } } } } } }",
            json!({ "hero": { "nested": { "deeper": { "foo": "foo" } } } }),
            &[
                r#"/hero/nested/deeper {"bar":"bar"}"#,
                r#"/hero/nested/deeper {"baz":"baz"}"#,
                r#"/hero/nested/deeper {"bak":"bak"}"#,
            ],
            &["/hero", "/hero/nested", "/hero/nested/deeper"],
        ),
        (
            "{ hero { nested { deeper { ... @defer(label: \"a\") { foo } } }
                ... @defer { nested { deeper { ... @defer(label: \"b\") { foo bar } } } } } }",
            json!({ "hero": { "nested": { "deeper": {} } } }),
            &[r#"/hero/nested/deeper {"foo":"foo"}"#, r#"/hero/nested/deeper {"bar":"bar"}"#],
            &["/hero/nested/deeper a", "/hero/nested/deeper b"],
        ),
        (
            "{ a { b { c { d } ... @defer { e { f } } } } ... @defer { a { b { e { f } } } g { h } } }",
            json!({ "a": { "b": { "c": { "d": "d" } } } }),
            &[r#"/a/b {"e":{"f":"f"}}"#, r#" {"g":{"h":"h"}}"#],
            &["/a/b", ""],
        ),
        (
            "{ ... @defer(label: \"a\") { hero { id } }
                ... @defer(label: \"b\") { hero { name both: name ... @defer { both: name } } } }",
            json!({}),
            &[r#" {"hero":{}}"#, r#"/hero {"id":"1"}"#, r#"/hero {"name":"Luke","both":"Luke"}"#],
            &[" a", " b"],
        ),
        // Failures end only the groups that need the value.
        (
            "{ ... @defer { a { some b { c { broken } } } } a { ... @defer { b { c { d } } } } }",
            json!({ "a": {} }),
            &[r#"/a {"b":{"c":{}}}"#, r#"/a/b/c {"d":"d"}"#],
            &[" ! /a/b/c/broken", "/a"],
        ),
        (
            "{ ... @defer { a { b { c { d } } } } a { ... @defer { some b { c { broken } } } } }",
            json!({ "a": {} }),
            &[r#"/a {"b":{"c":{}}}"#, r#"/a/b/c {"d":"d"}"#],
            &["", "/a ! /a/b/c/broken"],
        ),
        (
            "{ ... @defer(label: \"a\") { a { b { c { one: broken } } } }
                ... @defer(label: \"b\") { a { b { c { two: broken } } } } }",
            json!({}),
            &[],
            &[" a ! /a/b/c/one", " b ! /a/b/c/two"],
        ),
        ("{ hero { nonNullName } ... @defer { hero { name } } }", json!({ "hero": null }), &[], &[]),
        ("{ ... @defer { hero { nonNullName name } } }", json!({}), &[r#" {"hero":null} ! /hero/nonNullName"#], &[""]),
        ("{ hero { friends { name } ... @defer { friends { name } } } }", names.clone(), &[], &[]),
        (
            "{ hero { friends { name } ... @defer { friends { id } } } }",
            names,
            &[r#"/hero/friends[0] {"id":"2"}"#, r#"/hero/friends[1] {"id":"3"}"#, r#"/hero/friends[2] {"id":"4"}"#],
            &["/hero"],
        ),
        (
            "{ hero { nested { name } ... @defer { nested { name } } } }",
            json!({ "hero": { "nested": { "name": null } } }),
            &[],
            &[],
        ),
        (
            "{ hero { id ... @defer { nonNullName } } }",
            json!({ "hero": { "id": "1" } }),
            &[],
            &["/hero ! /hero/nonNullName"],
        ),
        ("{ hero { nonNullName ... @defer { id } } }", json!({ "hero": null }), &[], &[]),
        (
            "{ hero { id ... @defer { name friends { ... @defer { name } } } } }",
            json!({ "hero": { "id": "1" } }),
            &[
                r#"/hero {"name":"Luke","friends":[{},{},{}]}"#,
                r#"/hero/friends[0] {"name":"Han"}"#,
                r#"/hero/friends[1] {"name":"Leia"}"#,
                r#"/hero/friends[2] {"name":"C-3PO"}"#,
            ],
            &["/hero", "/hero/friends[0]", "/hero/friends[1]", "/hero/friends[2]"],
        ),
        (
            "{ hero { friends { nonNullName ... @defer { name } } } }",
            json!({ "hero": { "friends": [null, null, null] } }),
            &[],
            &[],
        ),
    ]
}

#[tokio::test]
async fn parts_of_results() {
    for module in std::iter::once(fixture()).chain((1..7).map(slow_fixture)) {
        let runner = module.engine();
        for (query, initial, patches, completed) in cases() {
            assert_parts(&runner, query, initial, patches, completed).await;
        }
    }
}

#[tokio::test]
async fn payloads() {
    let module = module("extend type Query { x: Int y: Int }").value("Query.x", json!(1));
    let runner = module.value("Query.y", json!(2)).engine();
    let result = runner.run_incrementally("{ x ... @defer(label: \"l\") { y } }", json!({})).await;
    let pending = json!([{ "id": "0", "path": [], "label": "l" }]);
    let initial = json!({ "data": { "x": 1 }, "pending": pending, "hasNext": true });
    assert_eq!(initial, JsonValue::Object(result.to_specification()));
    let EngineExecutionResult::Incremental(result) = result else { panic!("expected parts") };
    let updates: Vec<_> = result.into_updates().collect().await;
    let updates: Vec<_> = updates.into_iter().map(|update| update.unwrap().to_specification()).collect();
    let incremental = json!([{ "id": "0", "data": { "y": 2 } }]);
    let expected = json!([{ "hasNext": false, "incremental": incremental, "completed": [{ "id": "0" }] }]);
    assert_eq!(expected, json!(updates));
}

#[tokio::test]
async fn parts_do_not_wait_for_later_ones() {
    let name = gate();
    let runner = fixture().field("Hero.name", behind(&name, "Luke")).engine();
    let mut client = Client::start(&runner, "{ hero { id ... @defer { name } } }").await;
    assert_eq!(json!({ "hero": { "id": "1" } }), client.data);
    name.add_permits(1);
    client.finish().await;
    client.assert(&[r#"/hero {"name":"Luke"}"#], &["/hero"]);

    // One `b` is inside a part that is done, the other inside one that is not.
    let some = gate();
    let runner = fixture().field("A.some", behind(&some, "some")).engine();
    let query = "{ ... @defer(label: \"one\") { a { ... @defer(label: \"in one\") { b { c { d } } } } }
        ... @defer(label: \"two\") { a { some ... @defer(label: \"in two\") { b { e { f } } } } } }";
    let mut client = Client::start(&runner, query).await;
    while client.completed.len() < 2 {
        assert!(client.next().await);
    }
    let before = [r#" {"a":{}}"#, r#"/a {"b":{}}"#, r#"/a/b {"c":{"d":"d"}}"#];
    client.assert(&before, &[" one", "/a in one"]);
    some.add_permits(1);
    client.finish().await;
    let after = [r#"/a {"some":"some"}"#, r#"/a/b {"e":{"f":"f"}}"#];
    client.assert(&[&before[..], &after].concat(), &[" one", "/a in one", " two", "/a in two"]);
}

/// A shared field is delivered with the other group if one fails.
#[tokio::test]
async fn fields_shared_with_a_group_that_fails() {
    for fails_first in [false, true] {
        let (id, error) = (gate(), gate());
        let module = fixture().field("Hero.id", behind(&id, "1"));
        let runner = module.field("Hero.nonNullName", behind(&error, JsonValue::Null)).engine();
        let query = "{ hero { ... @defer(label: \"a\") { id nonNullName } ... @defer(label: \"b\") { id } } }";
        let mut client = Client::start(&runner, query).await;
        let (first, second) = if fails_first { (error, id) } else { (id, error) };
        first.add_permits(1);
        assert!(client.next().await);
        assert_eq!(1, client.completed.len());
        second.add_permits(1);
        client.finish().await;
        client.assert(&[r#"/hero {"id":"1"}"#], &["/hero a ! /hero/nonNullName", "/hero b"]);
    }
}

#[tokio::test]
async fn shared_fields_are_resolved_once() {
    let calls = Arc::new(AtomicUsize::new(0));
    let counter = calls.clone();
    let count = Resolver::new(move |call| {
        counter.fetch_add(1, Ordering::Relaxed);
        async move { Ok(call.new_object("C", json!({ "d": "d" }))) }
    });
    let runner = fixture().field("B.c", count).engine();
    let query = "{ ... @defer { a { ... @defer { b { c { d } } } } }
        ... @defer { a { ... @defer { b { c { d } e { f } } } } } }";
    Client::start(&runner, query).await.finish().await;
    assert_eq!(1, calls.load(Ordering::Relaxed));
}

/// The next mutation starts without waiting for what was deferred in the one before.
#[tokio::test]
async fn mutations() {
    for (is_namespaced, is_list) in [(false, false), (true, false), (false, true), (true, true)] {
        let payload = if is_list { "[Payload]" } else { "Payload" };
        let (type_name, start) = match is_namespaced {
            true => ("Actions", "extend type Mutation { actions: Actions } type Actions @namespaceType"),
            false => ("Mutation", "extend type Mutation"),
        };
        let sdl = format!("{start} {{ first: {payload} second: {payload} }} type Payload {{ id: ID slow: Int }}");
        let slow = gate();
        let started = Arc::<Mutex<Vec<&str>>>::default();
        let mut module = module(&sdl);
        for name in ["first", "second"] {
            let started = started.clone();
            let resolver = Resolver::new(move |call| {
                started.lock().unwrap().push(name);
                let payload = || call.new_object("Payload", json!({ "id": name }));
                let value = if is_list { vec![payload(), payload()].into() } else { payload() };
                async move { Ok(value) }
            });
            module = module.field(&format!("{type_name}.{name}"), resolver);
        }
        let runner = module.field("Payload.slow", behind(&slow, 42)).engine();

        let selections = "first { id ... @defer { slow } } second { id }";
        let query = match is_namespaced {
            true => format!("mutation {{ actions {{ {selections} }} }}"),
            false => format!("mutation {{ {selections} }}"),
        };
        let mut client = Client::start(&runner, &query).await;
        let payload = |id: &str| if is_list { json!([{ "id": id }, { "id": id }]) } else { json!({ "id": id }) };
        let expected = json!({ "first": payload("first"), "second": payload("second") });
        assert_eq!(if is_namespaced { json!({ "actions": expected }) } else { expected }, client.data);
        assert_eq!(["first", "second"], started.lock().unwrap()[..]);
        slow.add_permits(2);
        client.finish().await;
        assert_eq!((if is_list { 2 } else { 1 }, 0), (client.patches.len(), client.errors));
    }
}

#[tokio::test]
async fn failures_of_resolvers() {
    let sdl = "extend type Query { a: Int b: Int obj: Obj } type Obj { good: Int broken: Int! }";
    let failing = || Resolver::new(|_| async { Err::<JsonValue, _>(failure("failed")) });
    let engine = |b| {
        let module = module(sdl).value("Query.a", json!(1)).object("Query.obj", json!({ "good": 2 }));
        module.field("Query.b", b).field("Obj.broken", failing()).engine()
    };
    // A panic is like any other failure.
    let panics = Resolver::new(|call| async move {
        assert!(call.args.len() == 1, "oops");
        Ok(json!(1))
    });
    for b in [failing(), panics] {
        let runner = engine(b);
        let broken = [r#" {"broken":null} ! /broken"#];
        assert_parts(&runner, "{ a ... @defer { broken: b } }", json!({ "a": 1 }), &broken, &[""]).await;
        let initial = json!({ "a": 1, "obj": { "good": 2 } });
        let query = "{ a obj { good ... @defer { broken } } }";
        assert_parts(&runner, query, initial, &[], &["/obj ! /obj/broken"]).await;
    }
}

#[tokio::test]
async fn access_checks() {
    for is_denied in [false, true] {
        let check = gate();
        let waiting = check.clone();
        let checker = Checker::new_async(move |_, _| {
            let check = waiting.clone();
            async move {
                wait(&check).await;
                if is_denied {
                    return Err(failure("denied"));
                }
                Ok(())
            }
        });
        let runner = fixture().checker("Hero.name", checker).engine();
        let mut client = Client::start(&runner, "{ hero { id ... @defer { name } } }").await;
        assert_eq!(json!({ "hero": { "id": "1" } }), client.data);
        check.add_permits(1);
        client.finish().await;
        let patch = if is_denied { r#"/hero {"name":null} ! /hero/name"# } else { r#"/hero {"name":"Luke"}"# };
        client.assert(&[patch], &["/hero"]);
    }

    // Nothing is announced below an object that is denied.
    let runner = fixture().type_checker("Nested", Checker::denying("denied")).engine();
    let query = "{ hero { id ... @defer { nested { name ... @defer { deeper { foo } } } } } }";
    let patches = [r#"/hero {"nested":null} ! /hero/nested"#];
    assert_parts(&runner, query, json!({ "hero": { "id": "1" } }), &patches, &["/hero"]).await;
}

#[tokio::test]
async fn required_selections() {
    let slow = gate();
    let engine = || {
        let doubled = Resolver::new(|call| async move { Ok(json!(call.object.int("y")? * 2)) });
        let module = module("extend type Query { obj: Obj } type Obj { x: Int y(n: Int): Int z: Int }");
        let module = module.object("Query.obj", json!({ "x": 3 })).field("Obj.y", behind(&slow, 5));
        module.field("Obj.z", doubled.object(required("Obj", "y(n: 1)"))).engine()
    };
    // The resolver of a later part needs a field, which is not delivered.
    let mut client = Client::start(&engine(), "{ obj { x ... @defer { z } } }").await;
    assert_eq!(json!({ "obj": { "x": 3 } }), client.data);
    slow.add_permits(1);
    client.finish().await;
    client.assert(&[r#"/obj {"z":10}"#], &["/obj"]);

    // The first part needs a field that the client wants later. It is only resolved once.
    slow.add_permits(1);
    let mut client = Client::start(&engine(), "{ obj { z ... @defer { y(n: 1) } } }").await;
    assert_eq!(json!({ "obj": { "z": 10 } }), client.data);
    client.finish().await;
    client.assert(&[r#"/obj {"y":5}"#], &["/obj"]);
}

#[tokio::test]
async fn selective_resolvers() {
    let foo = Resolver::new(|call| async move {
        let mut fields = json!({});
        for (index, name) in ["x", "y"].into_iter().enumerate() {
            if call.selections.as_ref().unwrap().contains_field("Foo", name)? {
                fields[name] = json!(index + 1);
            }
        }
        Ok(call.new_object("Foo", fields))
    });
    let module = module("extend type Query { foo: Foo } type Foo { x: Int y: Int }");
    let runner = module.field("Query.foo", foo.selective());
    let query = "{ foo { ... @defer(label: \"x\") { x ... @defer(label: \"y\") { y } } } }";
    let patches = [r#"/foo {"x":1}"#, r#"/foo {"y":2}"#];
    assert_parts(&runner.engine(), query, json!({ "foo": {} }), &patches, &["/foo x", "/foo y"]).await;
}

#[tokio::test]
async fn nodes_in_several_places() {
    let sdl = "extend type Query { items(n: Int): [Item] } type Item implements Node { id: ID! x: Int y: Int }";
    let items = Resolver::new(|call| async move { Ok(vec![call.node("Item", "1"), call.node("Item", "1")]) });
    let item =
        NodeResolver::new(
            |_, context| async move { Ok(object(context.full_schema(), "Item", json!({ "x": 1, "y": 2 }))) },
        );
    let runner = module(sdl).field("Query.items", items).node("Item", item).engine();
    let query = "{ one: items(n: 1) { x ... @defer { y } } two: items(n: 2) { id ... @defer { x } } }";
    let initial = json!({ "one": [{ "x": 1 }, { "x": 1 }], "two": [{ "id": "1" }, { "id": "1" }] });
    let patches = [r#"/one[0] {"y":2}"#, r#"/one[1] {"y":2}"#, r#"/two[0] {"x":1}"#, r#"/two[1] {"x":1}"#];
    assert_parts(&runner, query, initial, &patches, &["/one[0]", "/one[1]", "/two[0]", "/two[1]"]).await;
}

struct OpenOnDrop(Arc<Semaphore>);
impl Drop for OpenOnDrop {
    fn drop(&mut self) {
        self.0.add_permits(1);
    }
}

/// A resolver can use the engine after the first part was delivered, until the client is gone.
#[tokio::test]
async fn subqueries() {
    let (slow, started, dropped) = (gate(), gate(), gate());
    let deferred = {
        let (started, dropped) = (started.clone(), dropped.clone());
        Resolver::new(move |call| {
            let (started, dropped) = (started.clone(), OpenOnDrop(dropped.clone()));
            async move {
                let _dropped = dropped;
                started.add_permits(1);
                call.run_query("x(n: $n) slow", json!({ "n": 4 })).await?.json("x")
            }
        })
    };
    let x = Resolver::new(|call| async move { Ok(json!(call.args["n"].as_i64().unwrap() + 1)) });
    let module = module("extend type Query { x(n: Int): Int slow: Int deferred: Int }").field("Query.x", x);
    let runner = module.field("Query.slow", behind(&slow, 0)).field("Query.deferred", deferred).engine();
    let query = "{ x(n: 0) ... @defer { deferred } }";

    let mut client = Client::start(&runner, query).await;
    assert_eq!(json!({ "x": 1 }), client.data);
    slow.add_permits(1);
    client.finish().await;
    client.assert(&[r#" {"deferred":5}"#], &[""]);

    wait(&started).await;
    wait(&dropped).await;
    let client = Client::start(&runner, query).await;
    wait(&started).await;
    assert_eq!(0, dropped.available_permits());
    drop(client);
    tokio::time::timeout(Duration::from_secs(10), wait(&dropped)).await.expect("the resolver was not cancelled");
}

/// Reading slowly, or not at all, does not hold up the execution.
#[tokio::test]
async fn updates_are_kept_for_the_client() {
    let done = gate();
    let opened = done.clone();
    let last = Resolver::new(move |_| {
        opened.add_permits(1);
        async { Ok(json!(1)) }
    });
    let nested = Resolver::new(|call| async move { Ok(call.new_object("Obj", json!({ "a": 1 }))) });
    let sdl = "extend type Query { obj: Obj } type Obj { a: Int b: Int }";
    let runner = module(sdl).field("Query.obj", nested).field("Obj.b", last).engine();
    let query = "{ ... @defer { obj { a ... @defer { b } } } }";
    let result = runner.run_incrementally(query, json!({})).await;
    tokio::time::timeout(Duration::from_secs(10), wait(&done)).await.expect("the rest was not executed");
    let EngineExecutionResult::Incremental(result) = result else { panic!("expected parts") };
    let updates: Vec<_> = result.into_updates().collect().await;
    assert!(!updates.is_empty() && updates.iter().all(Result::is_ok));
}

/// What was not fetched at first is fetched for the part that needs it.
#[tokio::test]
async fn selective_resolvers_and_required_selections() {
    for fails in [false, true] {
        let hidden = gate();
        let waiting = hidden.clone();
        let foo = Resolver::new(move |call| {
            let hidden = waiting.clone();
            async move {
                let mut fields = json!({ "id": "foo" });
                if call.selections.as_ref().unwrap().contains_field("Foo", "hidden")? {
                    wait(&hidden).await;
                    if fails {
                        return Err(failure("no"));
                    }
                    fields["hidden"] = json!(21);
                }
                Ok(call.new_object("Foo", fields))
            }
        });
        let derived = Resolver::new(|call| async move { Ok(json!(call.object.int("hidden")? * 2)) });
        let checker = Checker::new(|_, data| match data["key"].int("hidden")? {
            21 => Err(failure("denied")),
            _ => Ok(()),
        });
        let sdl = "extend type Query { foo: Foo } type Foo { id: ID hidden: Int derived: Int checked: Int }";
        let runner = module(sdl)
            .field("Query.foo", foo.selective())
            .field("Foo.derived", derived.object(required("Foo", "hidden")))
            .field("Foo.checked", Resolver::value(json!(1)))
            .checker("Foo.checked", checker.requiring("key", required("Foo", "hidden")))
            .engine();
        let derived = if fails { r#"/foo {"derived":null} ! /foo/derived"# } else { r#"/foo {"derived":42}"# };
        let cases = [("derived", derived), ("checked", r#"/foo {"checked":null} ! /foo/checked"#)];
        for (field, patch) in cases {
            let mut client = Client::start(&runner, &format!("{{ foo {{ id ... @defer {{ {field} }} }} }}")).await;
            assert_eq!(json!({ "foo": { "id": "foo" } }), client.data);
            hidden.add_permits(1);
            client.finish().await;
            client.assert(&[patch], &["/foo"]);
        }
    }
}

#[tokio::test]
async fn selective_nodes_with_different_arguments() {
    for failing in [None, Some(2)] {
        let item = NodeResolver::batch(move |selectors, context| async move {
            let resolve = |selector: &NodeSelector| {
                let mut fields = json!({});
                let hidden = selector.selections.selections().into_iter().find(|field| field.field_name == "hidden");
                if let Some(hidden) = hidden {
                    let arguments = selector.selections.arguments_of_selection("Item", &hidden.selection_name)?;
                    let a = arguments.unwrap()["a"].as_i64();
                    if a == failing {
                        return Err(failure("no"));
                    }
                    fields["hidden"] = json!(a.unwrap() * 10);
                }
                Ok(object(context.full_schema(), "Item", fields) as Arc<dyn EngineObjectData>)
            };
            each(selectors, resolve)
        });
        let derived = Resolver::new(|call| async move { call.object.json("hidden") });
        let sdl = "extend type Query { item: Item items: [Item] }
            type Item implements Node { id: ID! hidden(a: Int!): Int derived(a: Int!): Int }";
        let runner = module(sdl)
            .field("Query.item", Resolver::new(|call| async move { Ok(call.node("Item", "same")) }))
            .field("Query.items", Resolver::new(|call| async move { Ok(vec![call.node("Item", "same"); 2]) }))
            .field("Item.derived", derived.object(required("Item", "hidden(a: $a)").argument("a", "a")))
            .node("Item", item.selective())
            .engine();
        let query = "{ first: item { id ... @defer { derived(a: 1) } }
            second: item { id ... @defer { derived(a: 2) } } }";
        let initial = json!({ "first": { "id": "same" }, "second": { "id": "same" } });
        let second = match failing {
            Some(_) => r#"/second {"derived":null} ! /second/derived"#,
            None => r#"/second {"derived":20}"#,
        };
        let patches = [r#"/first {"derived":10}"#, second];
        assert_parts(&runner, query, initial, &patches, &["/first", "/second"]).await;

        let patches = [r#"/items[0] {"derived":10}"#, r#"/items[1] {"derived":10}"#];
        let initial = json!({ "items": [{ "id": "same" }, { "id": "same" }] });
        let query = "{ items { id ... @defer { derived(a: 1) } } }";
        assert_parts(&runner, query, initial, &patches, &["/items[0]", "/items[1]"]).await;
    }
}

#[tokio::test]
async fn denied_items_have_no_parts() {
    let item = |id: &str| json!({ "id": id, "secret": 42 });
    let checker = Checker::new(|_, data| match data["key"].json("id")? == json!("denied") {
        true => Err(failure("denied")),
        false => Ok(()),
    });
    let items = Resolver::new(move |call| async move {
        Ok(vec![call.new_object("Item", item("denied")), call.new_object("Item", item("allowed"))])
    });
    let module = module("extend type Query { items: [Item] } type Item { id: ID secret: Int }");
    let checker = checker.requiring("key", required("Item", "id"));
    let runner = module.field("Query.items", items).type_checker("Item", checker).engine();
    let initial = json!({ "items": [null, { "id": "allowed" }] });
    let patches = [r#"/items[1] {"secret":42}"#];
    assert_parts(&runner, "{ items { id ... @defer { secret } } }", initial, &patches, &["/items[1]"]).await;
}

#[tokio::test]
async fn parents_of_deferred_objects() {
    for fails in [false, true] {
        let name = Resolver::new(move |call| async move {
            if fails {
                return Err(failure("no"));
            }
            call.object.json("name")
        });
        let ancestor = Resolver::new(|call| async move { child(&call.object, "parent")?.json("checked") });
        let sdl = "extend type Query { companies: [Company] } type Company { name: String checked: String user: User }
            type User { id: ID parent: Company @parent ancestor: String }";
        let companies = json!([{ "name": "first" }, { "name": "second" }]);
        let runner = module(sdl)
            .field(
                "Query.companies",
                Resolver::new(move |call| {
                    let items = companies.as_array().unwrap().iter().cloned();
                    let items: Vec<_> = items.map(|item| call.new_object("Company", item)).collect();
                    async { Ok(items) }
                }),
            )
            .field("Company.checked", name.object(required("Company", "name")))
            .object("Company.user", json!({ "id": "user" }))
            .field("User.ancestor", ancestor.object(required("User", "parent { checked }")))
            .engine();
        let user = json!({ "user": { "id": "user" } });
        let query = "{ companies { user { id ... @defer { alias: ancestor } } } }";
        let patches = match fails {
            true => [0, 1].map(|index| {
                let path = format!("/companies[{index}]/user");
                format!("{path} {{\"alias\":null}} ! {path}/alias")
            }),
            false => [(0, "first"), (1, "second")]
                .map(|(index, name)| format!("/companies[{index}]/user {{\"alias\":\"{name}\"}}")),
        };
        let completed = ["/companies[0]/user", "/companies[1]/user"];
        let patches = [&*patches[0], &*patches[1]];
        assert_parts(&runner, query, json!({ "companies": [user, user] }), &patches, &completed).await;
    }
}

#[tokio::test]
async fn fields_missing_in_the_output_of_resolvers() {
    let sdl = "extend type Query { foo: Foo } type Foo { id: ID nullable: Int required: Int! }";
    let runner = module(sdl).object("Query.foo", json!({ "id": "foo" })).engine();
    let initial = json!({ "foo": { "id": "foo" } });
    let patches = [r#"/foo {"nullable":null} ! /foo/nullable"#];
    assert_parts(&runner, "{ foo { id ... @defer { nullable } } }", initial.clone(), &patches, &["/foo"]).await;
    let completed = ["/foo ! /foo/required"];
    assert_parts(&runner, "{ foo { id ... @defer { required } } }", initial, &[], &completed).await;
}

/// `@defer` has no effect if the request does not allow it, also if the operation is cached.
#[tokio::test]
async fn requests_without_parts() {
    let runner = fixture().engine();
    let query = "{ __typename ... @defer { hero { id friends { id ... @defer { name } } } } }";
    let friends = json!([{ "id": "2", "name": "Han" }, { "id": "3", "name": "Leia" }, { "id": "4", "name": "C-3PO" }]);
    let complete = json!({ "__typename": "Query", "hero": { "id": "1", "friends": friends } });
    for _ in 0..2 {
        runner.assert_data(query, complete.clone()).await;
        let mut client = Client::start(&runner, query).await;
        assert_eq!(json!({ "__typename": "Query" }), client.data);
        client.finish().await;
        assert_eq!(complete, client.data);
    }
    let result = runner.run("{ __typename hero { ... @defer { nonNullName } } }").await;
    assert_eq!(json!({ "__typename": "Query", "hero": null }), data(&result));
    assert_eq!(["/hero/nonNullName"], error_paths(&result)[..]);

    let result = runner.run_incrementally("{ hero { unknown } ... @defer { a { some } } }", json!({})).await;
    let EngineExecutionResult::Complete(result) = result else { panic!("expected errors") };
    assert_eq!((None, 1), (result.data, result.errors.len()));
}

/// Writes down what a client gets, and can change it.
#[derive(Default, Clone)]
struct Recording {
    log: Arc<Mutex<Vec<String>>>,
    cannot_observe: bool,
    change: Option<fn(&mut ExecutionResult, &ResultPath) -> Outcome<()>>,
}
impl Instrumentation for Recording {
    fn begin_incremental_execution(&self, _: &ExecutionParameters) -> Outcome<Option<Arc<dyn IncrementalObserver>>> {
        self.log.lock().unwrap().push("begin".into());
        if self.cannot_observe {
            return Err(failure("no"));
        }
        Ok(Some(Arc::new(self.clone())))
    }
    fn instrument_execution_group_result(
        &self,
        mut result: ExecutionResult,
        parameters: &ExecutionParameters,
    ) -> Outcome<ExecutionResult> {
        if let Some(change) = self.change {
            change(&mut result, parameters.path())?;
        }
        Ok(result)
    }
}
impl IncrementalObserver for Recording {
    fn on_initial_result(&self, result: &ExecutionResult, pending: &[PendingEntry]) {
        self.log.lock().unwrap().push(format!("initial {} {}", data(result), pending.len()));
    }
    fn on_update(&self, update: &IncrementalUpdate) {
        self.log.lock().unwrap().push(format!("update {}", update.has_next));
    }
    fn on_completed(&self, failure: Option<&Throwable>) {
        let end = failure.map_or("success", |failure| if failure.is_cancellation() { "cancelled" } else { "failure" });
        self.log.lock().unwrap().push(format!("completed {end}"));
    }
}
impl Recording {
    fn engine(&self, module: Module) -> Runner {
        let recording = Arc::new(self.clone());
        module.config(|config| config.instrumentation = recording).engine()
    }
    fn take(&self) -> Vec<String> {
        std::mem::take(&mut *self.log.lock().unwrap())
    }
}

#[tokio::test]
async fn observers() {
    let recording = Recording::default();
    let name = gate();
    let runner = recording.engine(fixture().field("Hero.name", behind(&name, "Luke")));
    let query = "{ hero { id ... @defer { name } } }";
    let mut client = Client::start(&runner, query).await;
    let initial = r#"initial {"hero":{"id":"1"}} 1"#;
    assert_eq!(["begin", initial], recording.take()[..]);
    name.add_permits(1);
    client.finish().await;
    assert_eq!(["update false", "completed success"], recording.take()[..]);

    // The client goes away.
    drop(Client::start(&runner, query).await);
    let is_done = async {
        while recording.log.lock().unwrap().len() < 3 {
            tokio::task::yield_now().await;
        }
    };
    tokio::time::timeout(Duration::from_secs(10), is_done).await.expect("the request goes on");
    assert_eq!(["begin", initial, "completed cancelled"], recording.take()[..]);

    // Nothing is deferred.
    Client::start(&runner, "{ hero { id } }").await;
    assert_eq!(["begin", r#"initial {"hero":{"id":"1"}} 0"#, "completed success"], recording.take()[..]);
    runner.run("{ hero { id ... @defer { friends { id } } } }").await;
    assert!(recording.take().is_empty());

    // Results are delivered even if they cannot be observed.
    let recording = Recording { cannot_observe: true, ..Default::default() };
    let runner = recording.engine(fixture());
    assert_parts(&runner, query, json!({ "hero": { "id": "1" } }), &[r#"/hero {"name":"Luke"}"#], &["/hero"]).await;
    assert_eq!(["begin"], recording.take()[..]);
}

#[tokio::test]
async fn instrumented_parts() {
    let engine = |change| Recording { change: Some(change), ..Default::default() }.engine(fixture());
    let query = "{ hero { id
        ... @defer(label: \"a\") { name nested { name ... @defer(label: \"b\") { deeper { foo } } } }
        ... @defer(label: \"c\") { friends { id } } } }";
    let initial = json!({ "hero": { "id": "1" } });
    let friends = r#"/hero {"friends":[{"id":"2"},{"id":"3"},{"id":"4"}]}"#;

    // Nothing is delivered below what was removed.
    let runner = engine(|result, path| {
        if let (false, Some(data)) = (path.is_root(), &mut result.data) {
            if data.contains_key("nested") {
                data.insert("nested".into(), JsonValue::Null);
                data.insert("more".into(), json!(1));
            }
        }
        Ok(())
    });
    let patches = [r#"/hero {"name":"Luke","nested":null,"more":1}"#, friends];
    let mut client = Client::start(&runner, query).await;
    assert_eq!(initial, client.data);
    client.finish().await;
    client.assert(&patches, &["/hero a", "/hero c"]);

    // A failure is about one group.
    let runner = engine(|result, _| match &result.data {
        Some(data) if data.contains_key("nested") => Err(failure("no")),
        _ => Ok(()),
    });
    assert_parts(&runner, query, initial, &[friends], &["/hero a ! /hero", "/hero c"]).await;
}

/// Instrumentation also sees the first part, if others follow.
#[tokio::test]
async fn instrumented_first_parts() {
    let engine = |change| Recording { change: Some(change), ..Default::default() }.engine(fixture());
    let query = "{ a { some } hero { id ... @defer { name } } }";
    // Nothing is left to deliver later.
    let runner = engine(|result, _| {
        result.data.as_mut().unwrap().shift_remove("hero");
        Ok(())
    });
    let result = runner.run_incrementally(query, json!({})).await;
    let EngineExecutionResult::Complete(result) = result else { panic!("expected a complete result") };
    assert_eq!(json!({ "a": { "some": "some" } }), data(&result));

    let input = || ExecutionInput::builder().operation_text(query).build().unwrap();
    let cases: [(fn(&mut ExecutionResult, &ResultPath) -> Outcome<()>, &str); 2] = [
        (
            |result, _| {
                let _: () = result.data = None;
                Ok(())
            },
            "must contain errors",
        ),
        (|_, _| Err(failure("broken hook")), "broken hook"),
    ];
    for (change, message) in cases {
        let failure = engine(change).engine.execute(input(), true).await.expect_err("the request fails");
        assert!(format!("{failure:?}").contains(message), "{failure:?}");
    }
}
