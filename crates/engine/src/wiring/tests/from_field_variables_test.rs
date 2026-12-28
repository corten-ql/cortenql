//! Kotlin: `FromFieldVariablesContract`, without the tests of the validators of required selections.
use std::sync::{Arc, Mutex};

use serde_json::{json, Value};

use super::harness::*;
use crate::api::selection_set_variable::SelectionSetVariable;

fn object_field(name: &str, path: &str) -> SelectionSetVariable {
    SelectionSetVariable::from_object_field(name, path)
}
fn query_field(name: &str, path: &str) -> SelectionSetVariable {
    SelectionSetVariable::from_query_field(name, path)
}
fn argument(name: &str, path: &str) -> SelectionSetVariable {
    SelectionSetVariable::from_argument(name, path)
}
/// Gives the argument `value`.
fn echo() -> Resolver {
    Resolver::new(|call| async move { call.args.json("value") })
}
/// Gives 1.
fn one() -> Resolver {
    Resolver::new(|_| async { Ok(json!(1)) })
}
/// Gives `key` of the object in `field`.
fn read_child(field: &'static str, key: &'static str) -> Resolver {
    Resolver::new(move |call| async move { child(&call.object, field)?.json(key) })
}

const SDL: &str = "extend type Query {
        x(a: Int, inp: Inp): JSON y(b: Int, c: Int): JSON z(c: Int! = 2): Int w: Int! sum(values: [Int]): JSON
        list: [Int] obj: Obj nothing: Obj
    }
    type Obj { w: Int x: JSON y(b: Int, c: Int): JSON z: Int }
    input Inp { x: Int! = 2 }";

/// Runs an operation in which `x` gives the arguments that its required field `y` got.
async fn arguments_of_y(object: &str, query: &str, variables: &[SelectionSetVariable], operation: &str) -> Value {
    let y = || Resolver::new(|call| async move { Ok(Value::Object(call.args)) });
    let read = |call: Call| async move {
        let data = if call.query.is_present("y") { &call.query } else { &call.object };
        data.json("y")
    };
    let type_name = if operation.contains("obj") { "Obj" } else { "Query" };
    let x = Resolver::new(read).selecting(type_name, object, query, variables).unwrap();
    let runner = module(SDL)
        .field("Query.y", y())
        .field("Obj.y", y())
        .field("Query.z", Resolver::new(|call| async move { Ok(json!(call.args.int("c")? * 3)) }))
        .value("Obj.z", json!(6))
        .value("Query.w", json!(2))
        .object("Query.obj", json!({"w": 2}))
        .value("Query.nothing", json!(null))
        .field(&format!("{type_name}.x"), x)
        .engine();
    let result = runner.run(operation).await;
    assert_eq!(Vec::<String>::new(), errors(&result), "{object} | {query} | {operation}");
    data(&result)
}

#[tokio::test]
async fn variables_have_the_values_of_fields() {
    let v = |path| vec![object_field("v", path)];
    for (selections, variables, expected) in [
        ("y(b: $v) z", v("z"), json!({"b": 6})),
        ("y(b: $v) z(c: 4)", v("z"), json!({"b": 12})),
        ("y(b: $v) aliased: z", v("aliased"), json!({"b": 6})),
        ("y(b: $v) obj { w }", v("obj.w"), json!({"b": 2})),
        ("y(b: $v) nothing { w }", v("nothing.w"), json!({"b": null})),
        ("y(b: $v, c: $u) z w", vec![object_field("v", "z"), object_field("u", "w")], json!({"b": 6, "c": 2})),
        ("y(b: $v) z(c: $u) w", vec![object_field("v", "z"), object_field("u", "w")], json!({"b": 6})),
    ] {
        assert_eq!(json!({"x": expected}), arguments_of_y(selections, "", &variables, "{ x }").await, "{selections}");
        let from_query = |variable: &SelectionSetVariable| query_field(variable.name(), variable.value_from_path());
        let variables: Vec<_> = variables.iter().map(from_query).collect();
        assert_eq!(json!({"x": expected}), arguments_of_y("", selections, &variables, "{ x }").await, "{selections}");
    }
    let nested = json!({"obj": {"x": {"b": 6}}});
    assert_eq!(nested, arguments_of_y("y(b: $v) z", "", &v("z"), "{ obj { x } }").await);
    assert_eq!(nested, arguments_of_y("", "y(b: $v) z", &[query_field("v", "z")], "{ obj { x } }").await);
}

