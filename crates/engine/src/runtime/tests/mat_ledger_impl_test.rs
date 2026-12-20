// Ported from MatLedgerImplTest.kt. A task cannot be cancelled between the end of a materialization
// and its recording, so there is no test for that.
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use cortenql_errors::throwable::IllegalStateException;
use futures_util::future::{ready, BoxFuture, FutureExt};
use serde_json::{json, Value as JsonValue};
use tokio::sync::Notify;
use tokio::task::yield_now;

use super::key_tree_test::{leaves, tree};
use super::{failure, key, key_with, name, object_type, plain_schema};
use crate::api::engine_execution_context::ExecutionHandle;
use crate::api::engine_object_data::EngineObjectData;
use crate::api::engine_value::EngineValue;
use crate::api::materialized_field_value_reader::{
    DefaultMaterializedFieldValueReader, MaterializedFieldValueReader, ReadResult,
};
use crate::api::resolved_engine_object_data::ResolvedEngineObjectData;
use crate::deferred::deferred::Outcome;
use crate::deferred::job::cancellation;
use crate::runtime::exceptions::InternalEngineException;
use crate::runtime::execution::object_engine_result::Key;
use crate::runtime::mat::{KeyTree, LedgerSource, Mat, MatLedger, MatLedgerImpl, MatPath, MatResult, NullMat, Segment};

type Materialize = dyn Fn(usize, KeyTree) -> BoxFuture<'static, Outcome<MatResult>> + Send + Sync;

/// Calls a function with the number of the call, from 1, and what is requested.
struct FakeMat {
    requests: Arc<Mutex<Vec<KeyTree>>>,
    materialize: Box<Materialize>,
}
impl Mat for FakeMat {
    fn materialize<'a>(
        &'a self,
        requested: &'a KeyTree,
        _: &'a Arc<dyn ExecutionHandle>,
    ) -> BoxFuture<'a, Outcome<MatResult>> {
        let mut requests = self.requests.lock().unwrap();
        requests.push(requested.clone());
        (self.materialize)(requests.len(), requested.clone())
    }
}

struct Handle;
impl ExecutionHandle for Handle {}

#[derive(Clone)]
struct Ledger {
    ledger: Arc<MatLedgerImpl>,
    requests: Arc<Mutex<Vec<KeyTree>>>,
}
impl Ledger {
    fn new<F>(materialize: F) -> Self
    where
        F: Fn(usize, KeyTree) -> BoxFuture<'static, Outcome<MatResult>> + Send + Sync + 'static,
    {
        let requests = Arc::<Mutex<Vec<_>>>::default();
        let mat = FakeMat { requests: requests.clone(), materialize: Box::new(materialize) };
        let ledger = MatLedgerImpl::new("Foo".into(), Box::new(mat), Arc::new(DefaultMaterializedFieldValueReader));
        Self { ledger: Arc::new(ledger), requests }
    }
    /// All materializations give this.
    fn giving(data: JsonValue) -> Self {
        Self::new(move |_, requested| ready(Ok(result(requested, data.clone()))).boxed())
    }
    /// Has only a first result.
    fn with(coverage: KeyTree, data: JsonValue) -> Self {
        Self::new(|_, requested| panic!("{requested:?} is not expected")).initialize(coverage, data)
    }
    fn reading_with(reader: impl MaterializedFieldValueReader + 'static, coverage: KeyTree, data: JsonValue) -> Self {
        let ledger = Arc::new(MatLedgerImpl::new("Foo".into(), Box::new(NullMat), Arc::new(reader)));
        Self { ledger, requests: Arc::default() }.initialize(coverage, data)
    }
    fn initialize(self, coverage: KeyTree, data: JsonValue) -> Self {
        self.ledger.initialize(result(coverage, data)).unwrap();
        self
    }

