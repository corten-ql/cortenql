// Ported from SelectiveFieldExecutionContract.kt and SelectiveNodeExecutionContract.kt: what holds for
// objects of selective fields and of selective nodes alike.
use std::sync::{Arc, Mutex};

use serde_json::{json, Value as JsonValue};

use super::harness::*;
use super::selective_helpers::*;

const XY: &str = "extend type Query { foo: Foo } type Foo { x: Int, y: Int }";
const BAR: &str = "extend type Query { foo: Foo } type Foo { bar: Bar } type Bar { x: Int, y: Int }";
const BARS: &str = "extend type Query { foo: Foo } type Foo { bars: [Bar] } type Bar { x: Int, y: Int }";

fn has_below(selections: &Selections, field: &str, type_name: &str, name: &str) -> Outcome<bool> {
    selections.selection_set_for_field("Foo", field)?.contains_field(type_name, name)
}

#[tokio::test]
async fn required_fields_are_fetched() {
    for source in SOURCES {
        let engine = source
            .module(XY, |selections| Ok(pick(selections, "Foo", json!({ "y": 2 }))))
            .field("Foo.x", times("Foo", "y", 3))
            .engine();
        engine.assert_data("{ foo { x } }", json!({ "foo": { "x": 6 } })).await;

        let x = Resolver::new(|call| async move { Ok(json!(call.object.int("alias")? * 3)) });
        let engine = source
            .module(XY, |selections| Ok(pick(selections, "Foo", json!({ "y": 2 }))))
            .field("Foo.x", x.object(required("Foo", "alias: y")))
            .engine();
        engine.assert_data("{ foo { x } }", json!({ "foo": { "x": 6 } })).await;

        let engine = source
            .module(BARS, |selections| Ok(pick(selections, "Foo", json!({ "bars": [{ "y": 2 }, { "y": 3 }] }))))
            .field("Bar.x", times("Bar", "y", 5))
            .engine();
        engine.assert_data("{ foo { bars { x } } }", json!({ "foo": { "bars": [{ "x": 10 }, { "x": 15 }] } })).await;
    }
}

/// Each source runs once if the selections of the client cover the required ones, and twice if not.
#[tokio::test]
async fn number_of_calls() {
    for source in SOURCES {
        for (query, expected, expected_calls) in [
            ("{ foo { bar { x y } } }", json!({ "x": 2, "y": 6 }), 1),
            ("{ foo { bar { y } } }", json!({ "y": 6 }), 2),
        ] {
            let calls = Count::default();
            let count = calls.clone();
            let engine = source
                .module(BAR, move |selections| {
                    count.next();
                    Ok(pick(selections, "Foo", json!({ "bar": { "x": 2 } })))
                })
                .field("Bar.y", times("Bar", "x", 3))
                .engine();
            engine.assert_data(query, json!({ "foo": { "bar": expected } })).await;
            assert_eq!(expected_calls, calls.get(), "{source:?} {query}");
        }
    }
}

#[tokio::test]
async fn directives_are_preserved() {
    for source in SOURCES {
        let sdl = format!("directive @matMarker on FIELD {XY}");
        let foo = |selections: &Selections| {
            let is_marked = selections.print_as_field_set()?.contains("@matMarker");
            Ok(if is_marked { json!({ "y": 2 }) } else { json!({}) })
        };
        let x = Resolver::new(|call| async move { Ok(json!(call.object.int("y")? * 3)) });
        let x = x.object(required("Foo", "y @matMarker"));
        let engine = source.module(&sdl, foo).field("Foo.x", x).engine();
        engine.assert_data("{ foo { x } }", json!({ "foo": { "x": 6 } })).await;
    }
}

