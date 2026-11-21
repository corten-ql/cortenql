// Ported from SelectiveNodeExecutionContract.kt: what is specific to nodes.
use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};

use serde_json::{json, Value as JsonValue};
use vd_engine_api::engine_value::EngineValue;
use vd_engine_api::execution_attribution::AttributionType;
use vd_engine_api::viaduct_resolver_instrumentation::{
    InstrumentExecuteResolverParameters, InstrumentationState, ResolverFunction, ViaductResolverInstrumentation,
};
use vd_service_api::global_id_codec::GlobalIDCodec;
use vd_service_api::global_id_codec_default::GlobalIDCodecDefault;

use super::harness::*;
use super::selective_helpers::*;

/// `Foo` nodes with those of the fields that are selected.
fn giving(fields: JsonValue) -> NodeResolver {
    selective_node("Foo", move |_, selections| Ok(pick(selections, "Foo", fields.clone())))
}
/// `Foo` nodes with fields that depend on the ID, which is a number.
fn by_id(fields: impl Fn(i64) -> JsonValue + Send + Sync + 'static) -> NodeResolver {
    selective_node("Foo", move |id, selections| Ok(pick(selections, "Foo", fields(id.parse().unwrap()))))
}
fn refer_all(ids: &'static [&'static str]) -> Resolver {
    Resolver::new(move |call| async move { Ok(ids.iter().map(|id| call.node("Foo", id)).collect::<Vec<_>>()) })
}

const FOO: &str = "extend type Query { foo: Foo } type Foo implements Node { id: ID!, x: Int, y: Int }";

#[tokio::test]
async fn lists_of_nodes() {
    let sdl = "extend type Query { foos: [Foo] } type Foo implements Node { id: ID!, x: Int, y: Int }";
    let engine = module(sdl)
        .field("Query.foos", refer_all(&["1", "2"]))
        .node("Foo", by_id(|id| json!({ "x": id * 2 })))
        .field("Foo.y", times("Foo", "x", 3))
        .engine();
    engine.assert_data("{ foos { y } }", json!({ "foos": [{ "y": 6 }, { "y": 12 }] })).await;

    let foos = Resolver::new(|call| async move {
        let list = |ids: [&str; 2]| EngineValue::from(ids.map(|id| call.node("Foo", id)).to_vec());
        Ok(vec![list(["1", "2"]), list(["3", "4"])])
    });
    let engine = module(&sdl.replace("[Foo]", "[[Foo]]"))
        .field("Query.foos", foos)
        .node("Foo", by_id(|id| json!({ "x": id * 2 })))
        .field("Foo.y", times("Foo", "x", 3))
        .engine();
    let expected = json!({ "foos": [[{ "y": 6 }, { "y": 12 }], [{ "y": 18 }, { "y": 24 }]] });
    engine.assert_data("{ foos { y } }", expected).await;
}

#[tokio::test]
async fn one_node_is_read_in_two_places() {
    let x = Resolver::new(|call| async move {
        Ok(json!(child(&call.object, "barA")?.int("x")? * child(&call.object, "barB")?.int("y")?))
    });
    let bar = |_: &str, selections: &Selections| Ok(pick(selections, "Bar", json!({ "x": 2, "y": 3 })));
    let sdl = "extend type Query { foo: Foo }
        type Foo { barA: Bar, barB: Bar, x: Int }
        type Bar implements Node { id: ID!, x: Int, y: Int }";
    let engine = module(sdl)
        .object("Query.foo", json!({}))
        .field("Foo.barA", refer("Bar", "bar"))
        .field("Foo.barB", refer("Bar", "bar"))
        .field("Foo.x", x.object(required("Foo", "barA { x } barB { y }")))
        .node("Bar", selective_node("Bar", bar))
        .without_builtin_resolvers()
        .engine();
    engine.assert_data("{ foo { x } }", json!({ "foo": { "x": 6 } })).await;

    // The same for lists.
    let bars = || {
        Resolver::new(|call| async move { Ok(["1", "2"].map(|id| call.node("Bar", id)).to_vec()) })
    };
    let product = |list: EngineValue, field: &str| -> Outcome<i64> {
        let EngineValue::List(items) = list else { panic!("{list:?}") };
        items.iter().try_fold(1, |product, item| match item {
            EngineValue::Object(item) => Ok(product * sync(item).unwrap().int(field)?),
            other => panic!("{other:?}"),
        })
    };
    let x = Resolver::new(move |call| async move {
        Ok(json!(product(call.object.get("barsA")?, "x")? * product(call.object.get("barsB")?, "y")?))
    });
    let bar = |id: &str, selections: &Selections| {
        let fields = if id == "1" { json!({ "x": 2, "y": 5 }) } else { json!({ "x": 3, "y": 7 }) };
        Ok(pick(selections, "Bar", fields))
    };
    let sdl = "extend type Query { foo: Foo }
        type Foo { barsA: [Bar], barsB: [Bar], x: Int }
        type Bar implements Node { id: ID!, x: Int, y: Int }";
    let engine = module(sdl)
        .object("Query.foo", json!({}))
        .field("Foo.barsA", bars())
        .field("Foo.barsB", bars())
        .field("Foo.x", x.object(required("Foo", "barsA { x } barsB { y }")))
        .node("Bar", selective_node("Bar", bar))
        .engine();
    engine.assert_data("{ foo { x } }", json!({ "foo": { "x": 210 } })).await;
}