    async fn ensure(&self, requested: &KeyTree) -> Outcome<()> {
        self.ledger.ensure_coverage(requested, &handle()).await
    }
    async fn initial(&self, requested: &KeyTree) -> Outcome<Option<Arc<dyn EngineObjectData>>> {
        self.ledger.materialize_initial(requested, &handle()).await
    }
    fn start(&self, requested: &KeyTree) -> tokio::task::JoinHandle<Outcome<()>> {
        let (ledger, requested) = (self.clone(), requested.clone());
        tokio::spawn(async move { ledger.ensure(&requested).await })
    }
    async fn source(&self, path: &MatPath, key: &Key) -> Outcome<LedgerSource> {
        self.ledger.resolve_source(path, key).await
    }
    async fn fetch_at(&self, path: &MatPath, key: &Key) -> JsonValue {
        fetch(self.source(path, key).await.unwrap(), key).await
    }
    /// A field of the root object.
    async fn fetch(&self, field: &str) -> JsonValue {
        self.fetch_at(&root(), &key(field)).await
    }
    fn ready(&self, path: &MatPath, key: &Key) -> Option<LedgerSource> {
        self.ledger.resolve_source_if_ready(path, key).unwrap()
    }
    async fn subtree(&self, path: &MatPath) -> KeyTree {
        self.ledger.subtree_at(path).await.unwrap()
    }
    fn requests(&self) -> Vec<KeyTree> {
        self.requests.lock().unwrap().clone()
    }
}

fn handle() -> Arc<dyn ExecutionHandle> {
    Arc::new(Handle)
}
fn fail<T>(message: &str) -> Outcome<T> {
    Err(IllegalStateException(message.into()).into())
}
async fn fetch(source: LedgerSource, key: &Key) -> JsonValue {
    let LedgerSource::Resolved(Some(object)) = source else { panic!("there is no object") };
    match object.fetch(key.name()).await.unwrap() {
        EngineValue::Scalar(value) => value,
        other => panic!("not a scalar: {other:?}"),
    }
}

/// An object of type `Foo`. Objects in it are of type `Bar`, unless they have a `__typename`.
fn object(type_name: &str, fields: JsonValue) -> Arc<dyn EngineObjectData> {
    let schema = plain_schema("type Query { x: Int } type Foo { x: Int } type Bar { x: Int }");
    let fields = super::map(fields).into_iter().map(|(name, value)| (name, engine_value(value))).collect();
    Arc::new(ResolvedEngineObjectData::new(object_type(&schema, type_name), fields))
}
fn engine_value(value: JsonValue) -> EngineValue {
    match value {
        JsonValue::Object(_) => {
            let type_name = value.get("__typename").and_then(JsonValue::as_str).unwrap_or("Bar").to_owned();
            EngineValue::Object(object(&type_name, value))
        }
        JsonValue::Array(items) => EngineValue::List(items.into_iter().map(engine_value).collect()),
        value => value.into(),
    }
}
fn result(coverage: KeyTree, data: JsonValue) -> MatResult {
    let source = (!data.is_null()).then(|| object("Foo", data));
    MatResult::new(coverage, Ok(source))
}
fn foo(fields: &[&str]) -> KeyTree {
    leaves("Foo", fields)
}
fn foo_bar(key: &Key, fields: &[&str]) -> KeyTree {
    tree([("Foo", key.clone(), leaves("Bar", fields))])
}
fn root() -> MatPath {
    MatPath::root(name("Foo"))
}
fn path(key: &Key, indices: &[usize]) -> MatPath {
    let segment = Segment { object_type: name("Bar"), key: key.clone(), indices: indices.into() };
    MatPath { segments: vec![segment], ..root() }
}
fn with_id(field: &str, alias: &str, id: i32) -> Key {
    key_with(field, Some(alias), json!({ "id": id }))
}