#[tokio::test]
async fn arguments_are_isolated() {
    for source in SOURCES {
        // Gives the argument of the only `y`.
        let foo = |selections: &Selections| {
            let ys: Vec<_> = selections.selections().into_iter().filter(|field| field.field_name == "y").collect();
            assert_eq!(1, ys.len());
            let arguments = selections.arguments_of_selection("Foo", &ys[0].selection_name)?.unwrap();
            Ok(json!({ "y": arguments.int("z")? }))
        };
        let x = Resolver::new(|call| async move { Ok(json!(call.object.int("y")? * 3)) });
        let sdl = "extend type Query { foo: Foo } type Foo { x: Int, y(z: Int!): Int }";
        let engine = source.module(sdl, foo).field("Foo.x", x.object(required("Foo", "y(z: 2)"))).engine();
        let expected = json!({ "foo": { "y": 1, "x": 6 } });
        engine.assert_data("{ foo { y(z: 1) x } }", expected.clone()).await;
        let result = engine.run_with("query ($z: Int!) { foo { y(z: $z) x } }", json!({ "z": 1 })).await;
        assert_eq!((expected, vec![]), (data(&result), errors(&result)));

        let foo = |selections: &Selections| {
            let z = selections.selections().into_iter().find(|field| field.field_name == "z");
            let Some(z) = z else { return Ok(json!({})) };
            let arguments = selections.arguments_of_selection("Foo", &z.selection_name)?.unwrap();
            Ok(json!({ "z": arguments.int("x")? * 5 }))
        };
        let reading = |alias: &'static str, selections: &str, factor: i64| {
            Resolver::new(move |call| async move { Ok(json!(call.object.int(alias)? * factor)) })
                .object(required("Foo", selections))
        };
        let sdl = "extend type Query { foo: Foo } type Foo { x: Int, y: Int, z(x: Int!): Int }";
        let engine = source
            .module(sdl, foo)
            .field("Foo.x", reading("a", "a: z(x: 2)", 7))
            .field("Foo.y", reading("b", "b: z(x: 3)", 11))
            .engine();
        engine.assert_data("{ foo { x y } }", json!({ "foo": { "x": 70, "y": 165 } })).await;
    }
}

#[tokio::test]
async fn variables_of_required_selections() {
    for source in SOURCES {
        let failing = required("Foo", "y(z: $z)").variables(&["z"], |_| Err(failure("no variables")));
        let x = || Resolver::new(|call| async move { Ok(json!(call.object.int("y")? * 5)) });
        let sdl = "extend type Query { foo: Foo } type Foo { x: Int, y(z: Int!): Int }";
        let engine = source
            .module(sdl, |selections| Ok(pick(selections, "Foo", json!({ "y": 2 }))))
            .field("Foo.x", x().object(failing))
            .engine();
        assert_fails(&engine, "{ foo { x } }", json!({ "foo": { "x": null } }), "/foo/x", "no variables").await;

        // A field of the same object gives the variable.
        let foo = |selections: &Selections| {
            let bar = selections.selection_set_for_field("Foo", "bar")?;
            let mut fields = pick(&bar, "Bar", json!({ "z": 2 }));
            if bar.contains_field("Bar", "y")? {
                fields["y"] = json!(bar.arguments_of_selection("Bar", "y")?.unwrap().int("z")? * 3);
            }
            Ok(json!({ "bar": fields }))
        };
        let from_z = required("Bar", "y(z: $z)").variables_from(&["z"], required("Bar", "z"), |context| {
            Ok(json!({ "z": context.object_data.int("z")? }))
        });
        let sdl = "extend type Query { foo: Foo } type Foo { bar: Bar } type Bar { x: Int, y(z: Int!): Int, z: Int }";
        let engine = source.module(sdl, foo).field("Bar.x", x().object(from_z)).engine();
        engine.assert_data("{ foo { bar { x } } }", json!({ "foo": { "bar": { "x": 30 } } })).await;
    }
}

/// The arguments around the object keep the variables of the client, whatever the required selections have.
#[tokio::test]
async fn arguments_around_the_object() {
    for source in SOURCES {
        let x = || Resolver::new(|call| async move { Ok(json!(call.object.int("y")? * 5)) });
        let foo = |selections: &Selections| {
            let bar = selections.selection_set_for_field("Foo", "bar")?;
            if !bar.contains_field("Bar", "y")? {
                return Ok(json!({ "bar": {} }));
            }
            let outer = selections.arguments_of_selection("Foo", "bar")?.unwrap().int("y")?;
            let inner = bar.arguments_of_selection("Bar", "y")?.unwrap_or_default();
            let inner = if inner.is_empty() { 1 } else { inner.int("x")? };
            Ok(json!({ "bar": { "y": outer * inner } }))
        };
        let sdl = "extend type Query { foo: Foo } type Foo { bar(y: Int!): Bar } type Bar { x: Int, y: Int }";
        let engine = source.module(sdl, foo).field("Bar.x", x().object(required("Bar", "y"))).engine();
        let result = engine.run_with("query ($y: Int!) { foo { bar(y: $y) { x } } }", json!({ "y": 2 })).await;
        assert_eq!((json!({ "foo": { "bar": { "x": 10 } } }), vec![]), (data(&result), errors(&result)));

        let sdl = "extend type Query { foo: Foo }
            type Foo { bar(y: Int!): Bar }
            type Bar { x: Int, y(x: Int!): Int }";
        let same_name = required("Bar", "y(x: $x)").variables(&["x"], |_| Ok(json!({ "x": 3 })));
        let engine = source.module(sdl, foo).field("Bar.x", x().object(same_name)).engine();
        let query = "query ($x: Int!) { foo { ...FooFields } } fragment FooFields on Foo { bar(y: $x) { x } }";
        let result = engine.run_with(query, json!({ "x": 2 })).await;
        assert_eq!((json!({ "foo": { "bar": { "x": 30 } } }), vec![]), (data(&result), errors(&result)));
    }
}

