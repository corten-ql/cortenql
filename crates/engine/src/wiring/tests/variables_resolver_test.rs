//! Kotlin: `VariablesResolverContract`.
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use serde_json::{json, Value};

use super::harness::*;

/// `Query.foo` reads `bar` with the variable `v`, and gives the arguments that arrived there.
async fn provide(argument_type: &str, value: Value) -> (Value, Vec<String>) {
    let sdl = format!(
        "extend type Query {{ foo(y: Int = 1): JSON bar(x: {argument_type}): JSON }}
        input Request {{ radius: Float priceMin: Long checkIn: Date }}"
    );
    let selections = required("Query", "bar(x: $v)").variables(&["v"], move |_| Ok(json!({"v": value})));
    let runner = module(&sdl)
        .field("Query.bar", Resolver::new(|call| async move { call.args.json("x") }))
        .field("Query.foo", Resolver::new(|call| async move { call.object.json("bar") }).object(selections))
        .engine();
    let result = runner.run("{ foo }").await;
    (data(&result)["foo"].clone(), errors(&result))
}

#[tokio::test]
async fn provided_values_are_coerced() {
    for (argument_type, value, expected) in [
        ("Int!", json!(3), json!(3)),
        ("Int", json!(null), json!(null)),
        ("[Int!]", json!(2), json!([2])),
        ("Float", json!(2.5), json!(2.5)),
        ("Float", json!(3), json!(3.0)),
        ("Long", json!(3), json!(3)),
        ("Date", json!("2026-11-19"), json!("2026-11-19")),
        (
            "[Request!]",
            json!({"radius": 16093.5, "priceMin": 50, "checkIn": "2026-11-19"}),
            json!([{"radius": 16093.5, "priceMin": 50, "checkIn": "2026-11-19"}]),
        ),
    ] {
        assert_eq!((expected, vec![]), provide(argument_type, value.clone()).await, "{argument_type} {value}");
    }
}

/// It is not of the type of the whole argument, which would make it a list.
#[tokio::test]
async fn a_value_inside_json_stays_as_it_is() {
    for value in [json!("a"), json!(null), json!([1])] {
        let selections = required("Query", "bar(x: [{ kind: $v }])");
        let provided = value.clone();
        let selections = selections.variables(&["v"], move |_| Ok(json!({ "v": provided })));
        let runner = module("extend type Query { foo: JSON bar(x: [JSON!]!): JSON }")
            .field("Query.bar", Resolver::new(|call| async move { call.args.json("x") }))
            .field("Query.foo", Resolver::new(|call| async move { call.object.json("bar") }).object(selections))
            .engine();
        runner.assert_data("{ foo }", json!({ "foo": [{ "kind": value }] })).await;
    }
}

#[tokio::test]
async fn an_invalid_value_fails_the_field() {
    let (value, errors) = provide("Date", json!("not-a-date")).await;
    assert_eq!((Value::Null, 1), (value, errors.len()));
    assert!(errors[0].starts_with("/foo: ") && errors[0].contains("not-a-date"), "{errors:?}");
}

#[tokio::test]
async fn a_failing_provider_fails_the_field() {
    let selections = required("Query", "bar(x: $v)").variables(&["v"], |_| Err(failure("variable resolver boom")));
    let runner = module("extend type Query { foo: Int, bar(x: Int!): Int! }")
        .value("Query.bar", json!(1))
        .field("Query.foo", Resolver::new(|call| async move { call.object.json("bar") }).object(selections))
        .engine();
    let result = runner.run("{ foo }").await;
    assert_eq!((json!({"foo": null}), vec!["/foo".to_owned()]), (data(&result), error_paths(&result)));
    assert!(errors(&result)[0].contains("variable resolver boom"));
}

#[tokio::test]
async fn a_provider_reads_the_arguments_of_the_field() {
    let selections =
        required("Query", "bar(x: $y)").variables(&["y"], |context| Ok(json!({"y": context.arguments.int("y")? * 2})));
    let same = required("Query", "bar(x: $x)").argument("x", "y");
    let sdl = "extend type Query { foo(y: Int!): Int!, same(y: Int!): Int! bar(x: Int!): Int! }";
    let bar = |call: Call| async move { call.object.json("bar") };
    let runner = module(sdl)
        .field("Query.bar", Resolver::new(|call| async move { Ok(json!(call.args.int("x")? * 3)) }))
        .field("Query.foo", Resolver::new(bar).object(selections))
        .field("Query.same", Resolver::new(bar).object(same))
        .engine();
    runner.assert_data("{ foo(y: 1) same(y: 5) }", json!({"foo": 6, "same": 15})).await;
}