#[tokio::test]
async fn variables_have_the_values_of_arguments() {
    for (path, operation, expected) in [
        ("a", "{ x(a: 2) }", json!({"b": 2})),
        ("a", "{ x(a: null) }", json!({"b": null})),
        ("a", "{ x }", json!({})),
        ("inp.x", "{ x(inp: {x: 3}) }", json!({"b": 3})),
        ("inp.x", "{ x(inp: {}) }", json!({"b": 2})),
        ("inp.x", "{ x(inp: null) }", json!({"b": null})),
        ("inp.x", "{ x }", json!({})),
    ] {
        let result = arguments_of_y("y(b: $v)", "", &[argument("v", path)], operation).await;
        assert_eq!(json!({"x": expected}), result, "{path} of {operation}");
    }
    // `z` has a default value for its argument.
    for (operation, expected) in [("{ x(a: 5) }", 15), ("{ x }", 6)] {
        let result = arguments_of_y("y: z(c: $v)", "", &[argument("v", "a")], operation).await;
        assert_eq!(json!({"x": expected}), result, "{operation}");
    }
}

#[tokio::test]
async fn variables_can_come_from_different_places() {
    let variables = [argument("v", "a"), query_field("u", "w")];
    let result = arguments_of_y("y(b: $v, c: $u)", "w", &variables, "{ x(a: 7) }").await;
    assert_eq!(json!({"x": {"b": 7, "c": 2}}), result);
    let variables = [object_field("v", "z1"), query_field("u", "z2")];
    let result = arguments_of_y("y(b: $v, c: $u) z1: z(c: 7)", "z2: z(c: 5)", &variables, "{ x }").await;
    assert_eq!(json!({"x": {"b": 21, "c": 15}}), result);
}

#[tokio::test]
async fn a_list_can_be_the_value_of_a_variable() {
    let sum = Resolver::new(|call| async move { call.object.json("sum") });
    let runner = module(SDL)
        .field("Query.sum", Resolver::new(|call| async move { call.args.json("values") }))
        .value("Query.list", json!([2, 3, 5]))
        .field("Query.x", sum.selecting("Query", "sum(values: $v) list", "", &[object_field("v", "list")]).unwrap())
        .engine();
    runner.assert_data("{ x }", json!({"x": [2, 3, 5]})).await;
}

#[tokio::test]
async fn equal_names_of_variables_are_independent() {
    let sdl = "extend type Query { foo(x: Int): Int, bar(x: Int): Int, baz(value: Int): Int, w: Int }";
    let baz = || Resolver::new(|call| async move { call.object.json("baz") });
    let foo = baz().selecting("Query", "baz(value: $x)", "", &[argument("x", "x")]).unwrap();
    let bar = baz().selecting("Query", "baz(value: $x) w", "", &[object_field("x", "w")]).unwrap();
    let runner = module(sdl)
        .field("Query.baz", echo())
        .value("Query.w", json!(5))
        .field("Query.foo", foo)
        .field("Query.bar", bar)
        .engine();
    runner.assert_data("{ foo(x: 2) again: foo(x: 3) bar(x: 4) }", json!({"foo": 2, "again": 3, "bar": 5})).await;
    let result = runner.run_with("query Q($x: Int!) { foo(x: $x) bar }", json!({"x": 7})).await;
    assert_eq!((json!({"foo": 7, "bar": 5}), vec![]), (data(&result), errors(&result)));
}