#[tokio::test]
async fn cache_distinguishes_nested_selections() {
    let seen = Arc::new(Mutex::new(BTreeSet::new()));
    let log = seen.clone();
    let foo = NodeResolver::batch(|selectors, context| async move {
        each(selectors, |selector| {
            let foo = object(context.full_schema(), "Foo", json!({}));
            if !selector.selections.contains_field("Foo", "bar")? {
                return Ok(foo as _);
            }
            let mut data = vd_engine_api::resolved_engine_object_data::EngineObjectDataBuilder::from(
                context.full_schema().schema().get_object("Foo").unwrap().clone(),
            );
            data.put("bar", node_reference(&context, "Bar", "bar"));
            Ok(data.build() as _)
        })
    });
    let bar = NodeResolver::batch(move |selectors, context| {
        for selector in &selectors {
            let nested = selector.selections.selection_set_for_field("Bar", "nested").unwrap().selections();
            log.lock().unwrap().insert(nested.into_iter().map(|field| field.field_name).collect::<Vec<_>>());
        }
        std::future::ready(each(selectors, |selector| {
            let fields = pick(&selector.selections, "Bar", json!({ "nested": { "x": 1, "y": 2 } }));
            Ok(object(context.full_schema(), "Bar", fields) as _)
        }))
    });
    let sdl = "extend type Query { foo: Foo, bar: Bar }
        type Foo implements Node { id: ID!, bar: Bar }
        type Bar implements Node { id: ID!, nested: Nested }
        type Nested { x: Int, y: Int }";
    let engine = module(sdl)
        .field("Query.foo", refer("Foo", "foo"))
        .field("Query.bar", refer("Bar", "bar"))
        .node("Foo", foo.selective())
        .node("Bar", bar.selective())
        .engine();
    let expected = json!({ "bar": { "nested": { "x": 1 } }, "foo": { "bar": { "nested": { "y": 2 } } } });
    engine.assert_data("{ bar { nested { x } } foo { bar { nested { y } } } }", expected).await;
    assert_eq!(BTreeSet::from([vec!["x".to_owned()], vec!["y".to_owned()]]), *seen.lock().unwrap());
}

/// Nodes that refer to other nodes in `field`. The IDs are numbers, and `next` gives the next one.
fn linked(
    field: &'static str,
    next: impl Fn(&str) -> String + Send + Sync + 'static,
    fields: impl Fn(&str, &Selections) -> Outcome<JsonValue> + Send + Sync + 'static,
) -> NodeResolver {
    NodeResolver::new(move |selector, context| {
        let resolve = || {
            let object_type = context.full_schema().schema().get_object("Foo").unwrap().clone();
            let mut data = vd_engine_api::resolved_engine_object_data::EngineObjectDataBuilder::from(object_type);
            if selector.selections.contains_field("Foo", field)? {
                data.put(field, node_reference(&context, "Foo", &next(&selector.id)));
            }
            for (name, value) in map(fields(&selector.id, &selector.selections)?) {
                data.put(name, value);
            }
            Ok(data.build())
        };
        std::future::ready(resolve())
    })
    .selective()
}
fn successor(id: &str) -> String {
    (id.parse::<i64>().unwrap() + 1).to_string()
}