#[tokio::test]
async fn second_result_with_another_shape() {
    for source in SOURCES {
        let foo = |selections: &Selections| {
            let has_y = has_below(selections, "bars", "Bar", "y")?;
            Ok(json!({ "bars": if has_y { json!([{ "y": 2 }]) } else { json!([{}, {}]) } }))
        };
        let engine = source.module(BARS, foo).field("Bar.x", times("Bar", "y", 3)).engine();
        let expected = json!({ "foo": { "bars": [{ "x": 6 }, { "x": null }] } });
        assert_fails(&engine, "{ foo { bars { x } } }", expected, "/foo/bars[1]/x", "").await;

        let foo = |selections: &Selections| {
            let has_y = has_below(selections, "bars", "Baz", "y")?;
            let item = if has_y { json!({ "__typename": "Qux", "y": 2 }) } else { json!({ "__typename": "Baz" }) };
            Ok(json!({ "bars": [item] }))
        };
        let sdl = "extend type Query { foo: Foo } type Foo { bars: [Bar] } union Bar = Baz | Qux
            type Baz { x: Int, y: Int } type Qux { y: Int }";
        let engine = source.module(sdl, foo).field("Baz.x", times("Baz", "y", 3)).engine();
        let (query, expected) =
            ("{ foo { bars { ... on Baz { x } } } }", json!({ "foo": { "bars": [{ "x": null }] } }));
        let message = "expected object of type `Baz`, found `Qux`";
        assert_fails(&engine, query, expected, "/foo/bars[0]/x", message).await;

        let foo = |selections: &Selections| {
            let has_x = has_below(selections, "bar", "Baz", "x")?;
            Ok(json!({ "bar": { "__typename": if has_x { "Qux" } else { "Baz" } } }))
        };
        let y = Resolver::new(|call| async move {
            let x = call.object.get_or_null("x")?.to_json().and_then(|x| x.as_i64());
            Ok(x.map_or(JsonValue::Null, |x| json!(x * 3)))
        });
        let sdl = "extend type Query { foo: Foo } type Foo { bar: Bar } union Bar = Baz | Qux
            type Baz { x: Int, y: Int } type Qux { z: Int }";
        let engine = source.module(sdl, foo).field("Baz.y", y.object(required("Baz", "x"))).engine();
        let (query, expected) =
            ("{ foo { bar { ... on Baz { y } } } }", json!({ "foo": { "bar": { "y": null } } }));
        assert_fails(&engine, query, expected, "/foo/bar/y", message).await;

        let foo = |selections: &Selections| {
            let has_y = has_below(selections, "bar", "Bar", "y")?;
            Ok(json!({ "bar": if has_y { json!(2) } else { json!({}) } }))
        };
        let engine = source.module(BAR, foo).field("Bar.x", times("Bar", "y", 3)).engine();
        let expected = json!({ "foo": { "bar": { "x": null } } });
        assert_fails(&engine, "{ foo { bar { x } } }", expected, "/foo/bar/x", "diverged: expected object").await;
    }
}

#[tokio::test]
async fn second_result_is_a_failure() {
    for source in SOURCES {
        let recording = Arc::new(Recording::default());
        let instrumentation = recording.clone();
        let calls = Count::default();
        let count = calls.clone();
        let engine = source
            .module(XY, move |_| match count.next() {
                0 => Ok(json!({})),
                _ => Err(failure("second call failed")),
            })
            .field("Foo.x", times("Foo", "y", 3))
            .config(|config| config.instrumentation = instrumentation)
            .engine();
        let expected = json!({ "foo": { "x": null } });
        assert_fails(&engine, "{ foo { x } }", expected, "/foo/x", "second call failed").await;
        assert_eq!(2, calls.get());
        if source == Source::Node {
            let failures: Vec<_> = recording.nodes("Foo").iter().filter_map(|node| node.failure()).collect();
            assert!(failures.len() == 1 && failures[0].contains("second call failed"), "{failures:?}");
            assert_eq!(2, recording.nodes("Foo").len());
        }
    }
}

