// Ported from EngineObjectDataToKeyTreeTest.kt. Filters that depend on an alias, or that keep a field
// without what is below it, are not used for this and have no tests.
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;

use cortenql_errors::throwable::IllegalStateException;
use futures_util::future::{ready, BoxFuture, FutureExt};
use serde_json::{json, Value as JsonValue};

use super::key_tree_test::parse_tree;
use super::{map, object_type, plain_schema};
use crate::api::engine_object_data::{EngineObject, EngineObjectData, GraphQLObjectType};
use crate::api::engine_value::EngineValue;
use crate::api::materialized_field_value_reader::{
    DefaultMaterializedFieldValueReader, MaterializedFieldValueReader, ReadResult,
};
use crate::api::resolution_policy::ResolutionPolicy::{self, ParentManaged, Standard};
use crate::api::resolved_engine_object_data::ResolvedEngineObjectData;
use crate::runtime::mat::{CoverageFinder, KeyTree, OutputFilter};
use crate::runtime::object_data::lazy::{NodeEngineObjectDataImpl, ObjectRootFieldReference};
use crate::runtime::value::Outcome;

type ObjectData = Arc<dyn EngineObjectData>;

/// An object whose fields cannot be read, and for `None` not even listed.
struct Unreadable {
    object_type: GraphQLObjectType,
    selections: Option<Vec<String>>,
}
impl EngineObject for Unreadable {
    fn object_type(&self) -> &GraphQLObjectType {
        &self.object_type
    }
}
impl EngineObjectData for Unreadable {
    fn fetch<'a>(&'a self, selection: &'a str) -> BoxFuture<'a, Outcome<EngineValue>> {
        panic!("{selection} was read")
    }
    fn fetch_or_null<'a>(&'a self, selection: &'a str) -> BoxFuture<'a, Outcome<EngineValue>> {
        panic!("{selection} was read")
    }
    fn fetch_selections(&self) -> BoxFuture<'_, Outcome<Vec<String>>> {
        ready(Ok(self.selections.clone().expect("the selections were read"))).boxed()
    }
}

/// Counts how often its selections are listed.
struct Counting(ObjectData, Arc<AtomicUsize>);
impl EngineObject for Counting {
    fn object_type(&self) -> &GraphQLObjectType {
        self.0.object_type()
    }
}
impl EngineObjectData for Counting {
    fn fetch<'a>(&'a self, selection: &'a str) -> BoxFuture<'a, Outcome<EngineValue>> {
        self.0.fetch(selection)
    }
    fn fetch_or_null<'a>(&'a self, selection: &'a str) -> BoxFuture<'a, Outcome<EngineValue>> {
        self.0.fetch_or_null(selection)
    }
    fn fetch_selections(&self) -> BoxFuture<'_, Outcome<Vec<String>>> {
        self.1.fetch_add(1, Ordering::SeqCst);
        self.0.fetch_selections()
    }
}

/// Reads by the response key. Fields can also be reported as not readable.
struct ByResponseKey {
    is_readable: bool,
}
impl MaterializedFieldValueReader for ByResponseKey {
    fn read<'a>(
        &'a self,
        source: &'a dyn EngineObjectData,
        _: &'a str,
        response_key: &'a str,
    ) -> BoxFuture<'a, Outcome<ReadResult>> {
        async move {
            let field_is_missing = !source.fetch_selections().await?.iter().any(|name| name == response_key);
            Ok(ReadResult { value: source.fetch_or_null(response_key).await?, field_is_missing })
        }
        .boxed()
    }
    fn read_for_coverage<'a>(
        &'a self,
        source: &'a dyn EngineObjectData,
        field_name: &'a str,
        response_key: &'a str,
    ) -> BoxFuture<'a, Outcome<Option<ReadResult>>> {
        match self.is_readable {
            true => self.read(source, field_name, response_key).map(|read| read.map(Some)).boxed(),
            false => ready(Ok(None)).boxed(),
        }
    }
}