#[tokio::test]
async fn values_of_the_first_result() {
    let (bar, x) = (key("bar"), key("x"));
    for (coverage, data, path, key, expected) in [
        (foo(&["a"]), json!({ "a": "A" }), root(), key("a"), "A"),
        (foo(&["id"]), json!({ "id": "Foo:1" }), root(), key("id"), "Foo:1"),
        (foo(&["__typename"]), json!({ "__typename": "Foo" }), root(), key("__typename"), "Foo"),
        (foo_bar(&bar, &["x"]), json!({ "bar": { "x": "X" } }), path(&bar, &[]), x.clone(), "X"),
        (foo_bar(&bar, &["x"]), json!({ "bar": [{ "x": "X" }] }), path(&bar, &[0]), x.clone(), "X"),
        (foo_bar(&bar, &["x"]), json!({ "bar": [[], [null, { "x": "X" }]] }), path(&bar, &[1, 1]), x, "X"),
    ] {
        let ledger = Ledger::with(coverage, data);
        assert_eq!(expected, ledger.fetch_at(&path, &key).await, "{path:?}");
        assert_eq!(expected, fetch(ledger.ready(&path, &key).unwrap(), &key).await, "{path:?}");
    }
    let aliased = key_with("child", Some("selected"), json!({}));
    let ledger = Ledger::with(foo_bar(&aliased, &["x"]), json!({ "child": [{ "x": "X" }] }));
    assert_eq!("X", fetch(ledger.ready(&path(&aliased, &[0]), &key("x")).unwrap(), &key("x")).await);
}

/// `None` stands for a missing field.
#[tokio::test]
async fn objects_that_are_not_there() {
    let bar = key("bar");
    for (data, path, key, is_missing) in [
        (json!(null), root(), key("a"), false),
        (json!({ "bar": null }), path(&bar, &[]), key("x"), false),
        (json!({ "bar": [null] }), path(&bar, &[0]), key("x"), false),
        (json!({}), path(&bar, &[]), key("x"), true),
    ] {
        let ledger = Ledger::with(foo(&["a"]).plus(&foo_bar(&bar, &["x"])), data);
        for source in [Some(ledger.source(&path, &key).await.unwrap()), ledger.ready(&path, &key)] {
            match source {
                Some(LedgerSource::Missing) => assert!(is_missing, "{path:?}"),
                Some(LedgerSource::Resolved(None)) => assert!(!is_missing, "{path:?}"),
                _ => panic!("{path:?}"),
            }
        }
    }
}

#[tokio::test]
async fn data_that_does_not_fit() {
    let bar = key("bar");
    for (data, indices, message) in [
        (json!({ "bar": [] }), &[0][..], "list at `bar` has 0 items, expected index 0"),
        (json!({ "bar": {} }), &[0], "expected list at `bar`"),
        (json!({ "bar": 1 }), &[], "expected object"),
        (json!({ "bar": { "__typename": "Foo" } }), &[], "expected object of type `Bar`, found `Foo`"),
    ] {
        let ledger = Ledger::with(foo_bar(&bar, &["x"]), data);
        let path = path(&bar, indices);
        let failure = failure::<InternalEngineException>(ledger.source(&path, &key("x")).await);
        assert!((*failure).to_string().contains(message), "{failure}");
        let ready = ledger.ledger.resolve_source_if_ready(&path, &key("x"));
        assert!((*ready.err().unwrap()).to_string().contains(message));
    }
    // The first result decides the type of the root.
    let ledger = Ledger::with(foo(&["a"]), json!({ "a": 1 }));
    let failure = ledger.source(&MatPath::root(name("Bar")), &key("a")).await.err().unwrap();
    assert!((*failure).to_string().contains("expected object of type `Foo`, found `Bar`"), "{failure}");
}

#[tokio::test]
async fn fields_that_no_result_covers() {
    let ledger = Ledger::with(foo(&["a"]), json!({ "a": "A" }));
    let failure = failure::<InternalEngineException>(ledger.source(&root(), &key("b")).await);
    assert!((*failure).to_string().contains("Key(name='b'"), "{failure}");
    assert!(ledger.ready(&root(), &key("b")).is_none());
}

