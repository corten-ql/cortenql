// Ported from LedgerReaderTest.kt, with tests for `MatSource`, which upstream only tests indirectly.
use std::sync::{Arc, Mutex};

use cortenql_errors::throwable::Throwable;
use futures_util::future::{ready, BoxFuture, FutureExt};
use serde_json::{json, Value as JsonValue};

use super::key_tree_test::{leaves, tree};
use super::{key, key_with, map, name, object_type, plain_schema};
use crate::api::engine_execution_context::ExecutionHandle;
use crate::api::engine_object_data::{EngineObjectData, GraphQLObjectType};
use crate::api::engine_value::EngineValue;
use crate::api::materialized_field_value_reader::{
    DefaultMaterializedFieldValueReader, MaterializedFieldValueReader, ReadResult,
};
use crate::api::resolution_policy::ResolutionPolicy;
use crate::api::resolved_engine_object_data::ResolvedEngineObjectData;
use crate::deferred::deferred::Outcome;
use crate::runtime::execution::object_engine_result::Key;
use crate::runtime::mat::{
    KeyTree, LedgerMatSource, LedgerReader, LedgerSource, MatLedger, MatPath, MatSource, Segment,
};

type SourceFor = Box<dyn Fn(&MatPath, &Key) -> LedgerSource + Send + Sync>;

struct MockLedger {
    source_for: SourceFor,
    /// Whether the sources are available without waiting.
    is_ready: bool,
    requests: Mutex<Vec<(MatPath, Key)>>,
}
impl MatLedger for MockLedger {
    fn ensure_coverage<'a>(&'a self, _: &'a KeyTree, _: &'a Arc<dyn ExecutionHandle>) -> BoxFuture<'a, Outcome<()>> {
        unreachable!()
    }
    fn resolve_source<'a>(&'a self, path: &'a MatPath, key: &'a Key) -> BoxFuture<'a, Outcome<LedgerSource>> {
        self.requests.lock().unwrap().push((path.clone(), key.clone()));
        ready(Ok((self.source_for)(path, key))).boxed()
    }
    fn resolve_source_if_ready(&self, path: &MatPath, key: &Key) -> Outcome<Option<LedgerSource>> {
        Ok(self.is_ready.then(|| (self.source_for)(path, key)))
    }
    fn subtree_at<'a>(&'a self, _: &'a MatPath) -> BoxFuture<'a, Outcome<KeyTree>> {
        unreachable!()
    }
}
fn ledger(source_for: impl Fn(&MatPath, &Key) -> LedgerSource + Send + Sync + 'static) -> Arc<MockLedger> {
    Arc::new(MockLedger { source_for: Box::new(source_for), is_ready: false, requests: Mutex::default() })
}

fn root_type() -> GraphQLObjectType {
    object_type(&plain_schema("type Query { x: Int } type Root { id: ID }"), "Root")
}
fn resolved(data: JsonValue) -> LedgerSource {
    let data = map(data).into_iter().map(|(name, value)| (name, value.into())).collect();
    let object: Arc<dyn EngineObjectData> = Arc::new(ResolvedEngineObjectData::new(root_type(), data));
    LedgerSource::Resolved(Some(object))
}
fn reader(ledger: Arc<MockLedger>, path: MatPath, shape: KeyTree, root_node_id: Option<&str>) -> LedgerReader {
    let values = Arc::new(DefaultMaterializedFieldValueReader);
    LedgerReader::new(ledger, path, &shape, values, root_node_id.map(str::to_owned))
}
fn result(value: JsonValue, field_is_missing: bool) -> ReadResult {
    ReadResult { value: value.into(), field_is_missing }
}
fn root_path() -> MatPath {
    MatPath::root(name("Root"))
}
fn child_path() -> MatPath {
    let child = Segment { object_type: name("Child"), key: key("child"), indices: Vec::new() };
    MatPath { segments: vec![child], ..root_path() }
}

#[test]
fn can_fetch_needs_the_exact_key() {
    let (selected, stale) = (
        key_with("value", Some("selected"), json!({ "x": 2 })),
        key_with("value", Some("selected"), json!({ "x": 1 })),
    );
    let unused = || ledger(|_, _| unreachable!());
    let root = reader(unused(), root_path(), tree([("Root", selected.clone(), KeyTree::empty())]), None);
    assert!(root.can_fetch(&selected) && !root.can_fetch(&stale));
    let child = reader(unused(), child_path(), tree([("Root", key("child"), leaves("Child", &["name"]))]), None);
    assert!(child.can_fetch(&key("name")) && !child.can_fetch(&key_with("name", Some("other"), json!({}))));
}

#[tokio::test]
async fn read() {
    let alias = key_with("name", Some("displayName"), json!({}));
    for (source, key, expected) in [
        (resolved(json!({ "name": "Ada" })), alias, result(json!("Ada"), false)),
        (resolved(json!({ "present": null })), key("present"), result(json!(null), false)),
        (resolved(json!({ "present": null })), key("missing"), result(json!(null), true)),
        (LedgerSource::Resolved(None), key("name"), result(json!(null), false)),
        (LedgerSource::Missing, key("name"), result(json!(null), true)),
    ] {
        let source_for = source.clone();
        let slow = ledger(move |_, _| source_for.clone());
        let slow_reader = reader(slow.clone(), child_path(), KeyTree::empty(), None);
        assert_eq!(None, slow_reader.read_if_ready(&key).unwrap());
        assert!(slow.requests.lock().unwrap().is_empty());
        assert_eq!(expected, slow_reader.read(&key).await.unwrap());
        assert_eq!(vec![(child_path(), key.clone())], *slow.requests.lock().unwrap());

        let fast =
            MockLedger { source_for: Box::new(move |_, _| source.clone()), is_ready: true, requests: Mutex::default() };
        let fast_reader = reader(Arc::new(fast), root_path(), KeyTree::empty(), None);
        assert_eq!(Some(expected), fast_reader.read_if_ready(&key).unwrap());
    }
}

