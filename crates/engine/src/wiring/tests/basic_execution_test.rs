//! Kotlin: `BasicFeatureExecutionContract`.
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use serde_json::json;

use super::harness::*;
use crate::api::engine_value::EngineValue;

fn resolver_module() -> Module {
    module("extend type Query { hello: String number: Int withArgs(name: String!): String }")
        .value("Query.hello", json!("world"))
        .value("Query.number", json!(42))
        .field(
            "Query.withArgs",
            Resolver::new(|call| async move { Ok(json!(format!("Hello, {}!", call.args.text("name")?))) }),
        )
}

#[tokio::test]
async fn introspection_fields_keep_their_aliases() {
    let query = r#"{ schema: __schema { queryType { name } } type: __type(name: "Query") { name } }"#;
    let expected = json!({"schema": {"queryType": {"name": "Query"}}, "type": {"name": "Query"}});
    resolver_module().engine().assert_data(query, expected).await;
}

#[tokio::test]
async fn an_argument_that_is_null_fails_only_its_field() {
    let query = "query($name: String = \"Alice\") { hello withArgs(name: $name) number }";
    let result = resolver_module().engine().run_with(query, json!({"name": null})).await;
    assert_eq!(json!({"hello": "world", "withArgs": null, "number": 42}), data(&result));
    assert_eq!(vec!["/withArgs"], error_paths(&result));
    assert!(result.errors[0].message.ends_with("Argument 'name' has coerced Null value for NonNull type 'String!'"));
}

#[tokio::test]
async fn json_scalars_keep_nested_values() {
    let value = json!({"items": [1, null, {"nested": [true, "value"]}]});
    let runner = module("extend type Query { json: JSON }").value("Query.json", value.clone()).engine();
    runner.assert_data("{ alias: json }", json!({"alias": value})).await;
}

#[tokio::test]
async fn a_null_in_a_list_goes_up_to_the_nearest_nullable_value() {
    let sdl = "extend type Query { nullableItems: [Item] requiredItems: [Item!] sibling: String }
        type Item { fail: Boolean value: String! }";
    let module = module(sdl);
    let items = || [false, true].map(|fail| object(&module.schema, "Item", json!({"fail": fail})).into()).to_vec();
    let (nullable, required_items) = (items(), items());
    let runner = module
        .value("Query.nullableItems", nullable)
        .value("Query.requiredItems", required_items)
        .value("Query.sibling", json!("survives"))
        .field(
            "Item.value",
            Resolver::new(|call| async move {
                Ok(if call.object.json("fail")? == json!(true) { json!(null) } else { json!("ok") })
            })
            .object(required("Item", "fail")),
        )
        .engine();
    let result = runner.run("{ nullableItems { value } requiredItems { value } sibling }").await;
    let expected = json!({"nullableItems": [{"value": "ok"}, null], "requiredItems": null, "sibling": "survives"});
    assert_eq!(expected, data(&result));
    let mut paths = error_paths(&result);
    paths.sort();
    assert_eq!(vec!["/nullableItems[1]/value", "/requiredItems[1]/value"], paths);
}

/// Fragments that each spread the next one twice, down to one with fields.
fn diamonds(guard: &str) -> String {
    let part = |i| format!("fragment Part{i} on Query {{ ...Part{0} {guard} ...Part{0} {guard} }}\n", i + 1);
    (0..12).map(part).collect::<String>() + r#"fragment Part12 on Query { alias: hello withArgs(name: "Alice") }"#
}

#[tokio::test]
async fn shared_fragments_are_used_after_an_excluded_spread() {
    let query = format!("query {{ ...Part0 @skip(if: true) ...Part0 }}\n{}", diamonds(""));
    let expected = json!({"alias": "world", "withArgs": "Hello, Alice!"});
    // Written out, these are 16,384 fields.
    let module = resolver_module().config(|config| config.query_limits.max_fields = usize::MAX);
    module.engine().assert_data(&query, expected).await;
}

#[tokio::test]
async fn shared_fragments_keep_repeated_variable_guards() {
    let runner = resolver_module().engine();
    for directive in ["include", "skip"] {
        let guards = diamonds(&format!("@{directive}(if: $visible)"));
        for visible in [false, true] {
            let query = format!("query($visible: Boolean!) {{ number ...Part0 }}\n{guards}");
            let result = runner.run_with(&query, json!({"visible": visible})).await;
            let expected = if visible == (directive == "include") {
                json!({"number": 42, "alias": "world", "withArgs": "Hello, Alice!"})
            } else {
                json!({"number": 42})
            };
            assert_eq!((Vec::new(), expected), (errors(&result), data(&result)), "{directive} {visible}");
        }
    }
}