#[tokio::test]
async fn pending_materializations_are_not_ready() {
    let gate = Arc::new(Notify::new());
    let wait = gate.clone();
    let ledger = Ledger::new(move |_, requested| {
        let wait = wait.clone();
        async move {
            wait.notified().await;
            Ok(result(requested, json!({ "a": "A" })))
        }
        .boxed()
    });
    let initial = ledger.clone();
    let pending = tokio::spawn(async move { initial.initial(&foo(&["a"])).await.map(|_| ()) });
    yield_now().await;
    assert!(ledger.ready(&root(), &key("a")).is_none());
    // It is already used.
    failure::<IllegalStateException>(ledger.initial(&foo(&["a"])).await);
    gate.notify_one();
    pending.await.unwrap().unwrap();
    assert_eq!("A", fetch(ledger.ready(&root(), &key("a")).unwrap(), &key("a")).await);
    assert_eq!(1, ledger.requests().len());
}

/// Reads by the response key, and only when it may wait.
struct Reader {
    calls: Arc<AtomicUsize>,
    is_missing: bool,
}
impl MaterializedFieldValueReader for Reader {
    fn read<'a>(
        &'a self,
        source: &'a dyn EngineObjectData,
        _: &'a str,
        response_key: &'a str,
    ) -> BoxFuture<'a, Outcome<ReadResult>> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        async move { Ok(ReadResult { value: source.fetch(response_key).await?, field_is_missing: self.is_missing }) }
            .boxed()
    }
}

#[tokio::test]
async fn custom_readers() {
    let one = key_with("bar", Some("selectedObject"), json!({}));
    let many = key_with("bars", Some("selectedList"), json!({}));
    let coverage = foo_bar(&one, &["x"]).plus(&foo_bar(&many, &["x"]));
    let data = json!({ "selectedObject": { "x": "object" }, "selectedList": [null, { "x": "list" }] });
    let calls = Arc::<AtomicUsize>::default();
    let reader = Reader { calls: calls.clone(), is_missing: false };
    let ledger = Ledger::reading_with(reader, coverage.clone(), data.clone());
    assert!(ledger.ready(&path(&one, &[]), &key("x")).is_none());
    assert_eq!(0, calls.load(Ordering::SeqCst));
    assert_eq!("object", ledger.fetch_at(&path(&one, &[]), &key("x")).await);
    assert_eq!("list", ledger.fetch_at(&path(&many, &[1]), &key("x")).await);
    assert_eq!(2, calls.load(Ordering::SeqCst));

    let ledger = Ledger::reading_with(Reader { calls, is_missing: true }, coverage, data);
    assert!(matches!(ledger.source(&path(&one, &[]), &key("x")).await, Ok(LedgerSource::Missing)));
}

#[tokio::test]
async fn lists_are_matched_by_index() {
    let bars = key("bar");
    let ledger = Ledger::giving(json!({ "bar": [{ "b": 3 }, { "b": 4 }] }))
        .initialize(foo_bar(&bars, &["a"]), json!({ "bar": [{ "a": 1 }, { "a": 2 }] }));
    ledger.ensure(&foo_bar(&bars, &["b"])).await.unwrap();
    assert_eq!(2, ledger.fetch_at(&path(&bars, &[1]), &key("a")).await);
    assert_eq!(4, ledger.fetch_at(&path(&bars, &[1]), &key("b")).await);

    let ledger = Ledger::giving(json!({ "bar": [{ "__typename": "Foo" }] }))
        .initialize(foo_bar(&bars, &["a"]), json!({ "bar": [{}] }));
    ledger.ensure(&foo_bar(&bars, &["b"])).await.unwrap();
    let failure = ledger.source(&path(&bars, &[0]), &key("b")).await.err().unwrap();
    assert!((*failure).to_string().contains("expected object of type `Bar`, found `Foo`"), "{failure}");
}