#[tokio::test]
async fn variables_keep_the_values_of_all_scalars() {
    for (value_type, value) in [
        ("Date", json!("2026-11-19")),
        ("DateTime", json!("2026-11-19T12:34:56.000Z")),
        ("Long", json!(42)),
        ("ID", json!("opaque-id")),
        ("Choice", json!("A")),
        ("JSON", json!({"nested": [2, "text", null]})),
        ("[Date]", json!(["2026-11-19", null])),
    ] {
        let sdl = format!(
            "enum Choice {{ A B }}
            type Obj {{ source: {value_type} consume(value: {value_type}): Boolean result: Boolean }}
            extend type Query {{ obj: Obj source: {value_type} }}"
        );
        let expected = value.clone();
        let consume = Resolver::new(move |call| {
            let is_equal = call.args["value"] == expected;
            async move { Ok(json!(is_equal)) }
        });
        let both = |call: Call| async move {
            Ok(json!(call.object.json("fromObject")? == json!(true) && call.object.json("fromQuery")? == json!(true)))
        };
        let selections = "o: source fromObject: consume(value: $object) fromQuery: consume(value: $query)";
        let variables = [object_field("object", "o"), query_field("query", "q")];
        let runner = module(&sdl)
            .object("Query.obj", json!({}))
            .value("Obj.source", value.clone())
            .value("Query.source", value)
            .field("Obj.consume", consume)
            .field("Obj.result", Resolver::new(both).selecting("Obj", selections, "q: source", &variables).unwrap())
            .engine();
        let result = runner.run("{ obj { result } }").await;
        assert_eq!((json!({"obj": {"result": true}}), vec![]), (data(&result), errors(&result)), "{value_type}");
    }
}

#[tokio::test]
async fn variables_read_type_names_and_aliases_in_fragments() {
    let selections = |type_name: &str| {
        format!(
            "fragment Main on {type_name} {{ ...Inputs plain: echo(value: $name) aliased: echo(value: $alias) }}
            fragment Inputs on {type_name} {{ __typename kind: __typename }}"
        )
    };
    let read = |data: SyncData| Ok(json!([data.json("plain")?, data.json("aliased")?]));
    let object = Resolver::new(move |call| async move { read(call.object) });
    let query = Resolver::new(move |call| async move { read(call.query) });
    let from_object = [object_field("name", "__typename"), object_field("alias", "kind")];
    let from_query = [query_field("name", "__typename"), query_field("alias", "kind")];
    let sdl = "type Obj { object: [String] query: [String] echo(value: String): String }
        extend type Query { obj: Obj echo(value: String): String }";
    let runner = module(sdl)
        .object("Query.obj", json!({}))
        .field("Obj.echo", echo())
        .field("Query.echo", echo())
        .field("Obj.object", object.selecting("Obj", &selections("Obj"), "", &from_object).unwrap())
        .field("Obj.query", query.selecting("Obj", "", &selections("Query"), &from_query).unwrap())
        .engine();
    let expected = json!({"obj": {"object": ["Obj", "Obj"], "query": ["Query", "Query"]}});
    runner.assert_data("{ obj { object query } }", expected).await;
}

#[tokio::test]
async fn excluded_sources_give_null() {
    let selections = |left: &str, right: &str| {
        format!(
            "fragment Main on Query {{ ...Inputs @include(if: $enabled) use(x: ${left}, y: ${right}) }}
            fragment Inputs on Query {{ ...Source }}
            fragment Source on Query {{ {left}Source: source(value: 9) {right}Source: source(value: 4) }}"
        )
    };
    let variables = [
        argument("enabled", "enabled"),
        object_field("a", "aSource"),
        object_field("b", "bSource"),
        query_field("c", "cSource"),
        query_field("d", "dSource"),
    ];
    let result = Resolver::new(|call| async move { Ok(json!([call.object.json("use")?, call.query.json("use")?])) });
    let result = result.selecting("Query", &selections("a", "b"), &selections("c", "d"), &variables).unwrap();
    let used = Resolver::new(|call| async move { Ok(json!([call.args.json("x")?, call.args.json("y")?])) });
    let sdl = "extend type Query {
            source(value: Int!): Int use(x: Int, y: Int): JSON result(enabled: Boolean!): JSON
        }";
    let runner =
        module(sdl).field("Query.source", echo()).field("Query.use", used).field("Query.result", result).engine();
    let expected = json!({"on": [[9, 4], [9, 4]], "off": [[null, null], [null, null]]});
    runner.assert_data("{ on: result(enabled: true) off: result(enabled: false) }", expected).await;
}