/// The field `broken` fails.
struct Failing;
impl MaterializedFieldValueReader for Failing {
    fn read<'a>(
        &'a self,
        source: &'a dyn EngineObjectData,
        field_name: &'a str,
        response_key: &'a str,
    ) -> BoxFuture<'a, Outcome<ReadResult>> {
        match field_name {
            "broken" => ready(Err(IllegalStateException("broken".into()).into())).boxed(),
            _ => DefaultMaterializedFieldValueReader.read(source, field_name, response_key),
        }
    }
}

/// Objects can have their own policy as `$policy`. Objects that cannot be read are standard ones.
struct Policies;
impl MaterializedFieldValueReader for Policies {
    fn read<'a>(
        &'a self,
        source: &'a dyn EngineObjectData,
        field_name: &'a str,
        response_key: &'a str,
    ) -> BoxFuture<'a, Outcome<ReadResult>> {
        async move { DefaultMaterializedFieldValueReader.read(source, field_name, response_key).await }.boxed()
    }
    fn resolution_policy(&self, source: &dyn EngineObjectData, inherited: ResolutionPolicy) -> ResolutionPolicy {
        let Some(source) = source.as_sync() else { return Standard };
        match source.get_or_null("$policy").unwrap() {
            EngineValue::Null => inherited,
            _ => ParentManaged,
        }
    }
}

/// Objects are of type `Bar`, unless they have a `__typename`. `$only` lists the fields of an object
/// whose values must not be read, `$reference` makes a `node` or a root `field`.
fn object(value: JsonValue, default_type: &str) -> ObjectData {
    let schema = plain_schema("type Query { x: Int } type Foo { x: Int } type Bar { x: Int } type Other { x: Int }");
    let mut fields = map(value);
    let type_name = fields.remove("__typename");
    let type_name = type_name.as_ref().and_then(JsonValue::as_str).unwrap_or(default_type);
    let object_type = object_type(&schema, type_name);
    if let Some(only) = fields.remove("$only") {
        return Arc::new(Unreadable { object_type, selections: serde_json::from_value(only).unwrap() });
    }
    match fields.get("$reference").and_then(JsonValue::as_str) {
        None => {}
        Some("node") => return Arc::new(NodeEngineObjectDataImpl::new("1", object_type, Arc::default(), None)),
        Some(_) => {
            let path = vec!["factory".into(), "create".into()];
            return Arc::new(ObjectRootFieldReference::new(path, object_type, map(json!({})), None));
        }
    }
    let fields = fields.into_iter().map(|(name, value)| (name, engine_value(value))).collect();
    Arc::new(ResolvedEngineObjectData::new(object_type, fields))
}
fn engine_value(value: JsonValue) -> EngineValue {
    match value {
        JsonValue::Object(_) => EngineValue::Object(object(value, "Bar")),
        JsonValue::Array(items) => EngineValue::List(items.into_iter().map(engine_value).collect()),
        value => value.into(),
    }
}

struct Finder {
    sdl: &'static str,
    filter: OutputFilter,
    reader: Arc<dyn MaterializedFieldValueReader>,
    policy: ResolutionPolicy,
}
impl Finder {
    fn new(sdl: &'static str) -> Self {
        let (filter, reader) = (OutputFilter::unbounded(), Arc::new(DefaultMaterializedFieldValueReader));
        Self { sdl, filter, reader, policy: Standard }
    }
    fn reader(self, reader: impl MaterializedFieldValueReader + 'static) -> Self {
        Self { reader: Arc::new(reader), ..self }
    }
    /// These fields have their own resolver.
    fn resolvers(self, fields: &'static [&str]) -> Self {
        Self { filter: OutputFilter::for_field(Arc::new(|_, name| fields.contains(&name))), ..self }
    }
    fn policy(self, policy: ResolutionPolicy) -> Self {
        Self { policy, ..self }
    }

    async fn find(&self, data: Option<ObjectData>, selections: KeyTree) -> KeyTree {
        let finder = CoverageFinder {
            schema: plain_schema(&format!("type Query {{ x: Int }} {}", self.sdl)),
            selections,
            filter: self.filter.clone(),
            reader: self.reader.clone(),
            policy: self.policy,
        };
        let found = tokio::time::timeout(Duration::from_secs(5), finder.find(data.as_ref())).await;
        found.expect("it waits for a reference").unwrap()
    }
    async fn check(&self, data: JsonValue, selections: &str, expected: &str) {
        let object = (!data.is_null()).then(|| object(data.clone(), "Foo"));
        let found = self.find(object, parse_tree(selections)).await;
        assert_eq!(parse_tree(expected), found, "{data} for {selections}");
    }
}