/// A failed result is reported by the reads. Fields that were there before are not affected.
#[tokio::test]
async fn failed_results() {
    let ledger = Ledger::new(|_, requested| ready(Ok(MatResult::new(requested, fail("failed")))).boxed())
        .initialize(foo(&["a"]), json!({ "a": "A" }));
    ledger.ensure(&foo(&["a", "b"])).await.unwrap();
    assert_eq!(vec![foo(&["b"])], ledger.requests());
    assert_eq!("A", ledger.fetch("a").await);
    let failed = failure::<IllegalStateException>(ledger.source(&root(), &key("b")).await);
    assert_eq!("failed", (*failed).to_string());
    let ready = failure::<IllegalStateException>(ledger.ledger.resolve_source_if_ready(&root(), &key("b")));
    assert_eq!(failed, ready);
}

/// Aliases with other arguments are other fields, also on the way to an object.
#[tokio::test]
async fn arguments_are_kept_apart() {
    let (first, second) = (with_id("value", "a", 1), with_id("value", "b", 2));
    let only = |key: &Key| tree([("Foo", key.clone(), KeyTree::empty())]);
    let ledger = Ledger::giving(json!({ "value": "second" })).initialize(only(&first), json!({ "value": "first" }));
    ledger.ensure(&only(&second)).await.unwrap();
    assert_eq!("first", ledger.fetch_at(&root(), &first).await);
    assert_eq!("second", ledger.fetch_at(&root(), &second).await);
    assert_eq!(1, ledger.requests().len());

    let (first, second) = (with_id("child", "a", 1), with_id("child", "b", 2));
    let ledger = Ledger::giving(json!({ "child": { "y": "second" } }))
        .initialize(foo_bar(&first, &["x"]), json!({ "child": { "x": "first" } }));
    ledger.ensure(&foo_bar(&second, &["y"])).await.unwrap();
    assert_eq!("second", ledger.fetch_at(&path(&second, &[]), &key("y")).await);
    assert_eq!(leaves("Bar", &["x"]), ledger.subtree(&path(&first, &[])).await);
    assert_eq!(leaves("Bar", &["y"]), ledger.subtree(&path(&second, &[])).await);
}

#[tokio::test]
async fn initial_materialization() {
    let ledger = Ledger::giving(json!({ "a": "A" }));
    assert_eq!(KeyTree::empty(), ledger.subtree(&root()).await);
    let source = ledger.initial(&foo(&["a"])).await.unwrap().unwrap();
    assert_eq!(EngineValue::from(json!("A")), source.fetch("a").await.unwrap());
    assert_eq!(foo(&["a"]), ledger.subtree(&root()).await);
    ledger.ensure(&foo(&["a"])).await.unwrap();
    assert_eq!(1, ledger.requests().len());

    failure::<IllegalStateException>(ledger.ledger.initialize(result(foo(&["a"]), json!(null))));
    failure::<IllegalStateException>(ledger.initial(&foo(&["b"])).await);
}

#[tokio::test]
async fn work_is_launched_after_the_result_is_recorded() {
    let this = Arc::<OnceLock<Ledger>>::default();
    let seen = Arc::<Mutex<Vec<KeyTree>>>::default();
    let (later, launched) = (this.clone(), seen.clone());
    let ledger = Ledger::new(move |_, requested| {
        let (later, launched) = (later.clone(), launched.clone());
        let launch = move || {
            let covered = later.get().unwrap().subtree(&root()).now_or_never();
            launched.lock().unwrap().push(covered.unwrap());
        };
        let coverage = requested.plus(&foo(&["b"]));
        let launch_after_record: Option<Box<dyn FnOnce() + Send + Sync>> = Some(Box::new(launch));
        ready(Ok(MatResult { launch_after_record, ..result(coverage, json!({ "a": 1, "b": 2 })) })).boxed()
    });
    let _ = this.set(ledger.clone());
    ledger.initial(&foo(&["a"])).await.unwrap();
    assert_eq!(vec![foo(&["a", "b"])], *seen.lock().unwrap());
}

