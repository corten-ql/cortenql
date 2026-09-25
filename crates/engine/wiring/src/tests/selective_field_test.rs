// Ported from SelectiveFieldExecutionContract.kt. A selective resolver returns only the fields that
// were selected, and runs again if more of them are needed.
use std::future::ready;
use std::sync::{Arc, Mutex};

use serde_json::{json, Value as JsonValue};
use tokio::sync::Notify;
use vd_engine_api::coordinate::Coordinate;
use vd_engine_api::engine_value::EngineValue;
use vd_engine_api::field_resolver_executor::FieldSelector;

use super::harness::*;
use super::selective_helpers::*;

fn selective(resolve: impl Fn(&Call) -> Outcome<EngineValue> + Send + Sync + 'static) -> Resolver {
    Resolver::new(move |call| ready(resolve(&call))).selective()
}
/// Always gives an object with these fields.
fn giving(type_name: &'static str, fields: JsonValue) -> Resolver {
    selective(move |call| Ok(call.new_object(type_name, fields.clone())))
}
fn selects(call: &Call, type_name: &str, field: &str) -> bool {
    call.selections.as_ref().unwrap().contains_field(type_name, field).unwrap()
}
/// An object with those of the fields that are selected.
fn selected(call: &Call, type_name: &str, fields: JsonValue) -> EngineValue {
    let fields = map(fields).into_iter().filter(|(name, _)| selects(call, type_name, name));
    call.new_object(type_name, JsonValue::Object(fields.collect()))
}
/// Gives an object with those of the fields that are selected.
fn giving_selected(type_name: &'static str, fields: JsonValue) -> Resolver {
    selective(move |call| Ok(selected(call, type_name, fields.clone())))
}
#[tokio::test]
async fn typename_of_a_nested_object_is_available_when_omitted() {
    let sdl = "extend type Query { foo: Foo } type Foo { bar: Bar } type Bar { x: Int }";
    let engine = module(sdl).field("Query.foo", giving("Foo", json!({ "bar": {} }))).engine();
    engine.assert_data("{ foo { bar { kind: __typename } } }", json!({ "foo": { "bar": { "kind": "Bar" } } })).await;
}

#[tokio::test]
async fn the_same_field_is_selected_twice() {
    let b = Resolver::new(|call| async move { Ok(json!(child(&call.query, "foo")?.int("x")? * 3)) });
    let engine = module("extend type Query { b: Int, foo: Foo } type Foo { x: Int }")
        .field("Query.foo", giving("Foo", json!({ "x": 2 })))
        .field("Query.b", b.query(required("Query", "foo { x }, foo { x }")))
        .engine();
    engine.assert_data("{ b }", json!({ "b": 6 })).await;
}

#[tokio::test]
async fn items_of_lists() {
    let items = |call: &Call, values: &[i64]| -> EngineValue {
        values.iter().map(|x| selected(call, "Foo", json!({ "x": x }))).collect::<Vec<_>>().into()
    };
    let engine = module("extend type Query { foo: [Foo] } type Foo { x: Int, y: Int }")
        .field("Query.foo", selective(move |call| Ok(items(call, &[2, 3]))))
        .field("Foo.y", times("Foo", "x", 5))
        .engine();
    engine.assert_data("{ foo { y } }", json!({ "foo": [{ "y": 10 }, { "y": 15 }] })).await;

    let engine = module("extend type Query { foo: [[Foo]] } type Foo { x: Int, y: Int }")
        .field("Query.foo", selective(move |call| Ok(vec![items(call, &[2, 3]), items(call, &[5, 7])].into())))
        .field("Foo.y", times("Foo", "x", 11))
        .engine();
    let expected = json!({ "foo": [[{ "y": 22 }, { "y": 33 }], [{ "y": 55 }, { "y": 77 }]] });
    engine.assert_data("{ foo { y } }", expected).await;
}

const FOO_XY: &str = "extend type Query { foo: Foo } type Foo { x: Int, y: Int }";