/// Both selections have a variable `v`, for arguments of different types.
#[tokio::test]
async fn object_and_query_selections_coerce_their_own_variables() {
    for (object_type, query_type, value, expected) in [
        ("Float", "Float!", json!(2.5), json!(2.5)),
        ("Float!", "Float", json!(2.5), json!(2.5)),
        ("[Float]", "[Float!]!", json!([2.5, 3.5]), json!([2.5, 3.5])),
        ("[[Float]!]", "[[Float!]!]!", json!([[2.5], [3.5, 4.5]]), json!([[2.5], [3.5, 4.5]])),
    ] {
        let sdl = format!(
            "extend type Query {{ item: Item echo(value: {query_type}): JSON }}
            type Item {{ summary: JSON echo(value: {object_type}): JSON }}"
        );
        let selections = |type_name| {
            let value = value.clone();
            required(type_name, "echo(value: $v)").variables(&["v"], move |_| Ok(json!({"v": value})))
        };
        let echo = || Resolver::new(|call| async move { call.args.json("value") });
        let summary =
            Resolver::new(|call| async move { Ok(json!([call.object.json("echo")?, call.query.json("echo")?])) });
        let runner = module(&sdl)
            .object("Query.item", json!({}))
            .field("Item.summary", summary.object(selections("Item")).query(selections("Query")))
            .field("Item.echo", echo())
            .field("Query.echo", echo())
            .engine();
        let expected = json!({"item": {"summary": [expected, expected]}});
        runner.assert_data("{ item { summary } }", expected).await;
    }
}

