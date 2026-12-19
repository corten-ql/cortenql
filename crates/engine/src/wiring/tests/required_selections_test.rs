//! Kotlin: `RequiredSelectionsContract`, without the tests of selective resolvers.
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use serde_json::{json, Value};

use super::harness::*;

/// Counts its calls.
fn counting(value: Value) -> (Arc<AtomicUsize>, Resolver) {
    let count = Arc::new(AtomicUsize::new(0));
    let calls = count.clone();
    let resolver = Resolver::new(move |_| {
        calls.fetch_add(1, Ordering::SeqCst);
        std::future::ready(Ok(value.clone()))
    });
    (count, resolver)
}
/// Gives the field of the required object or query selections.
fn read_object(selections: &str, key: &'static str) -> Resolver {
    Resolver::new(move |call| async move { call.object.json(key) }).object(required("Query", selections))
}
fn read_query(selections: &str, key: &'static str) -> Resolver {
    Resolver::new(move |call| async move { call.query.json(key) }).query(required("Query", selections))
}

#[tokio::test]
async fn selections_have_aliases_arguments_and_fragments() {
    let sdl = "extend type Query { foo: Int bar(x: Int = 3): Int }";
    for (selections, key, expected) in [
        ("bar", "bar", 15),
        ("aliased: bar", "aliased", 15),
        ("bar(x: 4)", "bar", 20),
        ("aliased: bar(x: 4)", "aliased", 20),
        ("b1: bar(x: 1), b2: bar(x: 2)", "b2", 10),
        ("fragment _ on Query { bar }", "bar", 15),
        ("... { bar }", "bar", 15),
        ("... on Query { bar }", "bar", 15),
        (
            "fragment F on Query { bar }
            fragment Main on Query {
                bar aliased: bar ... { bar ... { bar ...F } } ... on Query { bar ... on Query { bar ...F } } ...F
            }",
            "aliased",
            15,
        ),
    ] {
        for resolver in [read_object(selections, key), read_query(selections, key)] {
            let runner = module(sdl)
                .field("Query.bar", Resolver::new(|call| async move { Ok(json!(call.args.int("x")? * 5)) }))
                .field("Query.foo", resolver)
                .engine();
            runner.assert_data("{ foo }", json!({"foo": expected})).await;
            runner.assert_data("{ foo bar }", json!({"foo": expected, "bar": 15})).await;
        }
    }
}

#[tokio::test]
async fn selections_reach_into_objects() {
    let nested = Resolver::new(|call| async move { child(&call.object, "aliasedBar")?.json("aliasedValue") });
    let runner = module("extend type Query { text: String, bar: Bar } type Bar { value: String }")
        .object("Query.bar", json!({"value": "B"}))
        .field("Query.text", nested.object(required("Query", "aliasedBar: bar { aliasedValue: value }")))
        .engine();
    runner.assert_data("{ text }", json!({"text": "B"})).await;
}

#[tokio::test]
async fn required_fields_are_resolved_once_and_can_require_others() {
    let (count, base) = counting(json!(5));
    let runner = module("extend type Query { foo: Int, bar: Int, baz: Int, both: Int }")
        .field("Query.baz", base)
        .field("Query.bar", read_query("baz", "baz"))
        .field("Query.foo", read_object("bar", "bar"))
        .field(
            "Query.both",
            Resolver::new(|call| async move { Ok(json!(call.object.int("bar")? * call.object.int("baz")?)) })
                .object(required("Query", "bar baz")),
        )
        .engine();
    runner.assert_data("{ foo bar baz both }", json!({"foo": 5, "bar": 5, "baz": 5, "both": 25})).await;
    assert_eq!(1, count.load(Ordering::SeqCst));
}

#[tokio::test]
async fn object_and_query_selections_are_used_together() {
    let y = Resolver::new(|call| async move {
        Ok(json!(format!("{} item with value {}", call.query.text("globalConfig")?, call.object.int("x")?)))
    });
    let runner = module("extend type Query { globalConfig: String, baz: Baz } type Baz { x: Int, y: String }")
        .value("Query.globalConfig", json!("Premium"))
        .object("Query.baz", json!({"x": 100}))
        .field("Baz.y", y.object(required("Baz", "x")).query(required("Query", "globalConfig")))
        .engine();
    runner.assert_data("{ baz { y } }", json!({"baz": {"y": "Premium item with value 100"}})).await;
}

#[tokio::test]
async fn a_required_null_is_null() {
    let runner = module("extend type Query { optional: String, result: Boolean }")
        .value("Query.optional", json!(null))
        .field(
            "Query.result",
            Resolver::new(|call| async move { Ok(json!(call.query.json("optional")?.is_null())) })
                .query(required("Query", "optional")),
        )
        .engine();
    runner.assert_data("{ result }", json!({"result": true})).await;
}