#[tokio::test]
async fn resolvers_give_values_and_read_arguments() {
    let expected = json!({"hello": "world", "number": 42, "withArgs": "Hello, Alice!"});
    resolver_module().engine().assert_data(r#"{ hello number withArgs(name: "Alice") }"#, expected).await;
}

#[tokio::test]
async fn a_resolver_below_the_root_reads_query_selections() {
    let runner = module("extend type Query { one: Int twoContainer: TwoContainer } type TwoContainer { two: Int }")
        .value("Query.one", json!(1))
        .object("Query.twoContainer", json!({}))
        .field(
            "TwoContainer.two",
            Resolver::new(|call| async move { Ok(json!(call.query.int("one")? + 1)) }).query(required("Query", "one")),
        )
        .engine();
    runner.assert_data("{ twoContainer { two } }", json!({"twoContainer": {"two": 2}})).await;
}

#[tokio::test]
async fn a_checker_runs_with_and_without_required_selections() {
    for requires in [true, false] {
        let calls = Arc::new(AtomicUsize::new(0));
        let counter = calls.clone();
        let mut checker = Checker::new(move |_, data| {
            counter.fetch_add(1, Ordering::SeqCst);
            assert_eq!(requires, data.contains_key("key"));
            Ok(())
        });
        if requires {
            checker = checker.requiring("key", required("Query", "fragment _ on Query { secureField }"));
        }
        let runner = module("extend type Query { secureField: String }")
            .value("Query.secureField", json!("secure data"))
            .checker("Query.secureField", checker)
            .engine();
        runner.assert_data("{ secureField }", json!({"secureField": "secure data"})).await;
        assert_eq!(1, calls.load(Ordering::SeqCst));
    }
}

#[tokio::test]
async fn a_node_resolver_gives_the_fields_of_a_node() {
    let runner = module("type TestNode implements Node { id: ID! name: String }")
        .without_builtin_resolvers()
        .field("Query.node", Resolver::new(|call| async move { Ok(call.node("TestNode", "123")) }))
        .node(
            "TestNode",
            NodeResolver::new(|selector, context| async move {
                let fields = json!({"id": selector.id, "name": format!("Test Node {}", selector.id)});
                Ok(object(context.full_schema(), "TestNode", fields))
            }),
        )
        .engine();
    let expected = json!({"node": {"id": "123", "name": "Test Node 123"}});
    runner.assert_data("{ node(id: 123) { id ... on TestNode { name } } }", expected).await;
}

#[tokio::test]
async fn resolvers_use_object_selections_and_variables() {
    let sdl = "extend type Query { hello: String world: String greeting: String calc(n: Int): Int answer: Int }";
    let greeting = |call: Call| async move {
        Ok(json!(format!("{}, {}!", call.object.text("hello")?, call.object.text("world")?)))
    };
    let answer = required("Query", "calc(n: $v)").variables(&["v"], |_| Ok(json!({"v": 41})));
    let runner = module(sdl)
        .value("Query.hello", json!("Hello"))
        .value("Query.world", json!("World"))
        .field("Query.greeting", Resolver::new(greeting).object(required("Query", "hello world")))
        .field("Query.calc", Resolver::new(|call| async move { Ok(json!(call.args.int("n")? + 1)) }))
        .field("Query.answer", Resolver::new(|call| async move { call.object.json("calc") }).object(answer))
        .checker("Query.answer", Checker::allowing())
        .engine();
    runner.assert_data("{ answer greeting }", json!({"answer": 42, "greeting": "Hello, World!"})).await;
}

/// Execution on one stack would overflow it, which ends the process. A thread of Tokio has 2 MiB.
#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn deeply_nested_objects_and_lists() {
    const DEPTH: usize = 200;
    let next = || {
        Resolver::new(|call: Call| async move {
            tokio::task::yield_now().await;
            Ok(EngineValue::List(vec![call.new_object("Item", json!({"leaf": 1}))].into()))
        })
    };
    let runner = module("extend type Query { next: [Item] } type Item { leaf: Int next: [Item] }")
        .field("Query.next", next())
        .field("Item.next", next())
        .engine();
    let query = format!("{}{{ leaf }}{}", "{ next ".repeat(DEPTH), " }".repeat(DEPTH));
    let result = tokio::spawn(async move { runner.run(&query).await }).await.unwrap();
    assert!(errors(&result).is_empty());
    let mut value = &data(&result);
    for _ in 0..DEPTH {
        value = &value["next"][0];
    }
    assert_eq!(&json!({"leaf": 1}), value);
}