#[tokio::test]
async fn fields() {
    let find = Finder::new("type Foo { y: Int x(n: Int): Int }");
    for (data, selections, expected) in [
        // Null covers everything that was asked for.
        (json!(null), "Foo.y", "Foo.y"),
        (json!({}), "Foo.y", ""),
        (json!({ "y": 1 }), "", "Foo.y"),
        // Scalars do not have to be read.
        (json!({ "$only": ["y"] }), "Foo.y", "Foo.y"),
        (json!({ "z": 1 }), "", ""),
        // The data has the names of fields, not of aliases.
        (json!({ "a": 1 }), "Foo.a:y", ""),
        (json!({ "x": 1 }), "Foo.a:x(n=1)", "Foo.a:x(n=1)"),
        (json!({ "x": 1 }), "Foo.a:x(n=1) Foo.b:x(n=1)", "Foo.a:x(n=1) Foo.b:x(n=1)"),
        // It is not known for which arguments the value is.
        (json!({ "x": 1 }), "Foo.a:x(n=1) Foo.b:x(n=2)", ""),
        (json!({ "x": 1 }), "", ""),
        (json!({ "__typename": "Other", "$only": null }), "", ""),
    ] {
        find.check(data, selections, expected).await;
    }
    Finder::new("type Foo { y: Int }").resolvers(&["y"]).check(json!({ "y": 1 }), "", "").await;
}

#[tokio::test]
async fn objects() {
    let find = Finder::new("type Foo { y: Int bar: Bar foo: Foo } type Bar { x: Int y: Int z(n: Int): Int }");
    let (both, x) = ("Foo.bar[Bar.x Bar.y]", "Foo.bar[Bar.x]");
    for (data, selections, expected) in [
        (json!({ "bar": { "x": 1, "y": 1 } }), "", both),
        (json!({ "bar": { "x": 1 } }), both, x),
        (json!({ "bar": null }), x, x),
        (json!({ "bar": 1 }), x, "Foo.bar"),
        (json!({ "bar": { "__typename": "Other", "x": 1 } }), x, "Foo.bar"),
        // Aliases have the same value, so what was asked for by one of them is there for all.
        (
            json!({ "bar": { "x": 1, "y": 2 } }),
            "Foo.a:bar[Bar.x] Foo.b:bar[Bar.y]",
            "Foo.a:bar[Bar.x Bar.y] Foo.b:bar[Bar.x Bar.y]",
        ),
        (
            json!({ "bar": { "y": 1, "z": 2 } }),
            "Foo.a:bar[Bar.y] Foo.b:bar[Bar.z(n=2)]",
            "Foo.a:bar[Bar.y Bar.z(n=2)] Foo.b:bar[Bar.y Bar.z(n=2)]",
        ),
    ] {
        find.check(data, selections, expected).await;
    }
    let blocked = Finder::new("type Foo { bar: Bar } type Bar { x: Int }").resolvers(&["bar"]);
    blocked.check(json!({ "$only": ["bar"] }), "", "").await;
    let below = Finder::new("type Foo { bar: Bar } type Bar { x: Int }").resolvers(&["x"]);
    below.check(json!(null), x, "Foo.bar").await;
}

/// The failure belongs to the one field, so the others and what is around it stay known.
#[tokio::test]
async fn fields_that_fail() {
    let sdl = "type Foo { y: Int bar: Bar broken: Bar bars: [Bar] } type Bar { x: Int broken: Bar }";
    let find = Finder::new(sdl).reader(Failing);
    for (data, selections, expected) in [
        (json!({ "broken": {}, "y": 1 }), "Foo.broken[Bar.x]", "Foo.broken[Bar.x] Foo.y"),
        (
            json!({ "bar": { "broken": {}, "x": 1 } }),
            "Foo.bar[Bar.x Bar.broken[Bar.x]]",
            "Foo.bar[Bar.x Bar.broken[Bar.x]]",
        ),
        (
            json!({ "bars": [{ "broken": {}, "x": 1 }, { "broken": {}, "x": 2 }] }),
            "Foo.bars[Bar.x Bar.broken[Bar.x]]",
            "Foo.bars[Bar.x Bar.broken[Bar.x]]",
        ),
    ] {
        find.check(data, selections, expected).await;
    }
}