#[tokio::test]
async fn fragments_can_have_repeated_directives() {
    let selections = |alias: &str, x: i64| {
        let text = format!(
            r#"fragment Main on Query @metadata(id: "first") @metadata(id: "second") {{ ...Input }}
            fragment Input on Query @metadata(id: "input") {{ {alias}: source(x: {x}) }}"#
        );
        required("Query", &text)
    };
    let sdl = "directive @metadata(id: String!) repeatable on FRAGMENT_DEFINITION
        extend type Query { source(x: Int!): Int result: Int }";
    let result = Resolver::new(|call| async move { Ok(json!(call.object.int("a")? + call.query.int("b")?)) });
    let runner = module(sdl)
        .field("Query.source", Resolver::new(|call| async move { call.args.json("x") }))
        .field("Query.result", result.object(selections("a", 9)).query(selections("b", 4)))
        .engine();
    runner.assert_data("{ result }", json!({"result": 13})).await;
}

/// The fragment of the required selections is not that of the operation, which has the same name.
#[tokio::test]
async fn fragments_of_required_selections_are_separate_from_those_of_the_operation() {
    let container = Resolver::new(|call| async move {
        let excluded = call.selections.as_ref().unwrap().conditionally_excluded_result_keys();
        Ok(call.new_object("Container", json!({"value": if excluded.contains("rssOnly") { 1 } else { 2 }})))
    });
    let result = Resolver::new(|call| async move { child(&call.object, "container")?.json("value") });
    let selections = "fragment Main on Query { container { value ...Shared @skip(if: true) } }
        fragment Shared on Container { rssOnly }";
    let runner =
        module("extend type Query { container: Container! result: Int! } type Container { value: Int! rssOnly: Int }")
            .field("Query.container", container)
            .field("Query.result", result.object(required("Query", selections)))
            .engine();
    runner.assert_data("{ ...Shared } fragment Shared on Query { result }", json!({"result": 1})).await;
}

/// Reads the keys of the object in `item`, with null for what was excluded.
fn read_item(selections: &str, keys: &'static [&'static str], variables: Value) -> Resolver {
    let names: Vec<String> = map(variables.clone()).keys().cloned().collect();
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    let mut selections = required("Query", selections);
    if !names.is_empty() {
        selections = selections.variables(&names, move |_| Ok(variables.clone()));
    }
    let read = move |call: Call| async move {
        let item = child(&call.object, "item")?;
        let values = keys.iter().map(|key| Ok(item.get_or_null(key)?.to_json().unwrap()));
        Ok(json!(values.collect::<Outcome<Vec<Value>>>()?))
    };
    Resolver::new(read).object(selections)
}

#[tokio::test]
async fn excluded_selections_are_read_as_null() {
    let both = &["kept", "guarded"];
    for (selections, keys, variables, expected) in [
        ("item { kept guarded @include(if: $v) }", &both[..], json!({"v": false}), json!(["kept", null])),
        ("item { kept guarded @skip(if: $v) }", &both[..], json!({"v": true}), json!(["kept", null])),
        ("item { kept guarded @skip(if: $v) }", &both[..], json!({"v": false}), json!(["kept", "guarded"])),
        ("item { kept guarded @include(if: false) }", &both[..], json!({}), json!(["kept", null])),
        (
            "item { kept guarded @include(if: $v) ... on Item { guarded } }",
            &both[..],
            json!({"v": false}),
            json!(["kept", "guarded"]),
        ),
        ("item { guarded @skip(if: $v) }", &both[1..], json!({"v": true}), json!([null])),
        ("item { guarded @include(if: false) }", &both[1..], json!({}), json!([null])),
    ] {
        let sdl = "extend type Query { item: Item read: [String] } type Item { kept: String guarded: String }";
        let runner = module(sdl)
            .object("Query.item", json!({"kept": "kept"}))
            .value("Item.guarded", json!("guarded"))
            .field("Query.read", read_item(selections, keys, variables.clone()))
            .engine();
        let result = runner.run("{ read }").await;
        assert_eq!((json!({"read": expected}), vec![]), (data(&result), errors(&result)), "{selections} {variables}");
    }
}