#[tokio::test]
async fn variables_are_bound_in_json_literals() {
    let variables = [argument("arg", "arg"), object_field("obj", "o"), query_field("query", "q")];
    let object = "o: source echo(value: {arg: $arg, obj: {nested: $obj}})";
    let query = "q: source e: echo(value: {query: $query})";
    let result = Resolver::new(|call| async move { Ok(json!([call.object.json("echo")?, call.query.json("e")?])) });
    let sdl = "extend type Query { result(arg: JSON): JSON, echo(value: JSON): JSON, source: JSON }";
    let runner = module(sdl)
        .field("Query.echo", echo())
        .value("Query.source", json!({"s": "src"}))
        .field("Query.result", result.selecting("Query", object, query, &variables).unwrap())
        .engine();
    let expected = json!([{"arg": {"a": "in"}, "obj": {"nested": {"s": "src"}}}, {"query": {"s": "src"}}]);
    runner.assert_data(r#"{ result(arg: {a: "in"}) }"#, json!({"result": expected})).await;
}

#[tokio::test]
async fn a_failed_source_fails_the_field_before_its_value_is_used() {
    let echoed = Arc::new(Mutex::new(Vec::new()));
    let received = echoed.clone();
    let consumer = Resolver::new(move |call| {
        received.lock().unwrap().push(call.args.clone());
        std::future::ready(call.args.json("value"))
    });
    let failing = |_| async move { Err::<Value, _>(failure("source failed")) };
    let result = Resolver::new(|call| async move { call.object.json("echo") });
    let selections = "o: source echo(value: {a: $v})";
    let runner = module("extend type Query { result: JSON, echo(value: JSON): JSON, source: JSON }")
        .field("Query.source", Resolver::new(failing))
        .field("Query.echo", consumer)
        .field("Query.result", result.selecting("Query", selections, "", &[object_field("v", "o")]).unwrap())
        .engine();
    let result = runner.run("{ result }").await;
    assert_eq!((json!({"result": null}), vec!["/result".to_owned()]), (data(&result), error_paths(&result)));
    assert!(echoed.lock().unwrap().is_empty());
}

fn secrets() -> Module {
    let sdl = "directive @bypassPolicyCheck on FIELD
        type Vault { code: String }
        extend type Query { secret: String vault: Vault echo(value: String): String derived: String }";
    let checker = || Checker::denying("permission denied").bypassed_by("bypassPolicyCheck");
    module(sdl)
        .value("Query.secret", json!("classified"))
        .object("Query.vault", json!({"code": "classified"}))
        .checker("Query.secret", checker())
        .checker("Query.vault", checker())
        .field("Query.echo", echo())
}

#[tokio::test]
async fn variables_do_not_expose_what_a_checker_denies() {
    for (source, path, is_allowed) in [
        ("s: secret", "s", false),
        ("s: vault { code }", "s.code", false),
        ("s: secret @bypassPolicyCheck", "s", true),
        ("s: vault @bypassPolicyCheck { code }", "s.code", true),
    ] {
        let derived = || Resolver::new(|call| async move { call.object.json("echo") });
        let from_object = format!("{source} echo(value: $code)");
        for derived in [
            derived().selecting("Query", &from_object, "", &[object_field("code", path)]),
            derived().selecting("Query", "echo(value: $code)", source, &[query_field("code", path)]),
        ] {
            let result = secrets().field("Query.derived", derived.unwrap()).engine().run("{ derived }").await;
            let expected = if is_allowed { json!("classified") } else { json!(null) };
            assert_eq!(json!({"derived": expected}), data(&result), "{source}: {:?}", errors(&result));
            assert_eq!(!is_allowed, errors(&result).iter().any(|error| error.contains("permission denied")));
        }
    }
}

const BRANCHES: &str = "type Branch { value: Int! consume(value: Int!): JSON! }
    type Parent { shared: Branch! child: Child! result: JSON! }
    type Child { parent: Parent @parent result: JSON! }
    extend type Query { a: Branch! b: Branch! branch(id: Int!): Branch! parents: [Parent!]! result: JSON! ids: Int! }";

/// A module whose `Branch.consume` gives its own value and the one from its argument.
fn branches() -> (Arc<Mutex<Vec<Value>>>, Module) {
    let consumed = Arc::new(Mutex::new(Vec::new()));
    let received = consumed.clone();
    let consume = Resolver::new(move |call| {
        let received = received.clone();
        async move {
            tokio::task::yield_now().await;
            let values = json!([call.object.int("value")?, call.args.int("value")?]);
            received.lock().unwrap().push(values.clone());
            Ok(values)
        }
    });
    (consumed, module(BRANCHES).field("Branch.consume", consume.object(required("Branch", "value"))))
}

#[tokio::test]
async fn the_source_and_the_use_can_share_an_object() {
    let (consumed, module) = branches();
    let slow = Resolver::new(|_| async move {
        tokio::task::yield_now().await;
        Ok(json!(9))
    });
    let result = read_child("a", "consume");
    let selections = "a { consume(value: $v) value }";
    let runner = module
        .object("Query.a", json!({}))
        .field("Branch.value", slow)
        .field("Query.result", result.selecting("Query", selections, "", &[object_field("v", "a.value")]).unwrap())
        .engine();
    runner.assert_data("{ result }", json!({"result": [9, 9]})).await;
    assert_eq!(vec![json!([9, 9])], *consumed.lock().unwrap());
}

/// The field `ids` needs the object in which its value is used.
#[tokio::test]
async fn a_source_can_require_the_object_of_the_use() {
    let (_, module) = branches();
    let result = read_child("a", "consume");
    let selections = "ids a { consume(value: $ids) }";
    let runner = module
        .object("Query.a", json!({"value": 9}))
        .field("Query.ids", read_child("a", "value").object(required("Query", "a { value }")))
        .field("Query.result", result.selecting("Query", selections, "", &[object_field("ids", "ids")]).unwrap())
        .engine();
    runner.assert_data("{ result }", json!({"result": [9, 9]})).await;
}

#[tokio::test]
async fn objects_can_use_the_values_of_each_other() {
    let (consumed, module) = branches();
    let selections = "a { consume(value: $right) value } b { consume(value: $left) value }";
    let both = Resolver::new(|call| async move {
        Ok(json!([child(&call.object, "a")?.json("consume")?, child(&call.object, "b")?.json("consume")?]))
    });
    let variables = [object_field("left", "a.value"), object_field("right", "b.value")];
    let runner = module
        .object("Query.a", json!({"value": 3}))
        .object("Query.b", json!({"value": 7}))
        .field("Query.result", both.selecting("Query", selections, "", &variables).unwrap())
        .engine();
    runner.assert_data("{ result }", json!({"result": [[3, 7], [7, 3]]})).await;
    assert_eq!(2, consumed.lock().unwrap().len());
}

#[tokio::test]
async fn objects_with_other_arguments_are_separate() {
    for (consumer, key, expected) in [
        ("branch(id: 2) { consume(value: $v) }", "consume", json!([20, 10])),
        ("branch(id: $v) { value }", "value", json!(100)),
    ] {
        let selections = format!("consumer: {consumer} provider: branch(id: 1) {{ value }}");
        let branch = |call: Call| async move {
            tokio::task::yield_now().await;
            Ok(call.new_object("Branch", json!({"value": call.args.int("id")? * 10})))
        };
        let variables = [object_field("v", "provider.value")];
        let result = read_child("consumer", key).selecting("Query", &selections, "", &variables).unwrap();
        let runner = branches().1.field("Query.branch", Resolver::new(branch)).field("Query.result", result).engine();
        runner.assert_data("{ result }", json!({"result": expected})).await;
    }
}

#[tokio::test]
async fn each_parent_has_its_own_variables() {
    let (consumed, module) = branches();
    let parent = |value| object(&module.schema, "Parent", json!({"shared": {"value": value}})).into();
    let parents = vec![parent(3), parent(7)];
    let result = read_child("shared", "consume");
    let selections = "shared { consume(value: $v) value }";
    let runner = module
        .value("Query.parents", parents)
        .object("Parent.child", json!({}))
        .field(
            "Parent.result",
            result.selecting("Parent", selections, "", &[object_field("v", "shared.value")]).unwrap(),
        )
        .field("Child.result", read_child("parent", "result").object(required("Child", "parent { result }")))
        .engine();
    let expected = json!({"parents": [{"child": {"result": [3, 3]}}, {"child": {"result": [7, 7]}}]});
    runner.assert_data("{ parents { child { result } } }", expected).await;
    assert_eq!(2, consumed.lock().unwrap().len());
}

#[test]
fn invalid_variables_are_refused() {
    let refuse = |object: &str, query: &str, variables: &[SelectionSetVariable]| {
        let result = Resolver::value(json!(0)).selecting("Query", object, query, variables);
        result.err().expect("an error").to_string()
    };
    let cycle = [object_field("a", "y"), object_field("b", "x")];
    for (error, message) in [
        (refuse("x(a: $a) { w }", "", &[object_field("a", "x.w")]), "Detected cycle for variable"),
        (refuse("x(a: $a)", "", &[object_field("a", "x")]), "Detected cycle for variable"),
        (refuse("x(a: $a) y(b: $b)", "", &cycle), "Detected cycle for variable"),
        (refuse("", "y(b: $b)", &[query_field("b", "invalidField")]), "No selections found for path"),
        (refuse("w", "w", &[object_field("name", "w"), query_field("name", "w")]), "duplicate bindings"),
        (refuse("", "w", &[argument("name", "a"), query_field("name", "w")]), "duplicate bindings"),
    ] {
        assert!(error.contains(message), "{error}");
    }
}

/// Objects of a list share what a resolver sees of its selections, but not if they have other variables.
#[tokio::test]
async fn a_resolver_sees_the_variables_of_its_own_object() {
    let sdl =
        "extend type Query { items: [Item] } type Item { x: JSON inner: Inner z: Int } type Inner { y(b: Int): JSON }";
    let x = Resolver::new(|call| async move { child(&call.object, "inner")?.json("y") });
    let inner = Resolver::new(|call| async move {
        let arguments = call.selections.unwrap().arguments_of_selection("Inner", "y")?;
        Ok(json!({"y": arguments.map(|arguments| Value::Object((*arguments).clone()))}))
    });
    let runner = module(sdl)
        .value("Query.items", json!([{"z": 1}, {"z": 2}, {"z": 3}]))
        .field("Item.x", x.selecting("Item", "inner { y(b: $v) } z", "", &[object_field("v", "z")]).unwrap())
        .field("Item.inner", inner)
        .engine();
    let expected = json!({"items": [{"x": {"b": 1}}, {"x": {"b": 2}}, {"x": {"b": 3}}]});
    runner.assert_data("{ items { x } }", expected).await;
}

#[tokio::test]
async fn a_null_becomes_the_whole_list() {
    for (value, expected) in [(json!(null), json!(null)), (json!(3), json!([3]))] {
        let x = Resolver::new(|call| async move { call.object.json("y") })
            .selecting("Query", "y(b: $v) z", "", &[object_field("v", "z")])
            .unwrap();
        let runner = module("extend type Query { x: JSON y(b: [Int!]): JSON z: Int }")
            .field("Query.y", Resolver::new(|call| async move { call.args.json("b") }))
            .value("Query.z", value)
            .field("Query.x", x)
            .engine();
        runner.assert_data("{ x }", json!({ "x": expected })).await;
    }
}

/// The variables of each object are its own if one of them comes from a field, and the others are copied for it.
#[tokio::test]
async fn copies_of_arguments_are_limited() {
    let sdl =
        "extend type Query { items: [Item] y(b: Int, text: String): Int } type Item { w: Int x(text: String): Int }";
    let variables = [object_field("v", "w"), argument("text", "text")];
    let run = |objects: usize| {
        let x = one().selecting("Item", "w", "y(b: $v, text: $text)", &variables).unwrap();
        let engine = module(sdl)
            .field(
                "Query.items",
                Resolver::new(move |call| async move {
                    Ok((0..objects).map(|i| call.new_object("Item", json!({ "w": i }))).collect::<Vec<_>>())
                }),
            )
            .field("Query.y", one())
            .field("Item.x", x)
            .config(|c| c.query_limits.max_argument_bytes = 10_000)
            .engine();
        async move {
            errors(
                &engine
                    .run_with("query($t: String) { items { x(text: $t) } }", json!({ "t": "x".repeat(1_000) }))
                    .await,
            )
        }
    };
    assert_eq!(Vec::<String>::new(), run(4).await);
    let errors = run(100).await;
    assert!(errors[0].contains("copy more than 10000 bytes of arguments"), "{errors:?}");
}