/// Each materialization is found by the exact key, whatever its name in the other ones.
#[tokio::test]
async fn read_selects_the_materialization_by_key() {
    let aliased = key_with("displayName", Some("id"), json!({}));
    let expected_alias = aliased.clone();
    let by_key = ledger(move |_, key| match *key == expected_alias {
        true => resolved(json!({ "displayName": "display name" })),
        false => resolved(json!({ "id": "Root:1", "value": key.arguments().get("x") })),
    });
    let reader = reader(by_key, root_path(), KeyTree::empty(), None);
    assert_eq!(EngineValue::from(json!("display name")), reader.fetch_or_null(&aliased).await.unwrap());
    assert_eq!(EngineValue::from(json!("Root:1")), reader.fetch_or_null(&key("id")).await.unwrap());
    let argument = key_with("value", Some("selected"), json!({ "x": 2 }));
    assert_eq!(EngineValue::from(json!(2)), reader.fetch_or_null(&argument).await.unwrap());
}

#[tokio::test]
async fn custom_value_readers_get_both_names() {
    struct Names;
    impl MaterializedFieldValueReader for Names {
        fn read<'a>(
            &'a self,
            _: &'a dyn EngineObjectData,
            field_name: &'a str,
            response_key: &'a str,
        ) -> BoxFuture<'a, Result<ReadResult, Throwable>> {
            ready(Ok(result(json!(format!("{field_name}:{response_key}")), false))).boxed()
        }
    }
    let ledger = ledger(|_, _| resolved(json!({})));
    let reader = LedgerReader::new(ledger, root_path(), &KeyTree::empty(), Arc::new(Names), None);
    let selected = key_with("value", Some("selected"), json!({}));
    assert_eq!(result(json!("value:selected"), false), reader.read(&selected).await.unwrap());
}

#[tokio::test]
async fn failed_readers_report_their_failure() {
    let failure = Throwable::message("materialization failed");
    let reader = LedgerReader::failed(failure.clone());
    assert!(reader.can_fetch(&key("name")));
    assert_eq!(failure, reader.read(&key("name")).await.unwrap_err());
    assert_eq!(failure, reader.read_if_ready(&key("name")).unwrap_err());
}

#[tokio::test]
async fn root_node_id() {
    let id = key_with("id", Some("nodeId"), json!({}));
    let unused = reader(ledger(|_, _| unreachable!()), root_path(), KeyTree::empty(), Some("Root:1"));
    assert!(unused.can_fetch(&id));
    assert_eq!(result(json!("Root:1"), false), unused.read(&id).await.unwrap());
    assert_eq!(Some(result(json!("Root:1"), false)), unused.read_if_ready(&id).unwrap());

    // Another field with the alias `id`, and the ID of a nested object, are read as usual.
    let data = || ledger(|_, _| resolved(json!({ "displayName": "display name", "id": "Child:1" })));
    let root = reader(data(), root_path(), KeyTree::empty(), Some("Root:1"));
    let aliased = key_with("displayName", Some("id"), json!({}));
    assert_eq!(result(json!("display name"), false), root.read(&aliased).await.unwrap());
    let child = reader(data(), child_path(), KeyTree::empty(), Some("Root:1"));
    assert_eq!(result(json!("Child:1"), false), child.read(&key("id")).await.unwrap());
}

#[test]
fn ledgers_do_not_claim_coverage_by_default() {
    assert!(!ledger(|_, _| unreachable!()).covers(&KeyTree::empty()));
}

#[test]
fn embedded_sources_lead_to_the_ledger() {
    let schema = plain_schema("type Query { x: Int } type Root { child: Child } type Child { children: [Child] }");
    let (root, child) = (object_type(&schema, "Root"), object_type(&schema, "Child"));
    let mut source = LedgerMatSource::new(ledger(|_, _| unreachable!()));
    source.supplied_fields = Some(Arc::new(|ty: &GraphQLObjectType, field: &str| ty.name == "Child" && field == "x"));
    let source = Arc::new(MatSource::Ledger(source));
    let embedded = |parent_type: &GraphQLObjectType, parent: &Arc<MatSource>, field, indices| {
        Arc::new(MatSource::Embedded {
            parent_type: parent_type.clone(),
            parent: parent.clone(),
            segment: Segment { object_type: name("Child"), key: key(field), indices },
            field_resolution_policy: ResolutionPolicy::ParentManaged,
        })
    };
    let outer = embedded(&root, &source, "child", vec![]);
    let inner = embedded(&child, &outer, "children", vec![3]);

    assert_eq!(root_path(), source.route(&root).1);
    assert_eq!(child_path(), outer.route(&child).1);
    let path = inner.route(&child).1;
    assert_eq!(path.root_type, "Root");
    let steps: Vec<_> = path.segments.iter().map(|s| (s.key.name().as_str(), &*s.indices)).collect();
    assert_eq!(vec![("child", &[][..]), ("children", &[3][..])], steps);

    assert!(inner.supplies_field(&child, "x") && !inner.supplies_field(&root, "x"));
    assert_eq!(ResolutionPolicy::Standard, source.field_resolution_policy());
    assert_eq!(ResolutionPolicy::ParentManaged, inner.field_resolution_policy());
}