/// Each item decides with its own variable.
#[tokio::test]
async fn conditions_use_the_variables_of_the_item() {
    let sdl = "extend type Query { items: [Item!]! }
        type Item { include: Boolean! selected: String summary: String }";
    let (count, selected) = counting(json!("selected"));
    let summary = Resolver::new(|call| async move {
        let selected = call.object.get_or_null("selected")?.to_json().unwrap();
        Ok(if selected.is_null() { json!("skipped") } else { selected })
    });
    let selections = required("Item", "include selected @include(if: $include)").variables_async(
        &["include"],
        Some(required("Item", "include")),
        |variables, _| async move { Ok(json!({"include": variables.object_data.fetch("include").await?.to_json()})) },
    );
    let module = module(sdl);
    let items: Vec<_> =
        [true, false].map(|include| object(&module.schema, "Item", json!({"include": include})).into()).to_vec();
    let runner = module
        .value("Query.items", items)
        .field("Item.selected", selected)
        .field("Item.summary", summary.object(selections))
        .engine();
    let expected = json!({"items": [{"summary": "selected"}, {"summary": "skipped"}]});
    runner.assert_data("{ items { summary } }", expected).await;
    assert_eq!(1, count.load(Ordering::SeqCst));
}

fn company(user_fields: &str) -> Module {
    let sdl = format!(
        "extend type Query {{ company: Company }}
        type Company {{ companyName: String, locale: String!, name(locale: String): String, user: User }}
        type User {{ parent: Company @parent, {user_fields} }}"
    );
    let name = |call: Call| async move { Ok(json!(format!("Airbnb-{}", call.args.text("locale")?))) };
    module(&sdl)
        .object("Query.company", json!({"companyName": "Airbnb"}))
        .value("Company.locale", json!("fr"))
        .field("Company.name", Resolver::new(name))
}

#[tokio::test]
async fn variables_can_come_from_parent_fields() {
    let locale = |resolved: crate::api::variables_resolver::ResolveContext, _| async move {
        let parent = resolved.object_data.get("parent")?;
        let crate::api::engine_value::EngineValue::Object(parent) = parent else { panic!("{parent:?}") };
        Ok(json!({"locale": parent.fetch("locale").await?.to_json()}))
    };
    let selections = required("User", "parent { name(locale: $locale) }").variables_async(
        &["locale"],
        Some(required("User", "parent { locale }")),
        locale,
    );
    let localized = Resolver::new(|call| async move { child(&call.object, "parent")?.json("name") });
    let runner = company("localized: String")
        .object("Company.user", json!({}))
        .field("User.localized", localized.object(selections))
        .engine();
    let expected = json!({"company": {"user": {"localized": "Airbnb-fr"}}});
    runner.assert_data("{ company { user { localized } } }", expected).await;
}

#[tokio::test]
async fn a_checker_selects_a_field_whose_resolver_reads_the_parent() {
    let names = Arc::new(Mutex::new(Vec::new()));
    let checked = names.clone();
    let checker = Checker::new(move |_, data| {
        checked.lock().unwrap().push(data["company"].text("parentName")?);
        Ok(())
    });
    let parent_name = Resolver::new(|call| async move { child(&call.object, "parent")?.json("companyName") });
    let runner = company("parentName: String, profile: String")
        .object("Company.user", json!({}))
        .field("User.parentName", parent_name.object(required("User", "parent { companyName }")))
        .value("User.profile", json!("allowed"))
        .checker("User.profile", checker.requiring("company", required("User", "parentName")))
        .engine();
    let expected = json!({"company": {"user": {"profile": "allowed"}}});
    runner.assert_data("{ company { user { profile } } }", expected).await;
    assert_eq!(vec!["Airbnb"], *names.lock().unwrap());
}

/// `Foo` is not a `Bar`, so nothing is selected on it.
#[tokio::test]
async fn fragments_on_another_implementation_select_nothing() {
    let foo = Resolver::new(|call| async move {
        let node = child(&call.object, "node")?;
        assert_eq!(Some(Value::Null), node.get_or_null("id")?.to_json());
        Ok(call.node("Foo", "foo"))
    });
    let selections = r#"fragment Main on Query { node(id: "Rm9vOlQrZw==") { ...BarFields } }
        fragment BarFields on Bar { ... on Node { id } }"#;
    let node = |type_name: &'static str| {
        NodeResolver::new(move |selector, context| async move {
            Ok(object(context.full_schema(), type_name, json!({"id": selector.id})))
        })
    };
    let sdl = "extend type Query { foo: Foo }
        type Foo implements Node { id: ID! }
        type Bar implements Node { id: ID! }";
    let runner = module(sdl)
        .field("Query.foo", foo.object(required("Query", selections)))
        .node("Foo", node("Foo"))
        .node("Bar", node("Bar"))
        .engine();
    runner.assert_data("{ foo { __typename } }", json!({"foo": {"__typename": "Foo"}})).await;
}