#[tokio::test]
async fn only_missing_fields_are_materialized() {
    let surplus = key_with("value", Some("alias"), json!({ "factor": 2 }));
    let surplus_tree = tree([("Foo", surplus.clone(), KeyTree::empty())]);
    let ledger = Ledger::giving(json!({ "value": "surplus" })).initialize(foo(&["a"]), json!({ "a": "A" }));
    ledger.ensure(&foo(&["a"])).await.unwrap();
    assert!(ledger.requests().is_empty());
    ledger.ensure(&foo(&["a"]).plus(&surplus_tree)).await.unwrap();
    assert_eq!(vec![surplus_tree.clone()], ledger.requests());
    assert_eq!(foo(&["a"]).plus(&surplus_tree), ledger.subtree(&root()).await);
    assert_eq!("surplus", ledger.fetch_at(&root(), &surplus).await);

    let bar = key("bar");
    let ledger = Ledger::giving(json!({ "bar": { "b": "B" } }))
        .initialize(foo_bar(&bar, &["a"]), json!({ "bar": { "a": "A" } }));
    ledger.ensure(&foo_bar(&bar, &["b"])).await.unwrap();
    assert_eq!(leaves("Bar", &["a", "b"]), ledger.subtree(&path(&bar, &[])).await);
}

/// Waits for its gate in each call.
fn gated(gates: usize, data: JsonValue) -> (Ledger, Vec<Arc<Notify>>) {
    let gates: Vec<_> = (0..gates).map(|_| Arc::new(Notify::new())).collect();
    let waits = gates.clone();
    let ledger = Ledger::new(move |call, requested| {
        let (gate, data) = (waits.get(call - 1).cloned(), data.clone());
        async move {
            if let Some(gate) = gate {
                gate.notified().await;
            }
            Ok(result(requested, data))
        }
        .boxed()
    });
    (ledger, gates)
}

#[tokio::test]
async fn concurrent_requests_share_a_materialization() {
    let (ledger, gates) = gated(1, json!({ "a": "A" }));
    let requests: Vec<_> = (0..100).map(|_| ledger.start(&foo(&["a"]))).collect();
    yield_now().await;
    gates[0].notify_one();
    for request in requests {
        request.await.unwrap().unwrap();
    }
    assert_eq!(1, ledger.requests().len());
    assert_eq!("A", ledger.fetch("a").await);
}

/// The third request is for what both others are fetching, and for one more field.
#[tokio::test]
async fn concurrent_requests_for_different_fields() {
    let (ledger, gates) = gated(2, json!({ "a": "A", "b": "B", "c": "C" }));
    let requests = [foo(&["a"]), foo(&["b"]), foo(&["a", "b", "c"])].map(|requested| ledger.start(&requested));
    yield_now().await;
    // None of them has to wait before it starts.
    assert_eq!(vec![foo(&["a"]), foo(&["b"]), foo(&["c"])], ledger.requests());
    for _ in 0..5 {
        yield_now().await;
    }
    assert!(!requests[2].is_finished());
    gates.iter().for_each(|gate| gate.notify_one());
    for request in requests {
        request.await.unwrap().unwrap();
    }
    assert_eq!(3, ledger.requests().len());
    for (field, expected) in [("a", "A"), ("b", "B"), ("c", "C")] {
        assert_eq!(expected, ledger.fetch(field).await);
    }
}

/// The requests that wait fail as well. A later request tries again.
#[tokio::test]
async fn failed_and_cancelled_materializations_can_be_retried() {
    for is_cancelled in [false, true] {
        let gate = Arc::new(Notify::new());
        let wait = gate.clone();
        let ledger = Ledger::new(move |call, requested| {
            let wait = wait.clone();
            async move {
                if call == 1 {
                    wait.notified().await;
                    return fail("mat exploded");
                }
                Ok(result(requested, json!({ "a": "A" })))
            }
            .boxed()
        });
        let first = ledger.start(&foo(&["a"]));
        yield_now().await;
        let waiter = ledger.start(&foo(&["a"]));
        yield_now().await;
        if is_cancelled {
            first.abort();
            assert!(waiter.await.unwrap().unwrap_err().is_cancellation());
        } else {
            gate.notify_one();
            let failures = [first.await, waiter.await].map(|done| failure::<IllegalStateException>(done.unwrap()));
            assert_eq!("mat exploded", (*failures[0]).to_string());
            assert_eq!(failures[0], failures[1]);
        }
        assert_eq!(1, ledger.requests().len());
        ledger.ensure(&foo(&["a"])).await.unwrap();
        assert_eq!(2, ledger.requests().len());
        assert_eq!("A", ledger.fetch("a").await);
    }
}