#[tokio::test]
async fn a_resolver_requires_a_sibling() {
    let foo = || giving_selected("Foo", json!({ "y": 2 }));
    let engine = module(FOO_XY).field("Query.foo", foo()).field("Foo.x", times("Foo", "y", 3)).engine();
    engine.assert_data("{ foo { x } }", json!({ "foo": { "x": 6 } })).await;

    // The value is found by the name of the field, not by the alias.
    let x = Resolver::new(|call| async move { Ok(json!(call.object.int("alias")? * 3)) });
    let engine =
        module(FOO_XY).field("Query.foo", foo()).field("Foo.x", x.object(required("Foo", "alias: y"))).engine();
    engine.assert_data("{ foo { x } }", json!({ "foo": { "x": 6 } })).await;
}

#[tokio::test]
async fn runs_once_for_simple_queries() {
    let calls = Count::default();
    let count = calls.clone();
    let foo = selective(move |call| {
        count.next();
        Ok(call.new_object("Foo", json!({})))
    });
    let engine = module("extend type Query { foo: Foo } type Foo { x: Int }").field("Query.foo", foo).engine();
    engine.assert_data("{ foo { __typename } }", json!({ "foo": { "__typename": "Foo" } })).await;
    assert_eq!(1, calls.get());
}

#[tokio::test]
async fn selectivity_provider() {
    let reading = |field: &'static str, expected: &'static str, result: &'static str| {
        Resolver::new(move |call| async move {
            assert_eq!(expected, call.object.text(field)?);
            Ok(json!(result))
        })
        .object(required("Foo", field))
    };
    let foo = Resolver::new(|call| ready(Ok(selected(&call, "Foo", json!({ "z": "z-value", "w": "w-value" })))));
    let engine = module("extend type Query { foo: Foo } type Foo { x: String, y: String, z: String, w: String }")
        .field("Query.foo", foo)
        .field("Foo.x", reading("z", "z-value", "x-value"))
        .field("Foo.y", reading("w", "w-value", "y-value"))
        .config(|config| {
            config.mat.field_selectivity =
                Arc::new(|coordinate: &Coordinate| *coordinate == ("Query".into(), "foo".into()))
        })
        .engine();
    engine.assert_data("{ foo { x y } }", json!({ "foo": { "x": "x-value", "y": "y-value" } })).await;
}

#[tokio::test]
async fn skipped_spread_of_a_fragment_that_is_also_spread_elsewhere() {
    let selections = "fragment Main on Query { ...Frag @include(if: false) ... on Query { ...Frag } }
        fragment Frag on Query { __typename @include(if: true) }";
    let x = Resolver::new(|call| async move {
        call.object.text("__typename")?;
        Ok(json!(1))
    });
    let engine = module("extend type Query { x: Int }")
        .field("Query.x", x.object(required("Query", selections)).selective())
        .engine();
    engine.assert_data("{ x }", json!({ "x": 1 })).await;
}

#[tokio::test]
async fn field_whose_selections_are_all_skipped_is_still_required() {
    let selections = "fragment Main on Query { ...R ...R }
        fragment R on Query {
          foo { ... on Foo { y x } }
          foo @skip(if: false) { ... on Foo { aliasedZ: z @include(if: false) } }
          foo { ... { __typename } }
        }";
    let b = Resolver::new(|call| async move { Ok(json!(child(&call.object, "foo")?.int("y")? * 5)) });
    let engine = module("extend type Query { b: Int, foo: Foo } type Foo { x: Int, y: Int!, z: Int }")
        .field("Query.b", b.object(required("Query", selections)).selective())
        .field("Query.foo", giving_selected("Foo", json!({ "x": 1, "y": 2, "z": 3 })))
        .engine();
    engine.assert_data("{ b foo { aliasedY: y @skip(if: true) } }", json!({ "b": 10, "foo": {} })).await;
}

#[tokio::test]
async fn field_of_an_implementation_after_typename() {
    let sdl = "interface Item { x: Int }
        type Foo implements Item { x: Int, y: Int }
        type Bar implements Item { x: Int }
        extend type Query { item: Item, trigger: Int }";
    let engine = module(sdl)
        .field("Query.item", giving_selected("Foo", json!({ "y": 2 })))
        .field("Query.trigger", Resolver::value(json!(3)).object(required("Query", "item { __typename }")))
        .engine();
    let expected = json!({ "trigger": 3, "item": { "y": 2 } });
    engine.assert_data("{ trigger item { ... on Foo { y } } }", expected).await;
}