/// Ported from ViaductExecutionStrategyChildPlanTest.kt. What a checker requires on one type is not fetched for
/// objects of another one, whether the interfaces on the way there are wider or narrower.
#[tokio::test]
async fn required_fields_are_only_fetched_on_the_type_that_needs_them() {
    let sdl = "extend type Query { entity(asUser: Boolean!): Entity! }
        interface Entity { id: ID! name: String }
        interface Verified implements Entity { id: ID! name: String restricted: String }
        type User implements Verified & Entity { id: ID! name: String restricted: String }
        type Admin implements Entity { id: ID! name: String }";
    let fetched = Arc::new(Mutex::new(Vec::new()));
    let id = |type_name: &'static str| {
        let fetched = fetched.clone();
        Resolver::new(move |_| {
            fetched.lock().unwrap().push(type_name);
            async move { Ok(json!(type_name)) }
        })
    };
    let entity = Resolver::new(|call: Call| async move {
        Ok(match call.args["asUser"] == json!(true) {
            true => call.new_object("User", json!({"name": "a user", "restricted": "secret"})),
            false => call.new_object("Admin", json!({"name": "an admin"})),
        })
    });
    let is_user = Checker::new(|_, data| {
        assert_eq!("User", data["key"].text("id")?);
        Ok(())
    });
    let runner = module(sdl)
        .field("Query.entity", entity)
        .field("User.id", id("User"))
        .field("Admin.id", id("Admin"))
        .checker("User.restricted", is_user.requiring("key", required("User", "id")))
        .engine();
    let narrow = "... on Verified { restricted }";
    let wide = "... on Verified { ... on Entity { ... on Verified { restricted } } }";
    for (selections, as_user, expected, expected_fetched) in [
        (narrow, true, json!({"restricted": "secret"}), &["User"][..]),
        (narrow, false, json!({}), &[]),
        (wide, true, json!({"restricted": "secret"}), &["User"]),
        (wide, false, json!({}), &[]),
    ] {
        let query = format!("{{ entity(asUser: {as_user}) {{ {selections} }} }}");
        runner.assert_data(&query, json!({"entity": expected})).await;
        assert_eq!(expected_fetched, std::mem::take(&mut *fetched.lock().unwrap()), "{query}");
    }
}

/// The selections on `Bar` in `Foo.x` can never apply, so this is not a cycle.
#[tokio::test]
async fn impossible_fragments_do_not_make_a_cycle() {
    let sdl = "extend type Query { trigger: Int bar1: Node }
        extend interface Node { x: Int }
        type Foo implements Node { id: ID! x: Int }
        type Bar implements Node { id: ID! x: Int y: Int foo: Foo }";
    let gate = required("Foo", "... on Node @include(if: $gate) { ... on Bar { y } }").variables_async(
        &["gate"],
        Some(required("Query", "bar1 { __typename }")),
        |variables, _| async move {
            variables.object_data.fetch("bar1").await?;
            Ok(json!({"gate": true}))
        },
    );
    let trigger = Resolver::new(|call| async move { child(&call.query, "bar1")?.json("y") });
    let y = Resolver::new(|call| async move { child(&call.object, "foo")?.json("x") });
    let runner = module(sdl)
        .without_builtin_resolvers()
        .field("Query.trigger", trigger.query(required("Query", "bar1 { x, ... on Bar { y } }")))
        .field("Query.bar1", Resolver::new(|call| async move { Ok(call.node("Bar", "QmFyOjE=")) }))
        .field("Foo.x", Resolver::value(json!(1)).object(gate))
        .field("Bar.y", y.object(required("Bar", "foo { x }")))
        .object("Bar.foo", json!({}))
        .node("Bar", NodeResolver::new(|_, context| async move { Ok(object(context.full_schema(), "Bar", json!({}))) }))
        .engine();
    runner.assert_data("{ trigger }", json!({"trigger": 1})).await;
}

#[tokio::test]
async fn checkers_can_require_each_others_fields() {
    let runner = module("extend type Query { a: Int, b: Int }")
        .value("Query.a", json!(1))
        .value("Query.b", json!(2))
        .checker("Query.a", Checker::allowing().requiring("deps", required("Query", "depB: b")))
        .checker("Query.b", Checker::allowing().requiring("deps", required("Query", "depA: a")))
        .engine();
    runner.assert_data("{ a b }", json!({"a": 1, "b": 2})).await;
}

/// `Query.b` is only needed for the variable.
#[tokio::test]
async fn a_repeated_fragment_with_a_condition_has_its_variable() {
    let skip = required(
        "Query",
        "fragment Main on Query { ...Fields @skip(if: $skip) ...Fields } fragment Fields on Query { c }",
    )
    .variables_async(&["skip"], Some(required("Query", "b")), |variables, _| async move {
        Ok(json!({"skip": variables.object_data.fetch("b").await?.to_json() == Some(json!(1))}))
    });
    let runner = module("extend type Query { a: Int, b: Int, c: Int }")
        .value("Query.b", json!(1))
        .value("Query.c", json!(3))
        .field("Query.a", Resolver::new(|call| async move { call.query.json("c") }).query(skip))
        .engine();
    runner.assert_data("{ a }", json!({"a": 3})).await;
}