#[tokio::test]
async fn nodes_below_nodes() {
    // The ID comes from the reference, so the cached node covers it.
    let calls = Count::default();
    let count = calls.clone();
    let itself = linked(
        "self",
        |id| id.to_owned(),
        move |_, _| {
            count.next();
            Ok(json!({}))
        },
    );
    let sdl = "extend type Query { foo: Foo } type Foo implements Node { id: ID!, self: Foo }";
    let engine = module(sdl).field("Query.foo", refer("Foo", "foo")).node("Foo", itself).engine();
    engine.assert_data("{ foo { self { id } } }", json!({ "foo": { "self": { "id": "foo" } } })).await;
    assert_eq!(1, calls.get());

    let sdl = "extend type Query { foo: Foo }
        type Foo implements Node { id: ID!, x: Int, y: Int, next: Foo }";
    let y_of_third = || {
        Resolver::new(|call| async move {
            Ok(json!(child(&child(&call.object, "next")?, "next")?.int("y")?))
        })
        .object(required("Foo", "next { next { y } }"))
    };
    let numbered = linked("next", successor, |id, selections| {
        Ok(pick(selections, "Foo", json!({ "y": id.parse::<i64>().unwrap() })))
    });
    let engine =
        module(sdl).field("Query.foo", refer("Foo", "1")).field("Foo.x", y_of_third()).node("Foo", numbered).engine();
    engine.assert_data("{ foo { x } }", json!({ "foo": { "x": 3 } })).await;

    let failing = linked("next", successor, |id, selections| match id {
        "3" if selections.contains_field("Foo", "y")? => Err(failure("terminal node failed")),
        _ => Ok(json!({})),
    });
    let engine =
        module(sdl).field("Query.foo", refer("Foo", "1")).field("Foo.x", y_of_third()).node("Foo", failing).engine();
    let expected = json!({ "foo": { "x": null } });
    assert_fails(&engine, "{ foo { x } }", expected, "/foo/x", "terminal node failed").await;

    // The deeper one of overlapping selections is kept.
    let selections = "next { next { __typename } } next { next { next { __typename } } }";
    let x = Resolver::new(|call| async move {
        let third = child(&child(&call.object, "next")?, "next")?;
        assert_eq!("Foo", child(&third, "next")?.text("__typename")?);
        Ok(json!(1))
    });
    let engine = module(sdl)
        .field("Query.foo", refer("Foo", "1"))
        .field("Foo.x", x.object(required("Foo", selections)))
        .node("Foo", linked("next", successor, |_, _| Ok(json!({}))))
        .engine();
    engine.assert_data("{ foo { x } }", json!({ "foo": { "x": 1 } })).await;
}

#[tokio::test]
async fn fragments() {
    // A fragment for another type of node.
    let sdl = "extend type Query { bar: Bar }
        type Foo implements Node { id: ID!, x: Int }
        type Bar implements Node { id: ID! }";
    let engine = module(sdl)
        .field("Query.bar", refer("Bar", "bar").selective())
        .node("Bar", selective_node("Bar", |_, _| Ok(json!({}))))
        .engine();
    let query = "{ bar { ... on Node { ...FooFields } } } fragment FooFields on Foo { x }";
    engine.assert_data(query, json!({ "bar": {} })).await;

    // A fragment that is skipped in one place only.
    let selections = "fragment Main on Query { foo { ...Frag @include(if: false) ... on Foo { ...Frag } } }
        fragment Frag on Foo { x @include(if: true) }";
    let x = Resolver::new(|call| async move {
        child(&call.object, "foo")?.int("x")?;
        Ok(json!(1))
    });
    let engine = module("extend type Query { foo: Foo, x: Int } type Foo implements Node { id: ID!, x: Int }")
        .field("Query.foo", refer("Foo", "foo"))
        .field("Query.x", x.object(required("Query", selections)))
        .node("Foo", giving(json!({ "x": 2 })))
        .engine();
    engine.assert_data("{ x }", json!({ "x": 1 })).await;
}