/// A `Foo` with a `Bar` in `field` that has `y` only if that is selected.
fn bar_in(call: &Call, field: &str, y: JsonValue) -> EngineValue {
    let below = call.selections.as_ref().unwrap().selection_set_for_field("Foo", field).unwrap();
    let is_selected = below.contains_field("Bar", "y").unwrap();
    let bar = |y: &JsonValue| match y {
        JsonValue::Null => JsonValue::Null,
        y if is_selected => json!({ "y": y }),
        _ => json!({}),
    };
    let value = match &y {
        JsonValue::Array(items) => items.iter().map(bar).collect(),
        y => bar(y),
    };
    call.new_object("Foo", json!({ field: value }))
}

#[tokio::test]
async fn field_below_the_selective_one_requires_a_sibling() {
    let sdl = "extend type Query { foo: Foo } type Foo { bar: Bar } type Bar { x: Int, y: Int }";
    let engine = module(sdl)
        .field("Query.foo", selective(|call| Ok(bar_in(call, "bar", json!(2)))))
        .field("Bar.x", times("Bar", "y", 3))
        .engine();
    let expected = json!({ "foo": { "bar": { "x": 6 } } });
    engine.assert_data("{ foo { bar { x } } }", expected.clone()).await;

    // The variables of the client are used for the field around it.
    let query = "query ($includeBar: Boolean!) { foo { bar @include(if: $includeBar) { x } } }";
    let result = engine.run_with(query, json!({ "includeBar": true })).await;
    assert_eq!((expected, vec![]), (data(&result), errors(&result)));
}

#[tokio::test]
async fn items_below_the_selective_field_require_a_sibling() {
    let sdl = "extend type Query { foo: Foo } type Foo { bars: [Bar] } type Bar { x: Int, y: Int }";
    let engine = module(sdl)
        .field("Query.foo", selective(|call| Ok(bar_in(call, "bars", json!([2, null, 3])))))
        .field("Bar.x", times("Bar", "y", 5))
        .engine();
    engine.assert_data("{ foo { bars { x } } }", json!({ "foo": { "bars": [{ "x": 10 }, null, { "x": 15 }] } })).await;

    // All items must have the field for it to count as returned.
    let foo = selective(|call| {
        let below = call.selections.as_ref().unwrap().selection_set_for_field("Foo", "bars")?;
        Ok(match below.contains_field("Bar", "y")? {
            true => call.new_object("Foo", json!({ "bars": [{ "y": 2 }, { "y": 3 }] })),
            false => call.new_object("Foo", json!({ "bars": [{ "y": 7 }, {}] })),
        })
    });
    let engine = module(sdl).field("Query.foo", foo).field("Bar.x", times("Bar", "y", 5)).engine();
    engine.assert_data("{ foo { bars { x } } }", json!({ "foo": { "bars": [{ "x": 10 }, { "x": 15 }] } })).await;
}

#[tokio::test]
async fn null_is_final() {
    let calls = Count::default();
    let count = calls.clone();
    let foo = selective(move |_| {
        count.next();
        Ok(EngineValue::Null)
    });
    let engine = module(FOO_XY).field("Query.foo", foo).field("Foo.x", times("Foo", "y", 3)).engine();
    engine.assert_data("{ foo { x } }", json!({ "foo": null })).await;
    assert_eq!(1, calls.get());
}