#[tokio::test]
async fn type_checkers_read_the_source() {
    for source in SOURCES {
        let checked = Arc::new(Mutex::new(vec![]));
        let log = checked.clone();
        let checker = Checker::new(move |_, data| {
            let fields = &data["fields"];
            log.lock().unwrap().push((fields.int("x")?, fields.int("checked")?, fields.int("y")?));
            Ok(())
        });
        let engine = source
            .module(XY, |selections| Ok(pick(selections, "Foo", json!({ "x": 1, "y": 2 }))))
            .type_checker("Foo", checker.requiring("fields", required("Foo", "x checked: x y")))
            .engine();
        engine.assert_data("{ foo { y } }", json!({ "foo": { "y": 2 } })).await;
        assert_eq!(vec![(1, 1, 2)], *checked.lock().unwrap());

        let engine = source
            .module(XY, |selections| Ok(pick(selections, "Foo", json!({ "y": 2 }))))
            .type_checker("Foo", Checker::denying("foo denied"))
            .engine();
        assert_fails(&engine, "{ foo { y } }", json!({ "foo": null }), "/foo", "foo denied").await;

        // Runs once, also if the source runs again.
        let calls = Count::default();
        let count = calls.clone();
        let checker = Checker::new(move |_, _| {
            count.next();
            Ok(())
        });
        let engine = source
            .module(XY, |selections| Ok(pick(selections, "Foo", json!({ "y": 2 }))))
            .field("Foo.x", times("Foo", "y", 3))
            .type_checker("Foo", checker)
            .engine();
        engine.assert_data("{ foo { x } }", json!({ "foo": { "x": 6 } })).await;
        assert_eq!(1, calls.get());

        // Requires the same object from the query.
        let checker = Checker::allowing()
            .requiring("query", required("Query", "foo { y }"))
            .requiring("typename", required("Query", "foo { __typename }"));
        let engine = source
            .module(XY, |_| Ok(json!({})))
            .value("Foo.y", json!(1))
            .type_checker("Foo", checker)
            .engine();
        engine.assert_data("{ foo { __typename } }", json!({ "foo": { "__typename": "Foo" } })).await;
    }
}

#[tokio::test]
async fn field_checkers_read_the_source() {
    for source in SOURCES {
        for message in [None, Some("foo denied")] {
            let checks = Count::default();
            let count = checks.clone();
            let checker = Checker::new(move |_, data| {
                assert_eq!(2, child(&data["fields"], "foo")?.int("y")?);
                count.next();
                message.map_or(Ok(()), |message| Err(failure(message)))
            });
            let engine = source
                .module(XY, |selections| Ok(pick(selections, "Foo", json!({ "y": 2 }))))
                .checker("Query.foo", checker.requiring("fields", required("Query", "foo { y }")))
                .engine();
            let query = "{ foo { __typename } }";
            match message {
                None => engine.assert_data(query, json!({ "foo": { "__typename": "Foo" } })).await,
                Some(message) => assert_fails(&engine, query, json!({ "foo": null }), "/foo", message).await,
            }
            assert_eq!(1, checks.get(), "{source:?}");
        }

        // Not again when a resolver below needs more fields.
        let checks = Count::default();
        let count = checks.clone();
        let checker = Checker::new(move |_, _| {
            count.next();
            Ok(())
        });
        let engine = source
            .module(XY, |selections| Ok(pick(selections, "Foo", json!({ "y": 2 }))))
            .field("Foo.x", times("Foo", "y", 3))
            .checker("Query.foo", checker)
            .engine();
        engine.assert_data("{ foo { x } }", json!({ "foo": { "x": 6 } })).await;
        assert_eq!(1, checks.get());
    }
}

#[tokio::test]
async fn variables_do_not_wait_for_a_skipped_plan() {
    for source in SOURCES {
        let with_variable = required("Query", "__typename @include(if: $includeFoo)").variables_from(
            &["includeFoo"],
            required("Query", "foo { z y }"),
            |context| Ok(json!({ "includeFoo": child(&context.object_data, "foo")?.json("z")? })),
        );
        let a = Resolver::new(|call| async move {
            call.object.get("b")?;
            let foo = child(&call.object, "foo")?;
            foo.get("y")?;
            foo.get("z")?;
            Ok(json!(1))
        });
        let z = Resolver::new(|call| async move {
            call.object.int("y")?;
            Ok(json!(false))
        });
        let sdl = "extend type Query { a: Int, b: Int, foo: Foo } type Foo { y: Int, z: Boolean }";
        let engine = source
            .module(sdl, |selections| Ok(pick(selections, "Foo", json!({ "y": 4 }))))
            .field("Query.b", Resolver::value(json!(2)).object(with_variable))
            .field("Query.a", a.object(required("Query", "b, foo { z y }")).selective())
            .field("Foo.z", z.object(required("Foo", "y")).selective())
            .engine();
        let query = "query ($includeA: Boolean! = false) { b a @include(if: $includeA) }";
        engine.assert_data(query, json!({ "b": 2 })).await;
        let result = engine.run_with(query, json!({ "includeA": true })).await;
        assert_eq!((json!({ "b": 2, "a": 1 }), vec![]), (data(&result), errors(&result)));
    }
}