#[tokio::test]
async fn skipped_selections_do_not_hide_required_ones() {
    // All selections of the client are skipped.
    let calls = Count::default();
    let count = calls.clone();
    let foo = selective_node("Foo", move |_, selections| {
        if selections.contains_field("Foo", "y")? {
            count.next();
        }
        Ok(pick(selections, "Foo", json!({ "y": 2 })))
    });
    let b = Resolver::new(|call| async move { Ok(json!(child(&call.object, "foo")?.int("y")? * 5)) });
    let sdl = "extend type Query { a: Int, b: Int, foo: Foo }
        type Foo implements Node { id: ID!, x: Int, y: Int, z: Int }";
    let engine = module(sdl)
        .field("Query.foo", refer("Foo", "foo"))
        .field("Query.b", b.object(required("Query", "foo { y }")))
        .node("Foo", foo)
        .engine();
    engine.assert_data("{ b foo { aliasedX: x @skip(if: true) } }", json!({ "b": 10, "foo": {} })).await;
    assert!(calls.get() > 0);

    // The skipped field needs a resolver that requires the same node.
    let a = Resolver::new(|call| async move { Ok(json!(child(&call.object, "foo")?.int("x")? * 3)) });
    let y = Resolver::new(|call| async move { Ok(json!(call.query.int("a")? * 5)) });
    let engine = module(sdl)
        .field("Query.foo", refer("Foo", "foo"))
        .field("Query.a", a.object(required("Query", "foo { x }")))
        .field("Foo.y", y.query(required("Query", "a")))
        .node("Foo", giving(json!({ "x": 2, "y": 3 })))
        .engine();
    let query = "query ($skip: Boolean! = true) { foo { x @skip(if: $skip) y @skip(if: $skip) } a }";
    engine.assert_data(query, json!({ "foo": {}, "a": 6 })).await;

    let b = Resolver::new(|call| async move {
        call.object.get("foo")?;
        Ok(json!(2))
    });
    let x = Resolver::new(|call| async move { Ok(json!(child(&call.query, "foo")?.int("y")? * 5)) });
    let engine = module(sdl)
        .field("Query.foo", refer("Foo", "foo"))
        .field("Query.b", b.object(required("Query", "foo { x y }")))
        .field("Foo.x", x.query(required("Query", "foo { y }")))
        .node("Foo", giving(json!({ "y": 3 })))
        .engine();
    let query = "query ($skip: Boolean! = true) { b @skip(if: $skip) foo { x } }";
    engine.assert_data(query, json!({ "foo": { "x": 15 } })).await;

    // Through a skipped fragment in the selections of another resolver.
    let b = Resolver::new(|call| async move {
        let foo = child(&call.object, "foo")?;
        Ok(json!(foo.int("y")? * foo.int("x")?))
    });
    let x = Resolver::new(|call| async move { Ok(json!(child(&call.query, "foo")?.int("z")? * 5)) });
    let y = Resolver::new(|call| async move {
        child(&call.query, "foo")?;
        Ok(json!(2))
    });
    let skipped = "fragment Main on Query { foo { ...Frag @skip(if: true) } } fragment Frag on Foo { z }";
    let engine = module(sdl)
        .field("Query.foo", refer("Foo", "foo"))
        .field("Query.b", b.object(required("Query", "foo { y x }")))
        .field("Foo.x", x.query(required("Query", "foo { z }")))
        .field("Foo.z", times("Foo", "y", 3))
        .field("Foo.y", y.query(required("Query", skipped)))
        .node("Foo", giving(json!({})))
        .engine();
    engine.assert_data("{ b }", json!({ "b": 60 })).await;
}

/// Counts the node resolvers that run.
struct CountNodes(Count);
impl ViaductResolverInstrumentation for CountNodes {
    fn instrument_resolver_execution<'a>(
        &'a self,
        resolver: ResolverFunction<'a>,
        parameters: &'a InstrumentExecuteResolverParameters,
        _state: Option<&'a Arc<dyn InstrumentationState>>,
    ) -> ResolverFunction<'a> {
        if parameters.resolver_metadata.name == "Node:Foo" {
            self.0.next();
        }
        resolver
    }
}