#[tokio::test]
async fn parent_fields() {
    let x_of_parent = || {
        Resolver::new(|call| async move { Ok(json!(child(&call.object, "parent")?.int("x")?)) })
            .object(required("Bar", "parent { x }"))
    };
    let sdl = "extend type Query { foo: Foo }
        type Foo { x: Int, bar: Bar, bars: [Bar!]! }
        type Bar { parent: Foo @parent, y: Int }";
    let bars = selective(|call| Ok(vec![call.new_object("Bar", json!({}))].into()));
    let engine = module(sdl)
        .object("Query.foo", json!({ "x": 2 }))
        .field("Foo.bar", giving("Bar", json!({})))
        .field("Foo.bars", bars)
        .field("Bar.y", x_of_parent())
        .engine();
    engine.assert_data("{ foo { bar { y } } }", json!({ "foo": { "bar": { "y": 2 } } })).await;
    engine.assert_data("{ foo { bars { y } } }", json!({ "foo": { "bars": [{ "y": 2 }] } })).await;

    // A selective field of the parent.
    let y = Resolver::new(|call| async move {
        Ok(json!(child(&child(&call.object, "parent")?, "baz")?.int("x")?))
    });
    let sdl = "extend type Query { foo: Foo }
        type Foo { baz: Baz, bar: Bar }
        type Baz { x: Int }
        type Bar { parent: Foo @parent, y: Int }";
    let engine = module(sdl)
        .object("Query.foo", json!({}))
        .field("Foo.baz", giving_selected("Baz", json!({ "x": 2 })))
        .object("Foo.bar", json!({}))
        .field("Bar.y", y.object(required("Bar", "parent { baz { x } }")))
        .engine();
    engine.assert_data("{ foo { bar { y } } }", json!({ "foo": { "bar": { "y": 2 } } })).await;

    // Below a selective field, but not part of its value.
    let y = Resolver::new(|call| async move { Ok(json!(child(&call.object, "parent")?.int("x")?)) });
    let sdl = "extend type Query { foo: Foo }
        type Foo { bar: Bar }
        type Bar { x: Int, baz: Baz }
        type Baz { parent: Bar @parent, y: Int }";
    let engine = module(sdl)
        .field("Query.foo", giving("Foo", json!({})))
        .object("Foo.bar", json!({ "x": 2 }))
        .object("Bar.baz", json!({}))
        .field("Baz.y", y.object(required("Baz", "parent { x }")))
        .engine();
    engine.assert_data("{ foo { bar { baz { y } } } }", json!({ "foo": { "bar": { "baz": { "y": 2 } } } })).await;
}

const FOO_X_BAR_Y: &str = "extend type Query { foo: Foo } type Foo { x: Int, bar: Bar } type Bar { y: Int }";
fn x_from_bar() -> Resolver {
    Resolver::new(|call| async move { Ok(json!(child(&call.object, "bar")?.int("y")? * 3)) })
        .object(required("Foo", "bar { y }"))
}

#[tokio::test]
async fn what_was_fetched_is_used_again() {
    let calls = Count::default();
    let count = calls.clone();
    let foo = selective(move |call| {
        count.next();
        Ok(selected(call, "Foo", json!({ "bar": { "y": 2 } })))
    });
    let engine = module(FOO_X_BAR_Y).field("Query.foo", foo).field("Foo.x", x_from_bar()).engine();
    engine.assert_data("{ foo { bar { y } x } }", json!({ "foo": { "bar": { "y": 2 }, "x": 6 } })).await;
    assert_eq!(1, calls.get());

    // Also if it was returned without being selected.
    let calls = Count::default();
    let count = calls.clone();
    let foo = selective(move |call| {
        count.next();
        Ok(call.new_object("Foo", json!({ "bar": { "y": 2 } })))
    });
    let engine = module(FOO_X_BAR_Y).field("Query.foo", foo).field("Foo.x", x_from_bar()).engine();
    engine.assert_data("{ foo { x } }", json!({ "foo": { "x": 6 } })).await;
    assert_eq!(1, calls.get());

    let first = Count::default();
    let foo = selective(move |call| {
        let y = if first.next() == 0 { 2 } else { 5 };
        Ok(call.new_object("Foo", json!({ "y": y })))
    });
    let engine = module(FOO_XY).field("Query.foo", foo).field("Foo.x", times("Foo", "y", 3)).engine();
    engine.assert_data("{ foo { x } }", json!({ "foo": { "x": 6 } })).await;
}