#[tokio::test]
async fn aliases_with_their_own_values() {
    let sdl = "type Foo { bar: Bar } type Bar { x: Int y: Int z(n: Int): Int }";
    let find = Finder::new(sdl).reader(ByResponseKey { is_readable: true });
    for (data, selections, expected) in [
        (
            json!({ "bar": { "x": 1, "y": 2 }, "a": { "x": 1 }, "b": { "y": 2 } }),
            "Foo.a:bar[Bar.x] Foo.b:bar[Bar.y]",
            "Foo.a:bar[Bar.x] Foo.b:bar[Bar.y]",
        ),
        // The value for `a` was not asked for `z(n: 2)`, and not for the alias `q`.
        (
            json!({ "bar": { "y": 1, "z": 2 }, "a": { "y": 1, "z": 99 }, "b": { "z": 2 } }),
            "Foo.a:bar[Bar.y] Foo.b:bar[Bar.z(n=2)]",
            "Foo.a:bar[Bar.y] Foo.b:bar[Bar.z(n=2)]",
        ),
        (
            json!({ "bar": { "x": 2, "q": 2 }, "a": { "x": 1, "p": 1 }, "b": { "x": 2, "q": 2 } }),
            "Foo.a:bar[Bar.p:x] Foo.b:bar[Bar.q:x]",
            "Foo.a:bar[Bar.p:x] Foo.b:bar[Bar.q:x]",
        ),
        (json!({ "bar": { "x": 1 }, "a": { "x": 1 } }), "Foo.a:bar[Bar.x] Foo.b:bar[Bar.x]", "Foo.a:bar[Bar.x]"),
    ] {
        find.check(data, selections, expected).await;
    }
    let unreadable = Finder::new(sdl).reader(ByResponseKey { is_readable: false });
    unreadable.check(json!({ "$only": ["bar"] }), "Foo.bar[Bar.x]", "").await;
}

#[tokio::test]
async fn shared_values_are_visited_once() {
    let walks = Arc::<AtomicUsize>::default();
    let shared = Counting(object(json!({ "x": 1, "y": 2 }), "Bar"), walks.clone());
    let fields = [("bar".to_owned(), EngineValue::Object(Arc::new(shared)))];
    let foo = object(json!({}), "Foo").object_type().clone();
    let data: ObjectData = Arc::new(ResolvedEngineObjectData::new(foo, fields.into_iter().collect()));
    let find = Finder::new("type Foo { bar: Bar } type Bar { x: Int y: Int }");
    let found = find.find(Some(data), parse_tree("Foo.a:bar[Bar.x] Foo.b:bar[Bar.y]")).await;
    assert_eq!(parse_tree("Foo.a:bar[Bar.x Bar.y] Foo.b:bar[Bar.x Bar.y]"), found);
    assert_eq!(1, walks.load(Ordering::SeqCst));
}