#[tokio::test]
async fn a_node_is_resolved_once() {
    let (calls, instrumented) = (Count::default(), Count::default());
    let (count, instrumentation) = (calls.clone(), CountNodes(instrumented.clone()));
    let foo = selective_node("Foo", move |_, _| {
        count.next();
        Ok(json!({ "x": 1 }))
    });
    let engine = module(FOO)
        .field("Query.foo", refer("Foo", "foo"))
        .node("Foo", foo)
        .config(|config| config.resolver_instrumentation = Arc::new(instrumentation))
        .engine();
    engine.assert_data("{ foo { x } }", json!({ "foo": { "x": 1 } })).await;
    assert_eq!((1, 1), (calls.get(), instrumented.get()));

    // With the selections of all occurrences.
    let seen = Arc::new(Mutex::new(vec![]));
    let log = seen.clone();
    let foo = selective_node("Foo", move |_, selections| {
        let names: BTreeSet<_> = selections.selections().into_iter().map(|field| field.field_name).collect();
        log.lock().unwrap().push(names);
        Ok(pick(selections, "Foo", json!({ "x": 1, "y": 2 })))
    });
    let engine = module(FOO).field("Query.foo", refer("Foo", "foo")).node("Foo", foo).engine();
    engine.assert_data("{ foo { x } foo { y } }", json!({ "foo": { "x": 1, "y": 2 } })).await;
    assert_eq!(vec![BTreeSet::from(["x".to_owned(), "y".to_owned()])], *seen.lock().unwrap());

    // What is returned without being selected is used.
    let calls = Count::default();
    let count = calls.clone();
    let foo = selective_node("Foo", move |_, _| Ok(json!({ "y": if count.next() == 0 { -1 } else { 1 } })));
    let engine = module(FOO)
        .field("Query.foo", refer("Foo", "foo"))
        .field("Foo.x", times("Foo", "y", 2))
        .node("Foo", foo)
        .engine();
    engine.assert_data("{ foo { x } }", json!({ "foo": { "x": -2 } })).await;
    assert_eq!(1, calls.get());

    let calls = Count::default();
    let count = calls.clone();
    let foo = selective_node("Foo", move |_, selections| {
        count.next();
        let mut fields = pick(selections, "Foo", json!({ "z": 1 }));
        fields["bar"] = json!({ "y": 2 });
        Ok(fields)
    });
    let x = Resolver::new(|call| async move { Ok(json!(child(&call.object, "bar")?.int("y")? * 3)) });
    let sdl = "extend type Query { foo: Foo }
        type Foo implements Node { id: ID!, x: Int, z: Int, bar: Bar }
        type Bar { y: Int }";
    let engine = module(sdl)
        .field("Query.foo", refer("Foo", "foo"))
        .field("Foo.x", x.object(required("Foo", "bar { y }")))
        .node("Foo", foo)
        .engine();
    engine.assert_data("{ foo { x z } }", json!({ "foo": { "x": 6, "z": 1 } })).await;
    assert_eq!(1, calls.get());
}

#[tokio::test]
async fn fields_with_resolvers_do_not_come_from_the_node() {
    let foo = selective_node("Foo", |_, _| Ok(json!({ "x": 2, "y": 1 })));
    let engine =
        module(FOO).field("Query.foo", refer("Foo", "foo")).value("Foo.x", json!(3)).node("Foo", foo).engine();
    engine.assert_data("{ foo { x y } }", json!({ "foo": { "x": 3, "y": 1 } })).await;
}

/// The node resolver leaves the ID out, but it is known from the reference.
#[tokio::test]
async fn id_of_a_node_is_known() {
    let y = Resolver::new(|call| async move { Ok(json!(format!("y of {}", call.object.text("id")?))) });
    let engine = module("extend type Query { foo: Foo } type Foo implements Node { id: ID!, x: Int, y: String }")
        .field("Query.foo", refer("Foo", "foo"))
        .field("Foo.y", y.object(required("Foo", "id")))
        .node("Foo", selective_node("Foo", |_, _| Ok(json!({ "x": 2 }))))
        .engine();
    let expected = json!({ "foo": { "x": 2, "id": "foo", "y": "y of foo" } });
    engine.assert_data("{ foo { x id y } }", expected).await;
}