#[tokio::test]
async fn object_without_the_required_fields_is_fetched_again() {
    let calls = Count::default();
    let count = calls.clone();
    let foo = selective(move |call| {
        count.next();
        let bar = if selects(call, "Foo", "bar") { json!({ "y": 2 }) } else { json!({}) };
        Ok(call.new_object("Foo", json!({ "bar": bar })))
    });
    let engine = module(FOO_X_BAR_Y).field("Query.foo", foo).field("Foo.x", x_from_bar()).engine();
    engine.assert_data("{ foo { x } }", json!({ "foo": { "x": 6 } })).await;
    assert_eq!(2, calls.get());
}

#[tokio::test]
async fn recursive_selections() {
    let x = Resolver::new(|call| async move {
        call.object.get("next")?;
        Ok(json!(1))
    });
    let engine = module("extend type Query { foo: Foo } type Foo { x: Int, next: Foo }")
        .field("Query.foo", giving_selected("Foo", json!({ "next": { "next": { "next": {} } } })))
        .field(
            "Foo.x",
            x.object(required("Foo", "next { next { __typename } } next { next { next { __typename } } }")),
        )
        .engine();
    engine.assert_data("{ foo { x } }", json!({ "foo": { "x": 1 } })).await;
}

/// A branch that is skipped also has a plan, which is never executed. Nothing may wait for it.
#[tokio::test]
async fn skipped_branches() {
    // Through the query of the client, and through the skipped `foo { z }`.
    let a = Resolver::new(|call| async move { Ok(json!(child(&call.object, "foo")?.int("x")? * 3)) });
    let z = Resolver::new(|call| async move { Ok(json!(call.query.int("a")? * 5)) });
    let engine = module("extend type Query { a: Int, foo: Foo } type Foo { x: Int, z: Int }")
        .field("Query.foo", giving_selected("Foo", json!({ "x": 2, "z": 3 })))
        .field("Query.a", a.object(required("Query", "foo { x }")).selective())
        .field("Foo.z", z.query(required("Query", "a")).selective())
        .engine();
    let query = "query ($skipFoo: Boolean! = true) { a foo @skip(if: $skipFoo) { z } }";
    engine.assert_data(query, json!({ "a": 6 })).await;

    // Through the query of the client, and through the skipped `b`.
    let b = Resolver::new(|call| async move {
        call.object.get("foo")?;
        Ok(json!(2))
    });
    let x = Resolver::new(|call| async move { Ok(json!(child(&call.query, "foo")?.int("y")? * 5)) });
    let engine = module("extend type Query { b: Int, foo: Foo } type Foo { x: Int, y: Int, z: Int }")
        .field("Query.foo", giving_selected("Foo", json!({ "x": 2, "y": 3, "z": 5 })))
        .field("Query.b", b.object(required("Query", "foo { x y }")))
        .field("Foo.x", x.query(required("Query", "foo { y }")))
        .engine();
    let query = "query ($skipB: Boolean! = true) { b @skip(if: $skipB) foo { x } }";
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
    let engine = module("extend type Query { b: Int, foo: Foo } type Foo { x: Int, y: Int, z: Int }")
        .field("Query.foo", giving("Foo", json!({})))
        .field("Query.b", b.object(required("Query", "foo { y x }")).selective())
        .field("Foo.x", x.query(required("Query", "foo { z }")).selective())
        .field("Foo.z", times("Foo", "y", 3).selective())
        .field("Foo.y", y.query(required("Query", skipped)).selective())
        .engine();
    engine.assert_data("{ b }", json!({ "b": 60 })).await;
}