/// A field is covered if all items of its type have it.
#[tokio::test]
async fn lists() {
    let find = Finder::new(
        "type Foo { y: Int bars: [Bar] groups: [[Bar]] items: [Item] } type Bar { id: ID! x: Int y: Int foo: Foo }
         union Item = Foo | Bar",
    );
    let (x, both) = ("Foo.bars[Bar.x]", "Foo.bars[Bar.x Bar.y]");
    for (data, selections, expected) in [
        (json!({ "bars": [] }), x, x),
        (json!({ "bars": [null] }), x, x),
        (json!({ "bars": [1] }), x, x),
        (json!({ "bars": [{ "__typename": "Other", "x": 1 }] }), x, x),
        (json!({ "bars": [{ "x": 1, "y": 2 }, { "x": 3 }] }), both, x),
        (json!({ "bars": [{ "x": 1 }, { "y": 2 }] }), both, "Foo.bars"),
        (
            json!({ "bars": [{ "foo": { "__typename": "Foo", "y": 1 } }, { "foo": { "__typename": "Foo" } }] }),
            "",
            "Foo.bars[Bar.foo]",
        ),
        (json!({ "groups": [[{ "x": 1 }], [{ "y": 2 }]] }), "", "Foo.groups"),
        (
            json!({ "items": [{ "__typename": "Foo", "y": 1 }, { "x": 2 }] }),
            "Foo.items[Foo.y Bar.x]",
            "Foo.items[Foo.y Bar.x]",
        ),
        // No item is a `Foo`, so nothing is missing for that type.
        (json!({ "items": [{}] }), "Foo.items[Foo.y Bar.x]", "Foo.items[Foo.y]"),
        (json!({ "items": [{ "y": 1 }] }), "", "Foo.items[Bar.y]"),
        (
            json!({ "bars": [{ "id": "1", "x": 1 }, { "$reference": "node" }] }),
            "Foo.bars[Bar.id Bar.x]",
            "Foo.bars[Bar.id]",
        ),
    ] {
        find.check(data, selections, expected).await;
    }
}

#[tokio::test]
async fn nested_lists_of_several_types() {
    let find = Finder::new(
        "type Foo { bars: [Bar] id: ID x: Int } type Bar { child: Item children: [Item] id: ID y: Int }
         union Item = Foo | Bar",
    );
    let foo = |fields: JsonValue| {
        let mut fields = map(fields);
        fields.insert("__typename".into(), json!("Foo"));
        json!({ "child": fields })
    };
    let (a, b) = (foo(json!({ "id": "a", "x": 1 })), json!({ "child": { "id": "b", "y": 2 } }));
    for (bars, selections, expected) in [
        (json!([a, b]), "", "Foo.bars[Bar.child[Foo.id Foo.x Bar.id Bar.y]]"),
        (json!([a, b, foo(json!({ "id": "a" }))]), "", "Foo.bars[Bar.child[Foo.id Bar.id Bar.y]]"),
        (json!([a, b, foo(json!({}))]), "", "Foo.bars[Bar.child[Bar.id Bar.y]]"),
        (
            json!([{ "children": null }, { "children": [] },
            { "children": [{ "__typename": "Foo", "x": 1 }, { "y": 2 }] }]),
            "Foo.bars[Bar.children[Foo.x]]",
            "Foo.bars[Bar.children[Foo.x Bar.y]]",
        ),
        // A reference is not resolved for this. It only limits its own type.
        (
            json!([a, foo(json!({ "$reference": "field" })), b]),
            "Foo.bars[Bar.child[Foo.x Bar.y]]",
            "Foo.bars[Bar.child[Bar.id Bar.y]]",
        ),
    ] {
        let mut reversed = bars.clone();
        reversed.as_array_mut().unwrap().reverse();
        for bars in [bars, reversed] {
            find.check(json!({ "bars": bars }), selections, expected).await;
        }
    }
}

#[tokio::test]
async fn random_nested_lists() {
    let find = Finder::new(
        "type Foo { bars: [Bar] id: ID x: Int } type Bar { children: [[Item]] id: ID y: Int } union Item = Foo | Bar",
    );
    let mut state = 1171328_u64;
    let mut random = move |limit: u64| {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (state >> 33) % limit
    };
    for _ in 0..200 {
        // For each type, the fields that all of its objects have.
        let mut common: [Option<Vec<&str>>; 2] = [None, None];
        let mut parents: Vec<JsonValue> = Vec::new();
        for _ in 0..1 + random(7) {
            if random(4) == 0 {
                parents.push(json!({ "children": null }));
                continue;
            }
            let mut children = Vec::new();
            for _ in 0..random(4) {
                let mut items = Vec::new();
                for _ in 0..random(4) {
                    if random(4) == 0 {
                        items.push(json!(null));
                        continue;
                    }
                    let index = random(2) as usize;
                    let (type_name, own) = [("Foo", "x"), ("Bar", "y")][index];
                    let names: Vec<_> = ["id", own].into_iter().filter(|_| random(2) == 0).collect();
                    let mut item = map(json!({ "__typename": type_name }));
                    item.extend(names.iter().map(|name| ((*name).to_owned(), json!(null))));
                    items.push(item.into());
                    match &mut common[index] {
                        Some(common) => common.retain(|name| names.contains(name)),
                        first => *first = Some(names),
                    }
                }
                children.push(JsonValue::from(items));
            }
            parents.push(json!({ "children": children }));
        }
        let fields = ["Foo", "Bar"].into_iter().zip(&common);
        let fields = fields.flat_map(|(ty, names)| names.iter().flatten().map(move |name| format!("{ty}.{name}")));
        let expected = format!("Foo.bars[Bar.children[{}]]", fields.collect::<Vec<_>>().join(" "));
        find.check(json!({ "bars": parents.clone() }), "", &expected).await;
        parents.reverse();
        find.check(json!({ "bars": parents }), "", &expected).await;
    }
}