#[tokio::test]
async fn variables_in_json_literals_are_bound() {
    let sdl = "extend type Query {
            foo: JSON echo(value: JSON): JSON echoInput(value: JsonHolder): JSON echoList(value: [JSON]): JSON
        }
        input JsonHolder { meta: JSON }";
    let provided = json!({"x": [1, 2]});
    for (selections, provided, expected) in [
        (r#"r: echo(value: {a: [{b: $v}], c: "lit"})"#, &provided, json!({"a": [{"b": {"x": [1, 2]}}], "c": "lit"})),
        ("r: echoInput(value: {meta: {a: $v}})", &provided, json!({"meta": {"a": {"x": [1, 2]}}})),
        ("r: echoList(value: [{a: $v}, $v])", &provided, json!([{"a": {"x": [1, 2]}}, {"x": [1, 2]}])),
        (r#"r: echo(value: {a: $v, b: "lit"})"#, &Value::Null, json!({"a": null, "b": "lit"})),
    ] {
        let provided = provided.clone();
        let required = required("Query", selections).variables(&["v"], move |_| Ok(json!({"v": provided})));
        let echo = || Resolver::new(|call| async move { call.args.json("value") });
        let runner = module(sdl)
            .field("Query.foo", Resolver::new(|call| async move { call.object.json("r") }).object(required))
            .field("Query.echo", echo())
            .field("Query.echoInput", echo())
            .field("Query.echoList", echo())
            .engine();
        let result = runner.run("{ foo }").await;
        assert_eq!((json!({"foo": expected}), vec![]), (data(&result), errors(&result)), "{selections}");
    }
}

#[tokio::test]
async fn variables_of_checkers_are_coerced_and_bound() {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let received = seen.clone();
    let selections =
        required("Query", "bar(x: $x) echo(value: {a: $v})").variables(&["x", "v"], |_| Ok(json!({"x": 3, "v": 3})));
    let checker = Checker::new(move |_, data| {
        *received.lock().unwrap() = vec![data["key"].json("bar")?, data["key"].json("echo")?];
        Ok(())
    });
    let runner = module("extend type Query { foo: String, bar(x: Float): JSON, echo(value: JSON): JSON }")
        .value("Query.foo", json!("ok"))
        .field("Query.bar", Resolver::new(|call| async move { call.args.json("x") }))
        .field("Query.echo", Resolver::new(|call| async move { call.args.json("value") }))
        .checker("Query.foo", checker.requiring("key", selections))
        .engine();
    runner.assert_data("{ foo }", json!({"foo": "ok"})).await;
    assert_eq!(vec![json!(3.0), json!({"a": 3})], *seen.lock().unwrap());
}

#[tokio::test]
async fn variables_that_are_not_needed_are_not_resolved() {
    let calls = Arc::new(AtomicUsize::new(0));
    let counter = calls.clone();
    let selections = required("Query", "b @include(if: false) @skip(if: $skipB)").variables_from(
        &["skipB"],
        required("Query", "b"),
        move |_| {
            counter.fetch_add(1, Ordering::SeqCst);
            Ok(json!({"skipB": false}))
        },
    );
    let runner = module("extend type Query { a: Int, b: Int }")
        .field("Query.a", Resolver::value(json!(1)).object(selections))
        .engine();
    runner.assert_data("{ a }", json!({"a": 1})).await;
    assert_eq!(0, calls.load(Ordering::SeqCst));
}

/// The selections of the variable have the same field with other selections, and an alias.
#[tokio::test]
async fn selections_of_variables_can_overlap_with_those_of_the_resolver() {
    let sdl = "extend type Query { flag: Boolean, query: Query, skipNested: Boolean }";
    let from_query = required("Query", "query @skip(if: $skip) { __typename }").variables_async(
        &["skip"],
        Some(required("Query", "query { ignored: __typename, skipNested }")),
        |variables, _| async move {
            let crate::api::engine_value::EngineValue::Object(query) = variables.object_data.fetch("query").await?
            else {
                panic!("query is not an object")
            };
            Ok(json!({"skip": query.fetch("skipNested").await?.to_json()}))
        },
    );
    let constant = required("Query", "query { ignored: __typename } query @skip(if: $skip) { __typename }")
        .variables(&["skip"], |_| Ok(json!({"skip": true})));
    for selections in [from_query, constant] {
        let runner = module(sdl)
            .object("Query.query", json!({}))
            .value("Query.skipNested", json!(true))
            .field("Query.flag", Resolver::value(json!(true)).object(selections))
            .engine();
        runner.assert_data("{ query { flag } }", json!({"query": {"flag": true}})).await;
    }
}

/// Upstream also shares the resolver of the variable between the fields.
#[tokio::test]
async fn resolvers_with_equal_selections_get_their_variables() {
    let selections = required("Query", "y(a: $v)").variables_async(
        &["v"],
        Some(required("Query", "z")),
        |variables, _| async move { Ok(json!({"v": variables.object_data.fetch("z").await?.to_json()})) },
    );
    let foo =
        |selections: &Required| Resolver::new(|call| async move { call.object.json("y") }).object(selections.clone());
    let runner = module("extend type Query { foo1: Int, foo2: Int, y(a: Int): Int, z: Int }")
        .value("Query.z", json!(7))
        .field("Query.y", Resolver::new(|call| async move { call.args.json("a") }))
        .field("Query.foo1", foo(&selections))
        .field("Query.foo2", foo(&selections))
        .engine();
    runner.assert_data("{ foo1 foo2 }", json!({"foo1": 7, "foo2": 7})).await;
}

/// The provider gives another value each time, and fails when it is called the second time.
fn unsteady(type_name: &str, selections: &str, calls: &Arc<AtomicUsize>) -> Required {
    let calls = calls.clone();
    required(type_name, selections).variables(&["v"], move |_| match calls.fetch_add(1, Ordering::SeqCst) {
        1 => Err(failure("called twice")),
        call => Ok(json!({ "v": call })),
    })
}

#[tokio::test]
async fn a_provider_runs_once_for_a_field() {
    let calls = Arc::new(AtomicUsize::new(0));
    let sdl = "extend type Query { foo: Int other: Int bar(x: Int): Int }";
    let engine = module(sdl)
        .value("Query.other", json!(1))
        .field("Query.bar", Resolver::new(|call| async move { call.args.json("x") }))
        .field(
            "Query.foo",
            Resolver::new(|call| async move { call.object.json("bar") }).object(unsteady(
                "Query",
                "bar(x: $v)",
                &calls,
            )),
        )
        .engine();
    engine.assert_data("{ foo other }", json!({"foo": 0, "other": 1})).await;
    assert_eq!(1, calls.load(Ordering::SeqCst));
}

#[tokio::test]
async fn a_provider_runs_once_for_a_check() {
    let sdl = "extend type Query { users: [User] } type User { name: String level(x: Int): Int }";
    let users = |call: Call| async move { Ok(vec![call.new_object("User", json!({"name": "Ada"})); 2]) };
    let check = || Checker::new(|_, data| data["user"].json("level").map(|_| ()));
    let run = |change: &dyn Fn(Module, Required) -> Module| {
        let calls = Arc::new(AtomicUsize::new(2));
        let runner = module(sdl)
            .field("Query.users", Resolver::new(users))
            .field("User.level", Resolver::new(|call| async move { call.args.json("x") }));
        (change(runner, unsteady("User", "level(x: $v)", &calls)).engine(), calls)
    };
    for (engine, calls) in [
        run(&|module, needed| module.checker("User.name", check().requiring("user", needed))),
        run(&|module, needed| module.type_checker("User", check().requiring("user", needed))),
    ] {
        let expected = json!({"users": [{"name": "Ada"}, {"name": "Ada"}]});
        engine.assert_data("{ users { name } }", expected).await;
        // Once for each user.
        assert_eq!(4, calls.load(Ordering::SeqCst));
    }
}