#[tokio::test]
async fn type_checkers() {
    // Not checked again when the resolver runs again.
    let counting = |calls: &Count| {
        let calls = calls.clone();
        Checker::new(move |_, _| {
            calls.next();
            Ok(())
        })
    };
    let calls = Count::default();
    let engine = module(FOO_XY)
        .field("Query.foo", giving_selected("Foo", json!({ "y": 2 })))
        .field("Foo.x", times("Foo", "y", 3))
        .type_checker("Foo", counting(&calls))
        .engine();
    engine.assert_data("{ foo { x } }", json!({ "foo": { "x": 6 } })).await;
    assert_eq!(1, calls.get());

    // For items, with an alias in the required selections.
    let calls = Count::default();
    let bars = selective(|call| {
        Ok([1, 2].map(|x| selected(call, "Bar", json!({ "x": x }))).to_vec().into())
    });
    let engine = module("extend type Query { bars: [Bar] } type Bar { x: Int }")
        .field("Query.bars", bars)
        .type_checker("Bar", counting(&calls).requiring("fields", required("Bar", "x, checked: x")))
        .engine();
    engine.assert_data("{ bars { x } }", json!({ "bars": [{ "x": 1 }, { "x": 2 }] })).await;
    assert_eq!(2, calls.get());

    let engine = module(FOO_XY)
        .field("Query.foo", giving_selected("Foo", json!({ "x": 1, "y": 2 })))
        .type_checker("Foo", Checker::denying("foo denied").requiring("fields", required("Foo", "x y")))
        .engine();
    let result = engine.run("{ foo { y } }").await;
    assert_eq!(json!({ "foo": null }), data(&result));
    assert!(errors(&result)[0].starts_with("/foo: ") && errors(&result)[0].contains("foo denied"));
    assert_eq!(1, result.errors.len());

    // The checker requires the same field from the query.
    let y = Resolver::batch(|selectors, _| ready(each(selectors, |_| Ok(json!(1).into()))));
    let checker = Checker::allowing()
        .requiring("query", required("Query", "foo { y }"))
        .requiring("typename", required("Query", "foo { __typename }"));
    let engine = module("extend type Query { foo: Foo } type Foo { y: Int }")
        .field("Query.foo", giving("Foo", json!({})))
        .field("Foo.y", y)
        .type_checker("Foo", checker)
        .engine();
    engine.assert_data("{ foo { __typename } }", json!({ "foo": { "__typename": "Foo" } })).await;
}