#[tokio::test]
async fn builtin_node_fields() {
    let id = |type_name| GlobalIDCodec::serialize(&GlobalIDCodecDefault, type_name, "id");
    let (foo, bar) = (id("Foo"), id("Bar"));
    let giving_x = |type_name: &'static str, x: i64| {
        selective_node(type_name, move |_, selections| Ok(pick(selections, type_name, json!({ "x": x }))))
    };
    let sdl = "type Foo implements Node { id: ID!, x: Int, y: Int }
        type Bar implements Node { id: ID!, x: Int, y: Int }";
    let engine = module(sdl)
        .node("Foo", giving_x("Foo", 2))
        .node("Bar", giving_x("Bar", 3))
        .field("Foo.y", times("Foo", "x", 5))
        .field("Bar.y", times("Bar", "x", 7))
        .engine();
    let query = format!(
        r#"{{ node(id: "{foo}") {{ __typename ... on Foo {{ y }} }}
            nodes(ids: ["{foo}", "{bar}"]) {{ __typename ... on Foo {{ y }} ... on Bar {{ y }} }} }}"#
    );
    let expected = json!({
        "node": { "__typename": "Foo", "y": 10 },
        "nodes": [{ "__typename": "Foo", "y": 10 }, { "__typename": "Bar", "y": 21 }],
    });
    engine.assert_data(&query, expected).await;

    let checker = Checker::new(|_, data| data["fields"].int("x").map(|x| assert_eq!(2, x)));
    let engine = module("type Foo implements Node { id: ID!, x: Int }")
        .node("Foo", giving_x("Foo", 2))
        .type_checker("Foo", checker.requiring("fields", required("Foo", "x")))
        .engine();
    let query = format!(r#"{{ node(id: "{foo}") {{ __typename }} }}"#);
    engine.assert_data(&query, json!({ "node": { "__typename": "Foo" } })).await;
}

#[tokio::test]
async fn selective_field_gives_a_selective_node() {
    let engine = module(FOO)
        .field("Query.foo", refer("Foo", "1").selective())
        .node("Foo", giving(json!({ "x": 2 })))
        .field("Foo.y", times("Foo", "x", 3))
        .engine();
    engine.assert_data("{ foo { y } }", json!({ "foo": { "y": 6 } })).await;
}

#[tokio::test]
async fn type_checkers_of_nodes_in_lists() {
    let checks = Count::default();
    let count = checks.clone();
    let checker = Checker::new(move |_, data| {
        count.next();
        assert_eq!(data["fields"].int("x")?, data["fields"].int("checked")?);
        Ok(())
    });
    let engine = module("extend type Query { foos: [Foo] } type Foo implements Node { id: ID!, x: Int }")
        .field("Query.foos", refer_all(&["1", "2"]))
        .type_checker("Foo", checker.requiring("fields", required("Foo", "x, checked: x")))
        .node("Foo", by_id(|id| json!({ "x": id })))
        .engine();
    engine.assert_data("{ foos { x } }", json!({ "foos": [{ "x": 1 }, { "x": 2 }] })).await;
    assert_eq!(2, checks.get());
}

/// Two fields give the same reference. The second one needs other fields of the node.
#[tokio::test]
async fn one_reference_is_used_twice() {
    let reference = Arc::new(Mutex::new(None));
    let (keep, kept) = (reference.clone(), reference.clone());
    let foo1 = Resolver::new(move |call| {
        let node = call.node("Foo", "foo");
        *keep.lock().unwrap() = Some(node.clone());
        async move { Ok(node) }
    });
    let foo2 = Resolver::new(move |call| {
        let node = kept.lock().unwrap().clone().unwrap();
        async move {
            assert_eq!(3, child(&call.object, "foo1")?.int("y")?);
            Ok(node)
        }
    });
    let x = Resolver::new(|call| async move { Ok(json!(child(&call.object, "foo2")?.int("x")?)) });
    let sdl = "extend type Query { x: Int, foo2: Foo, foo1: Foo }
        type Foo implements Node { id: ID!, x: Int!, y: Int! }";
    let engine = module(sdl)
        .field("Query.foo1", foo1)
        .field("Query.foo2", foo2.object(required("Query", "foo1 { y }")))
        .field("Query.x", x.object(required("Query", "foo2 { x }")))
        .node("Foo", giving(json!({ "x": 2, "y": 3 })))
        .engine();
    engine.assert_data("{ x }", json!({ "x": 2 })).await;
}