/// Resolvers can read from the object that they are running for.
#[tokio::test]
async fn a_mat_can_use_its_own_ledger() {
    for (nested, calls) in [(KeyTree::empty(), 1), (foo(&["b"]), 2)] {
        let this = Arc::<OnceLock<Ledger>>::default();
        let later = this.clone();
        let ledger = Ledger::new(move |call, requested| {
            let (later, nested) = (later.clone(), nested.clone());
            async move {
                if call == 1 {
                    later.get().unwrap().ensure(&nested).await?;
                }
                Ok(result(requested, json!({ "a": "A", "b": "B" })))
            }
            .boxed()
        });
        let _ = this.set(ledger.clone());
        ledger.initial(&foo(&["a"])).await.unwrap();
        assert_eq!(calls, ledger.requests().len());
        assert_eq!("A", ledger.fetch("a").await);
        if calls == 2 {
            assert_eq!("B", ledger.fetch("b").await);
        }
    }
}

/// A result that finds out about fields that it was not asked for, and counts how often it does.
fn returning<F>(coverage: KeyTree, data: JsonValue, returned: F) -> (MatResult, Arc<AtomicUsize>)
where
    F: Fn() -> BoxFuture<'static, Outcome<KeyTree>> + Send + Sync + 'static,
{
    let inspections = Arc::<AtomicUsize>::default();
    let count = inspections.clone();
    let returned = move || {
        count.fetch_add(1, Ordering::SeqCst);
        returned()
    };
    (MatResult { returned_coverage: Some(Box::new(returned)), ..result(coverage, data) }, inspections)
}
fn returning_b() -> (MatResult, Arc<AtomicUsize>) {
    returning(foo(&["a"]), json!({ "a": "A", "b": "B" }), || ready(Ok(foo(&["b"]))).boxed())
}

#[tokio::test]
async fn data_is_only_inspected_for_other_fields() {
    let ledger = Ledger::giving(json!({ "c": "C" }));
    let (first, inspections) = returning_b();
    ledger.ledger.initialize(first).unwrap();
    ledger.ensure(&foo(&["a"])).await.unwrap();
    assert!(ledger.ledger.covers(&foo(&["a"])) && !ledger.ledger.covers(&foo(&["b"])));
    assert_eq!("A", ledger.fetch("a").await);
    assert_eq!(0, inspections.load(Ordering::SeqCst));

    ledger.ensure(&foo(&["b"])).await.unwrap();
    ledger.ensure(&foo(&["b"])).await.unwrap();
    assert!(ledger.ledger.covers(&foo(&["b"])) && ledger.requests().is_empty());
    assert_eq!("B", ledger.fetch("b").await);
    ledger.ensure(&foo(&["b", "c"])).await.unwrap();
    assert_eq!(vec![foo(&["c"])], ledger.requests());
    assert_eq!("C", ledger.fetch("c").await);
    assert_eq!(1, inspections.load(Ordering::SeqCst));

    let ledger = Ledger::giving(json!({}));
    ledger.ledger.initialize(returning_b().0).unwrap();
    assert_eq!(foo(&["a", "b"]), ledger.subtree(&root()).await);
    failure::<IllegalStateException>(ledger.ledger.initialize(returning_b().0));
}