#[tokio::test]
async fn references() {
    let find = Finder::new("type Foo { id: ID! y: Int bar: Bar } type Bar { id: ID! y: Int }");
    let node = json!({ "$reference": "node" });
    for (data, selections, expected) in [
        (node.clone(), "", "Foo.id"),
        (node.clone(), "Foo.id Foo.y", "Foo.id"),
        (node.clone(), "Foo.a:id", "Foo.a:id"),
        (json!({ "bar": node }), "Foo.bar[Bar.id Bar.y]", "Foo.bar[Bar.id]"),
        (json!({ "bar": { "$reference": "field" } }), "", "Foo.bar"),
        (json!({ "bar": { "$reference": "field" } }), "Foo.bar[Bar.y]", "Foo.bar"),
        (json!({ "__typename": "Other", "$reference": "node" }), "", ""),
    ] {
        find.check(data, selections, expected).await;
    }
    Finder::new("type Foo { y: Int }").check(node.clone(), "", "").await;
    // The ID of the node that is being resolved is not a part of the result.
    let filter = OutputFilter::for_node(Arc::new(|_, _| false));
    let find = Finder { filter, ..find };
    find.check(node.clone(), "Foo.id", "").await;
    find.check(json!({ "id": "1", "bar": node }), "Foo.bar[Bar.id Bar.y]", "Foo.bar[Bar.id]").await;
}

/// Everywhere here, `x` has a resolver.
#[tokio::test]
async fn resolution_policies() {
    let sdl = "type Foo { x: Int bar: Bar bars: [Bar] } type Bar { x: Int child: Bar children: [Bar] }";
    let find = |policy| Finder::new(sdl).resolvers(&["x"]).reader(Policies).policy(policy);
    let independent = json!({ "$only": null });
    let data = json!({ "x": 1, "bar": independent });
    find(ParentManaged).check(data, "", "Foo.x Foo.bar").await;

    let managed = |fields: JsonValue| {
        let mut fields = map(fields);
        fields.insert("$policy".into(), json!("managed"));
        fields
    };
    let nulls = "Foo.bar[Bar.child[Bar.x] Bar.children[Bar.x]]";
    for (data, selections, expected) in [
        // What is below such an object is the same.
        (
            json!({ "bars": [managed(json!({ "x": 1, "child": { "x": 2 } })), null] }),
            "",
            "Foo.bars[Bar.x Bar.child[Bar.x]]",
        ),
        (json!({ "bar": managed(json!({ "x": 1, "child": independent })) }), "", "Foo.bar[Bar.x Bar.child]"),
        (json!({ "bar": managed(json!({ "child": null, "children": [] })) }), nulls, nulls),
        (json!({ "bars": [managed(json!({ "x": 1 })), { "x": 2 }] }), "", "Foo.bars"),
    ] {
        find(Standard).check(data, selections, expected).await;
    }
    // A standard object limits the others of its type.
    let data = json!({ "bars": [{ "child": { "y": 1 } }, { "child": independent }] });
    let sdl = "type Foo { bars: [Bar] } type Bar { child: Bar y: Int }";
    Finder::new(sdl).reader(Policies).policy(ParentManaged).check(data, "", "Foo.bars[Bar.child]").await;
}