#[tokio::test]
async fn first_result_with_a_field_counts() {
    let calls = Count::default();
    let is_read = Arc::new(tokio::sync::Notify::new());
    let wait = is_read.clone();
    let foo = NodeResolver::new(move |_, context| {
        let (number, wait) = (calls.next(), wait.clone());
        async move {
            let fields = match number {
                0 => json!({}),
                1 => json!({ "z": 2, "w": 3 }),
                _ => {
                    wait.notified().await;
                    json!({ "z": 4, "w": 5 })
                }
            };
            Ok(object(context.full_schema(), "Foo", fields))
        }
    });
    let reading = |field: &'static str, factor: i64| {
        let is_read = is_read.clone();
        Resolver::new(move |call| {
            let value = call.object.int(field);
            is_read.notify_one();
            async move { Ok(json!(value? * factor)) }
        })
        .object(required("Foo", field))
    };
    let sdl = "extend type Query { foo: Foo } type Foo implements Node { id: ID!, x: Int, y: Int, z: Int, w: Int }";
    let engine = module(sdl)
        .field("Query.foo", refer("Foo", "foo"))
        .field("Foo.x", reading("z", 5))
        .field("Foo.y", reading("w", 7))
        .node("Foo", foo.selective())
        .engine();
    engine.assert_data("{ foo { x y } }", json!({ "foo": { "x": 10, "y": 21 } })).await;
}

/// The node resolver runs again for `z` and gives an object of another type.
#[tokio::test]
async fn node_of_another_type() {
    let foo = selective_node("Foo", |_, selections| {
        let has_z = selections.contains_field("Foo", "z")?;
        Ok(if has_z { json!({ "__typename": "Bar", "z": 2 }) } else { json!({ "x": 1 }) })
    });
    let sdl = "extend type Query { foo: Foo }
        type Foo implements Node { id: ID!, x: Int, y: Int, z: Int }
        type Bar { z: Int }";
    let engine = module(sdl)
        .field("Query.foo", refer("Foo", "foo"))
        .field("Foo.y", times("Foo", "z", 3))
        .node("Foo", foo)
        .engine();
    let expected = json!({ "foo": { "x": 1, "y": null } });
    let message = "expected object of type `Foo`, found `Bar`";
    assert_fails(&engine, "{ foo { x y } }", expected, "/foo/y", message).await;
}

#[tokio::test]
async fn instrumentation() {
    let recording = Arc::new(Recording::default());
    let instrumentation = recording.clone();
    let engine = module(FOO)
        .field("Query.foo", refer("Foo", "foo"))
        .field("Foo.x", times("Foo", "y", 2))
        .node("Foo", giving(json!({ "y": 1 })))
        .config(|config| config.instrumentation = instrumentation)
        .engine();
    engine.assert_data("query FetchFoo { foo { x } }", json!({ "foo": { "x": 2 } })).await;
    let nodes = recording.nodes("Foo");
    assert_eq!(vec![None, None], nodes.iter().map(|node| node.failure()).collect::<Vec<_>>());
    let required_by = |index: usize| nodes[index].subject.required_by.as_ref().unwrap().attribution_type();
    let types = [required_by(0), required_by(1)];
    assert!(types.contains(&Some(AttributionType::Operation)), "{types:?}");
    assert!(types.contains(&Some(AttributionType::Resolver)), "{types:?}");

    // The reference is the source of the fields.
    let recording = Arc::new(Recording::default());
    let returned = Arc::new(Mutex::new(None));
    let (instrumentation, keep) = (recording.clone(), returned.clone());
    let foo = Resolver::new(move |call| {
        let node = call.node("Foo", "foo");
        *keep.lock().unwrap() = Some(node.clone());
        async move { Ok(node) }
    });
    let engine = module(FOO)
        .field("Query.foo", foo)
        .node("Foo", giving(json!({ "x": 2 })))
        .config(|config| config.instrumentation = instrumentation)
        .engine();
    engine.assert_data("{ foo { x } }", json!({ "foo": { "x": 2 } })).await;
    let x = recording.fields("/foo/x");
    assert_eq!(1, x.len());
    let returned = returned.lock().unwrap().take();
    let (EngineValue::NodeReference(source), Some(EngineValue::NodeReference(returned))) =
        (&x[0].subject.1, returned)
    else {
        panic!("not references: {:?}", x[0].subject.1);
    };
    assert!(std::ptr::addr_eq(Arc::as_ptr(source), Arc::as_ptr(&returned)));
}