/// The result for `c` has `b` as well, but that is not known when `b` is requested.
#[tokio::test]
async fn the_first_result_with_a_field_counts() {
    let gates = [Arc::new(Notify::new()), Arc::new(Notify::new())];
    let waits = gates.clone();
    let ledger = Ledger::new(move |call, requested| {
        let gate = waits[call - 1].clone();
        async move {
            gate.notified().await;
            Ok(match call {
                1 => returning(requested, json!({ "c": "C", "b": "B1" }), || ready(Ok(foo(&["b"]))).boxed()).0,
                _ => result(requested, json!({ "b": "B2" })),
            })
        }
        .boxed()
    })
    .initialize(foo(&["a"]), json!({ "a": "A" }));
    let requests = [foo(&["c"]), foo(&["b"])].map(|requested| ledger.start(&requested));
    yield_now().await;
    for (gate, request) in gates.iter().zip(requests) {
        gate.notify_one();
        request.await.unwrap().unwrap();
    }
    assert!(ledger.ready(&root(), &key("b")).is_none());
    assert_eq!("B1", ledger.fetch("b").await);
    assert_eq!("B1", fetch(ledger.ready(&root(), &key("b")).unwrap(), &key("b")).await);
}

#[tokio::test]
async fn failed_inspections() {
    let ledger = Ledger::new(|_, requested| {
        let data = if requested == foo(&["c"]) { json!({ "c": "C" }) } else { json!({ "b": "B2" }) };
        ready(Ok(result(requested, data))).boxed()
    });
    let data = json!({ "a": "A", "b": "B" });
    let (first, inspections) = returning(foo(&["a"]), data.clone(), || ready(fail("broken data")).boxed());
    ledger.ledger.initialize(first).unwrap();
    ledger.ensure(&foo(&["c"])).await.unwrap();
    ledger.ensure(&foo(&["b"])).await.unwrap();
    assert_eq!(vec![foo(&["c"]), foo(&["b"])], ledger.requests());
    assert_eq!(1, inspections.load(Ordering::SeqCst));
    for (field, expected) in [("a", "A"), ("b", "B2"), ("c", "C")] {
        assert_eq!(expected, ledger.fetch(field).await);
    }

    let ledger = Ledger::giving(json!({}));
    let (first, _) = returning(foo(&["a"]), data, || ready(Err(cancellation("canceled"))).boxed());
    ledger.ledger.initialize(first).unwrap();
    assert!(ledger.ensure(&foo(&["b"])).await.unwrap_err().is_cancellation());
    assert!(ledger.requests().is_empty());
}

/// Other materializations can finish while the data of one is inspected.
#[tokio::test]
async fn inspections_do_not_block() {
    let gates = [Arc::new(Notify::new()), Arc::new(Notify::new())];
    let (for_c, for_walk) = (gates[0].clone(), gates[1].clone());
    let ledger = Ledger::new(move |call, requested| {
        let (for_c, for_walk) = (for_c.clone(), for_walk.clone());
        async move {
            if call == 1 {
                for_c.notified().await;
                return Ok(result(requested, json!({ "c": "C" })));
            }
            let walk = move || {
                let gate = for_walk.clone();
                async move {
                    gate.notified().await;
                    Ok(foo(&["b"]))
                }
                .boxed()
            };
            Ok(returning(requested, json!({ "d": "D", "b": "B" }), walk).0)
        }
        .boxed()
    })
    .initialize(foo(&["a"]), json!({ "a": "A" }));
    let c = ledger.start(&foo(&["c"]));
    yield_now().await;
    ledger.ensure(&foo(&["d"])).await.unwrap();
    let inspecting = ledger.start(&foo(&["b"]));
    yield_now().await;
    gates[0].notify_one();
    c.await.unwrap().unwrap();
    assert!(!inspecting.is_finished());
    gates[1].notify_one();
    inspecting.await.unwrap().unwrap();
    assert_eq!(2, ledger.requests().len());
    assert_eq!("C", ledger.fetch("c").await);
    assert_eq!("B", ledger.fetch("b").await);
}