#[tokio::test]
async fn first_result_with_a_field_counts() {
    let calls = Count::default();
    let is_read = Arc::new(Notify::new());
    let wait = is_read.clone();
    let foo = Resolver::new(move |call| {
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
            Ok(call.new_object("Foo", fields))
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
    let engine = module("extend type Query { foo: Foo } type Foo { x: Int, y: Int, z: Int, w: Int }")
        .field("Query.foo", foo.selective())
        .field("Foo.x", reading("z", 5))
        .field("Foo.y", reading("w", 7))
        .engine();
    engine.assert_data("{ foo { x y } }", json!({ "foo": { "x": 10, "y": 21 } })).await;
}

#[tokio::test]
async fn batching_field_supplies_its_own_required_selections() {
    let next = Resolver::batch(|selectors, context| async move {
        let mut results = vec![];
        for selector in selectors {
            (selector.sync_object_value_getter)().await?.get("y")?;
            let is_empty = selector.selections.as_ref().unwrap().selections().is_empty();
            let fields = if is_empty { json!({ "y": 1 }) } else { json!({}) };
            results.push((selector, Ok(object(context.full_schema(), "Foo", fields).into())));
        }
        Ok(results.into_iter().collect())
    });
    let engine = module("extend type Query { foo: Foo } type Foo { next: Foo, y: Int }")
        .object("Query.foo", json!({ "y": 1 }))
        .field("Foo.next", next.object(required("Foo", "y")).selective())
        .config(|config| config.missing_field_errors_enabled = false)
        .engine();
    let expected = json!({ "foo": { "next": { "next": { "__typename": "Foo" } } } });
    engine.assert_data("{ foo { next { next { __typename } } } }", expected).await;
}

/// `Baz` returned `y` without being asked, so only the fields of `Qux` are fetched.
#[tokio::test]
async fn coverage_by_the_type_of_items() {
    let foo = selective(|call| {
        let bars = call.selections.as_ref().unwrap().selection_set_for_field("Foo", "bars")?;
        let baz = json!({ "__typename": "Baz", "y": if bars.contains_field("Baz", "y")? { 5 } else { 2 } });
        let mut qux = json!({ "__typename": "Qux" });
        if bars.contains_field("Qux", "y")? {
            qux["y"] = json!(3);
        }
        Ok(call.new_object("Foo", json!({ "bars": [baz, qux] })))
    });
    let sdl = "extend type Query { foo: Foo } type Foo { bars: [Bar] } union Bar = Baz | Qux
        type Baz { x: Int, y: Int } type Qux { x: Int, y: Int }";
    let engine = module(sdl)
        .field("Query.foo", foo)
        .field("Baz.x", times("Baz", "y", 7))
        .field("Qux.x", times("Qux", "y", 11))
        .engine();
    let query = "{ foo { bars { ... on Baz { x } ... on Qux { x } } } }";
    engine.assert_data(query, json!({ "foo": { "bars": [{ "x": 14 }, { "x": 33 }] } })).await;
}

#[tokio::test]
async fn different_fields_are_fetched_in_one_batch() {
    type Batch = Vec<(i64, Vec<String>)>;
    let batches = Arc::new(Mutex::new(Vec::<Batch>::new()));
    let log = batches.clone();
    let foo = Resolver::batch(move |selectors, context| {
        let names = |selector: &Arc<FieldSelector>| {
            let selections = selector.selections.as_ref().unwrap().selections();
            selections.into_iter().map(|selection| selection.field_name).collect::<Vec<_>>()
        };
        let mut batch: Batch = selectors.iter().map(|it| (it.arguments.int("x").unwrap(), names(it))).collect();
        batch.sort();
        log.lock().unwrap().push(batch);
        ready(each(selectors, |selector| {
            let x = selector.arguments.int("x")?;
            let fields = pick(selector.selections.as_ref().unwrap(), "Foo", json!({ "z": x * 5, "w": x * 7 }));
            Ok(object(context.full_schema(), "Foo", fields).into())
        }))
    });
    let engine = module("extend type Query { foo(x: Int!): Foo } type Foo { x: Int, y: Int, z: Int, w: Int }")
        .field("Query.foo", foo.selective())
        .field("Foo.x", times("Foo", "z", 11))
        .field("Foo.y", times("Foo", "w", 13))
        .engine();
    let expected = json!({ "a": { "x": 110 }, "b": { "y": 273 } });
    engine.assert_data("{ a: foo(x: 2) { x } b: foo(x: 3) { y } }", expected).await;
    let batch = |a: &str, b: &str| vec![(2, vec![a.to_owned()]), (3, vec![b.to_owned()])];
    assert_eq!(vec![batch("x", "y"), batch("z", "w")], *batches.lock().unwrap());
}

#[tokio::test]
async fn null_instead_of_the_required_fields() {
    let foo = || {
        selective(|call| {
            if selects(call, "Foo", "x") {
                return Ok(EngineValue::Null);
            }
            Ok(selected(call, "Foo", json!({ "y": 2 })))
        })
    };
    let nullable = module(FOO_XY).field("Query.foo", foo()).field("Foo.y", times("Foo", "x", 3)).engine();
    assert_fails(&nullable, "{ foo { y } }", json!({ "foo": { "y": null } }), "/foo/y", "").await;
    let sdl = "extend type Query { foo: Foo } type Foo { x: Int, y: Int! }";
    let non_null = module(sdl).field("Query.foo", foo()).field("Foo.y", times("Foo", "x", 3)).engine();
    assert_fails(&non_null, "{ foo { y } }", json!({ "foo": null }), "/foo/y", "").await;
}

#[tokio::test]
async fn object_of_another_type_instead_of_the_required_fields() {
    let foo = selective(|call| {
        let type_name = if selects(call, "Bar", "x") { "Baz" } else { "Bar" };
        Ok(call.new_object(type_name, json!({})))
    });
    let y = Resolver::new(|call| async move {
        call.object.get_or_null("x")?;
        Ok(JsonValue::Null)
    });
    let sdl = "extend type Query { foo: Foo } union Foo = Bar | Baz type Bar { x: Int, y: Int } type Baz { z: Int }";
    let engine = module(sdl).field("Query.foo", foo).field("Bar.y", y.object(required("Bar", "x"))).engine();
    let message = "expected object of type `Bar`, found `Baz`";
    assert_fails(&engine, "{ foo { ... on Bar { y } } }", json!({ "foo": { "y": null } }), "/foo/y", message).await;
}

#[tokio::test]
async fn instrumentation() {
    // The object that was returned is the source of its fields.
    let recording = Arc::new(Recording::default());
    let returned = Arc::new(Mutex::new(None));
    let (instrumentation, keep) = (recording.clone(), returned.clone());
    let foo = selective(move |call| {
        let foo = call.new_object("Foo", json!({ "x": 2 }));
        *keep.lock().unwrap() = Some(foo.clone());
        Ok(foo)
    });
    let engine = module("extend type Query { foo: Foo } type Foo { x: Int }")
        .field("Query.foo", foo)
        .config(|config| config.instrumentation = instrumentation)
        .engine();
    engine.assert_data("{ foo { x } }", json!({ "foo": { "x": 2 } })).await;
    let x = recording.fields("/foo/x");
    assert_eq!(1, x.len());
    let returned = returned.lock().unwrap().take();
    let (EngineValue::Object(source), Some(EngineValue::Object(returned))) = (&x[0].subject.1, returned) else {
        panic!("not objects");
    };
    assert!(std::ptr::addr_eq(Arc::as_ptr(source), Arc::as_ptr(&returned)));

    // Both runs of the resolver are seen.
    let recording = Arc::new(Recording::default());
    let instrumentation = recording.clone();
    let engine = module(FOO_XY)
        .field("Query.foo", giving_selected("Foo", json!({ "y": 2 })))
        .field("Foo.x", times("Foo", "y", 3))
        .config(|config| config.instrumentation = instrumentation)
        .engine();
    engine.assert_data("{ foo { x } }", json!({ "foo": { "x": 6 } })).await;
    let fetches: Vec<_> = recording.fields("/foo").iter().map(|fetch| fetch.failure()).collect();
    assert_eq!(vec![None, None], fetches);
}

/// What a resolver leaves out stays null for the client, even if a later run returns it.
#[tokio::test]
async fn selected_field_is_not_fetched_again() {
    let calls = Count::default();
    let foo = selective(move |call| {
        let fields = if calls.next() == 0 { json!({}) } else { json!({ "y": 2 }) };
        Ok(call.new_object("Foo", fields))
    });
    let x = Resolver::new(|call| async move {
        let y = call.object.get_or_null("y")?.to_json().and_then(|y| y.as_i64()).unwrap_or(2);
        Ok(json!(y * 3))
    });
    let engine = module(FOO_XY)
        .field("Query.foo", foo)
        .field("Foo.x", x.object(required("Foo", "y")))
        .config(|config| config.missing_field_errors_enabled = false)
        .engine();
    engine.assert_data("{ foo { y x } }", json!({ "foo": { "y": null, "x": 6 } })).await;
}

#[tokio::test]
async fn type_checker_of_an_object_that_another_resolver_gives() {
    let condition = required("Query", "foo { bar @include(if: $var) { y } }").variables_from(
        &["var"],
        required("Query", "foo { includeBar }"),
        |context| Ok(json!({ "var": child(&context.object_data, "foo")?.json("includeBar")? })),
    );
    let bar = Resolver::new(|call| async move { Ok(EngineValue::from(child(&child(&call.object, "foo")?, "bar")?)) });
    let checker = Checker::new(|_, data| data["fields"].int("checked").map(|y| assert_eq!(2, y)));
    let sdl = "extend type Query { bar: Bar, foo: Foo }
        type Foo { bar: Bar, includeBar: Boolean }
        type Bar { y: Int }";
    let engine = module(sdl)
        .field("Query.bar", bar.object(condition))
        .value("Foo.includeBar", json!(true))
        .field("Query.foo", giving_selected("Foo", json!({ "bar": { "y": 2 } })))
        .type_checker("Bar", checker.requiring("fields", required("Bar", "checked: y")))
        .engine();
    engine.assert_data("{ bar { __typename } }", json!({ "bar": { "__typename": "Bar" } })).await;
}