#[tokio::test]
async fn failure_of_a_batch_is_the_failure_of_each_node() {
    let batches = Arc::new(Mutex::new(vec![]));
    let log = batches.clone();
    let foo = NodeResolver::batch(move |selectors, context| {
        let mut ids: Vec<_> = selectors.iter().map(|selector| selector.id.clone()).collect();
        ids.sort();
        log.lock().unwrap().push(ids);
        if selectors.iter().any(|selector| selector.id.starts_with("nested-")) {
            return std::future::ready(Err(failure("batch failed")));
        }
        std::future::ready(each(selectors, |selector| {
            let object_type = context.full_schema().schema().get_object("Foo").unwrap().clone();
            let mut data = vd_engine_api::resolved_engine_object_data::EngineObjectDataBuilder::from(object_type);
            data.put("foo", node_reference(&context, "Foo", &format!("nested-{}", selector.id)));
            Ok(data.build() as _)
        }))
    });
    let engine = module("extend type Query { a: Foo, b: Foo } type Foo implements Node { id: ID!, x: Int, foo: Foo }")
        .field("Query.a", refer("Foo", "a"))
        .field("Query.b", refer("Foo", "b"))
        .node("Foo", foo.selective())
        .engine();
    let result = engine.run("{ a { foo { x } } b { foo { x } } }").await;
    assert_eq!(json!({ "a": { "foo": null }, "b": { "foo": null } }), data(&result));
    assert_eq!(vec!["/a/foo", "/b/foo"], error_paths(&result));
    assert!(errors(&result).iter().all(|error| error.contains("batch failed")));
    let ids = |ids: [&str; 2]| ids.map(str::to_owned).to_vec();
    assert_eq!(vec![ids(["a", "b"]), ids(["nested-a", "nested-b"])], *batches.lock().unwrap());
}

#[tokio::test]
async fn node_resolver_runs_a_query() {
    let calls = Count::default();
    let count = calls.clone();
    let foo = NodeResolver::new(move |selector, context| {
        count.next();
        async move {
            let a = execute_selections(&context, "Query", "a", json!({})).await?.int("a")?;
            Ok(object(context.full_schema(), "Foo", pick(&selector.selections, "Foo", json!({ "y": a }))))
        }
    });
    let engine = module("extend type Query { a: Int, foo: Foo } type Foo implements Node { id: ID!, x: Int, y: Int }")
        .value("Query.a", json!(2))
        .field("Query.foo", refer("Foo", "foo"))
        .field("Foo.x", times("Foo", "y", 3))
        .node("Foo", foo.selective())
        .engine();
    engine.assert_data("{ foo { x } }", json!({ "foo": { "x": 6 } })).await;
    assert_eq!(2, calls.get());
}

#[tokio::test]
async fn resolvers_read_their_parent_node() {
    let y = || {
        Resolver::new(|call| async move { Ok(json!(child(&call.object, "parent")?.int("x")? + 1)) })
            .object(required("Bar", "parent { x }"))
    };
    let sdl = "extend type Query { foo(id: Int = 1): Foo, foos: [Foo] }
        type Foo implements Node { id: ID!, x: Int, bar: Bar }
        type Bar { parent: Foo @parent, y: Int }";
    let calls = Count::default();
    let count = calls.clone();
    let node = selective_node("Foo", move |id, selections| {
        count.next();
        Ok(pick(selections, "Foo", json!({ "x": id.parse::<i64>().unwrap() * 10 })))
    });
    let foo = Resolver::new(|call| async move { Ok(call.node("Foo", &call.args.int("id")?.to_string())) });
    let engine = module(sdl)
        .field("Query.foo", foo)
        .field("Query.foos", refer_all(&["1", "2"]))
        .object("Foo.bar", json!({}))
        .field("Bar.y", y())
        .node("Foo", node)
        .engine();
    engine.assert_data("{ foo { bar { y } } }", json!({ "foo": { "bar": { "y": 11 } } })).await;
    let expected = json!({ "foos": [{ "bar": { "y": 11 } }, { "bar": { "y": 21 } }] });
    engine.assert_data("{ foos { bar { y } } }", expected).await;
    let expected = json!({ "a": { "bar": { "y": 11 } }, "b": { "bar": { "y": 21 } } });
    engine.assert_data("{ a: foo(id: 1) { bar { y } } b: foo(id: 2) { bar { y } } }", expected).await;

    // What the client selected is not fetched again for the parent.
    let before = calls.get();
    engine.assert_data("{ foo { x bar { y } } }", json!({ "foo": { "x": 10, "bar": { "y": 11 } } })).await;
    assert_eq!(1, calls.get() - before);
}
