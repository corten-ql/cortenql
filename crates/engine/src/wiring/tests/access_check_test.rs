//! Kotlin: `AccessCheckExecutionContract`.
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use apollo_compiler::schema::ObjectType;
use apollo_compiler::Node;
use cortenql_errors::exceptions::InternalError;
use cortenql_errors::throwable::Throwable;
use futures_util::future::{ready, BoxFuture, FutureExt};
use serde_json::{json, Value};

use super::harness::*;
use crate::api::engine_object_data::{EngineObject, EngineObjectData};
use crate::api::engine_value::EngineValue;
use crate::api::error_reporter::Metadata;
use crate::api::resolver_error::GraphQLError;
use crate::api::resolver_error_builder::NoopResolverErrorBuilder;
use crate::api::variables_resolver::FromField;
use crate::runtime::resolvers::exception_handler::CortenQLDataFetcherExceptionHandler;

const SDL: &str = "extend type Query {
        string1: String string2: String boo: Boo baz: Baz bazList: [Baz] nonNullBaz: Baz!
        plusOne(value: Int): Int plusMany(value: [Int]): Int
    }
    extend type Mutation { string1: String }
    type Boo { value: Int }
    type Baz implements Node { id: ID! x: Int y: String }
    type Bar implements Node { id: ID! z: Int }";

/// `Query.baz` and its siblings refer to nodes. `Baz.y` is computed from `x`.
fn nodes() -> Module {
    let node = |type_name: &'static str, number: &'static str| {
        NodeResolver::new(move |selector, context| async move {
            let value: i64 = selector.id.parse().unwrap();
            Ok(object(context.full_schema(), type_name, json!({"id": selector.id, number: value})))
        })
    };
    let one = || Resolver::new(|call| async move { Ok(call.node("Baz", "1")) });
    let list = |types: [&'static str; 3]| {
        Resolver::new(move |call| async move {
            let nodes = types.iter().zip(["1", "2", "3"]).map(|(type_name, id)| call.node(type_name, id));
            Ok(nodes.collect::<Vec<EngineValue>>())
        })
    };
    let y = Resolver::new(|call| async move { Ok(json!(call.object.int("x")?.to_string())) });
    module(SDL)
        .without_builtin_resolvers()
        .field("Query.baz", one())
        .field("Query.nonNullBaz", one())
        .field("Query.node", one())
        .field("Query.bazList", list(["Baz"; 3]))
        .field("Query.nodes", list(["Baz", "Bar", "Bar"]))
        .field("Baz.y", y.object(required("Baz", "x")))
        .node("Baz", node("Baz", "x"))
        .node("Bar", node("Bar", "z"))
}
async fn assert_denied(module: Module, query: &str, expected: Value, path: &str, message: &str) {
    let result = module.engine().run(query).await;
    assert_eq!((expected, vec![path.to_owned()]), (data(&result), error_paths(&result)), "{query}");
    assert!(errors(&result)[0].contains(message), "{:?}", errors(&result));
}

#[tokio::test]
async fn checkers_of_parents_and_children_decide_separately() {
    let boo = || module(SDL).object("Query.boo", json!({"value": 5}));
    let query = "{ boo { value } }";
    let allowed = json!({"boo": {"value": 5}});
    boo().engine().assert_data(query, allowed.clone()).await;
    let calls = Arc::new(AtomicUsize::new(0));
    let counting = || {
        let calls = calls.clone();
        Checker::new(move |_, _| {
            calls.fetch_add(1, Ordering::SeqCst);
            Ok(())
        })
    };
    boo().checker("Query.boo", counting()).checker("Boo.value", counting()).engine().assert_data(query, allowed).await;
    assert_eq!(2, calls.load(Ordering::SeqCst));
    let denying = || Checker::denying("permission denied");
    assert_denied(boo().checker("Query.boo", denying()), query, json!({"boo": null}), "/boo", "denied").await;
    let child_denied = json!({"boo": {"value": null}});
    assert_denied(boo().checker("Boo.value", denying()), query, child_denied, "/boo/value", "denied").await;
    assert_denied(boo().type_checker("Boo", denying()), query, json!({"boo": null}), "/boo", "denied").await;
}

/// An object whose field fails when it is read.
struct FailingBoo(Node<ObjectType>);
impl EngineObject for FailingBoo {
    fn object_type(&self) -> &Node<ObjectType> {
        &self.0
    }
}
impl EngineObjectData for FailingBoo {
    fn fetch<'a>(&'a self, _: &'a str) -> BoxFuture<'a, Outcome<EngineValue>> {
        ready(Err(failure("FakeBoo.value is throwing"))).boxed()
    }
    fn fetch_or_null<'a>(&'a self, selection: &'a str) -> BoxFuture<'a, Outcome<EngineValue>> {
        self.fetch(selection)
    }
    fn fetch_selections(&self) -> BoxFuture<'_, Outcome<Vec<String>>> {
        ready(Ok(vec!["value".into()])).boxed()
    }
}

#[tokio::test]
async fn a_denied_field_does_not_say_why_it_failed() {
    let denying = || Checker::denying("permission denied");
    let failing = Resolver::new(|_| async move { Err::<Value, _>(failure("not found")) });
    let boo = module(SDL).field("Query.boo", failing).checker("Query.boo", denying());
    assert_denied(boo, "{ boo { value } }", json!({"boo": null}), "/boo", "permission denied").await;

    let module = module(SDL);
    let boo = FailingBoo(module.schema.schema().get_object("Boo").unwrap().clone());
    let value = module.value("Query.boo", EngineValue::Object(Arc::new(boo))).checker("Boo.value", denying());
    let expected = json!({"boo": {"value": null}});
    assert_denied(value, "{ boo { value } }", expected, "/boo/value", "permission denied").await;
}

/// What the client does not see is still reported.
#[tokio::test]
async fn the_failure_of_a_denied_field_is_reported() {
    let sdl = "extend type Query { field: Int item: Item list: [Item] } type Item implements Node { id: ID! }";
    let item = || Resolver::new(|call| async move { Ok(call.node("Item", "5")) });
    let list = Resolver::new(|call| async move { Ok(EngineValue::from(vec![call.node("Item", "5")])) });
    let missing = |message: &'static str| NodeResolver::new(move |_, _| async move { Err(failure(message)) });
    let module = || {
        module(sdl)
            .field("Query.field", Resolver::new(|_| async { Err::<Value, _>(failure("row 5 not found")) }))
            .checker("Query.field", Checker::denying("denied"))
            .field("Query.item", item())
            .checker("Query.item", Checker::denying("denied"))
            .node("Item", missing("row 5 not found"))
    };
    for (module, query) in [
        (module(), "{ x: field }"),
        (module(), "{ x: item { id } }"),
        (module().field("Query.list", list).type_checker("Item", Checker::denying("denied")), "{ x: list { id } }"),
    ] {
        let reports = Arc::new(Mutex::new(Vec::new()));
        let reported = reports.clone();
        let report = move |failure: &Throwable, _: &str, _: &Metadata| {
            reported.lock().unwrap().push(failure.to_string());
        };
        let handler = CortenQLDataFetcherExceptionHandler {
            error_reporter: Arc::new(report),
            error_builder: Arc::new(NoopResolverErrorBuilder),
        };
        let module = module.config(|config| config.data_fetcher_exception_handler = Arc::new(handler));
        let errors = errors(&module.engine().run(query).await);
        assert!(errors.len() == 1 && errors[0].contains("denied"), "{query}: {errors:?}");
        let reports = reports.lock().unwrap();
        assert!(reports.iter().any(|report| report.contains("row 5 not found")), "{query}: {reports:?}");
    }
}

#[tokio::test]
async fn a_denied_field_fails_the_resolver_that_requires_it() {
    let both = || {
        Resolver::new(|call| async move { Ok(json!(format!("1st & {}", call.object.text("string2")?))) })
            .object(required("Query", "string2"))
    };
    let string1 = || module(SDL).field("Query.string1", both());
    let null = || json!({"string1": null});
    let allowed = string1().value("Query.string2", json!("2nd")).checker("Query.string2", Checker::allowing());
    allowed.engine().assert_data("{ string1 }", json!({"string1": "1st & 2nd"})).await;
    let denied = string1().value("Query.string2", json!("2nd")).checker("Query.string2", Checker::denying("denied"));
    assert_denied(denied, "{ string1 }", null(), "/string1", "denied").await;
    for (checker, message) in [(Checker::allowing(), "resolver throws"), (Checker::denying("denied"), "denied")] {
        let failing = Resolver::new(|_| async move { Err::<Value, _>(failure("resolver throws")) });
        let failed = string1().field("Query.string2", failing).checker("Query.string2", checker);
        assert_denied(failed, "{ string1 }", null(), "/string1", message).await;
    }
}

#[tokio::test]
async fn the_selections_of_a_checker_are_not_checked() {
    let plus_one = Resolver::new(|call| async move { Ok(json!(call.args.int("value")? + 1)) });
    let selections =
        required("Query", "plusOne(value: $v)").variables_from(&["v"], required("Query", "string2"), |context| {
            Ok(json!({"v": context.object_data.text("string2")?.parse::<i64>().unwrap()}))
        });
    let checker = Checker::new(|_, data| Err(failure(format!("read {}", data["key"].int("plusOne")?))));
    let string1 = module(SDL)
        .value("Query.string1", json!("foo"))
        .value("Query.string2", json!("4"))
        .field("Query.plusOne", plus_one)
        .checker("Query.string1", checker.requiring("key", selections))
        .checker("Query.string2", Checker::denying("Query.string2 checker failed"))
        .checker("Query.plusOne", Checker::denying("Query.plusOne checker failed"));
    assert_denied(string1, "{ string1 }", json!({"string1": null}), "/string1", "read 5").await;

    let checker = Checker::new(|_, data| match &*data["key"].text("y")? {
        "1" => Ok(()),
        other => Err(failure(other)),
    });
    let runner = nodes()
        .checker("Baz.y", Checker::denying("y checker failed"))
        .type_checker("Baz", checker.requiring("key", required("Baz", "y")))
        .engine();
    runner.assert_data("{ baz { id } }", json!({"baz": {"id": "1"}})).await;
}

/// Only what somebody else asks for is checked, so a checker can read its own type. A client that selects the same
/// is still refused, also in a list.
#[tokio::test]
async fn a_checker_that_reads_its_own_type() {
    let sdl = "extend type Query { me: User } type User { name: String boss: User team: [User] }";
    let loads = Arc::new(AtomicUsize::new(0));
    let counted = loads.clone();
    let boss = Resolver::new(move |call| {
        counted.fetch_add(1, Ordering::SeqCst);
        async move { Ok(call.new_object("User", json!({"name": "Eve"}))) }
    });
    let checker = Checker::new(|_, data| match (data["own"].text("name")?.as_str(), &data["others"]) {
        ("Eve", _) => Err(failure("not Eve")),
        (_, others) => child(others, "boss")?.text("name").map(|_| ()),
    });
    let others = required("User", "boss { name } team { name }");
    let engine = module(sdl)
        .object("Query.me", json!({"name": "Ada", "team": [{"name": "Eve"}]}))
        .field("User.boss", boss)
        .type_checker("User", checker.requiring("own", required("User", "name")).requiring("others", others))
        .engine();

    engine.assert_data("{ me { name } }", json!({"me": {"name": "Ada"}})).await;
    assert_eq!(1, loads.load(Ordering::SeqCst));

    let result = engine.run("{ me { name boss { name } team { name } } }").await;
    assert_eq!(json!({"me": {"name": "Ada", "boss": null, "team": [null]}}), data(&result));
    let expected = ["/me/boss: not Eve", "/me/team[0]: not Eve"];
    assert_eq!(expected.map(str::to_owned).to_vec(), errors(&result));
}

#[tokio::test]
async fn a_denied_mutation_does_not_run() {
    let runs = Arc::new(AtomicUsize::new(0));
    let counter = runs.clone();
    let resolver = Resolver::new(move |_| {
        counter.fetch_add(1, Ordering::SeqCst);
        ready(Ok(json!("foo")))
    });
    let denied = module(SDL).field("Mutation.string1", resolver).checker("Mutation.string1", Checker::denying("no"));
    assert_denied(denied, "mutation { string1 }", json!({"string1": null}), "/string1", "no").await;
    assert_eq!(0, runs.load(Ordering::SeqCst));
}

#[tokio::test]
async fn a_checker_that_panics_only_fails_what_it_guards() {
    // The text of a panic is only for the log.
    const HIDDEN: &str = "The field could not be loaded.";
    let panicking = || Checker::new(|_, _| panic!("no user"));
    let query = "{ string1 baz { id } }";
    let module = || nodes().value("Query.string1", json!("foo"));
    let field = module().checker("Query.string1", panicking());
    assert_denied(field, query, json!({"string1": null, "baz": {"id": "1"}}), "/string1", HIDDEN).await;
    let ty = module().type_checker("Baz", panicking());
    assert_denied(ty, query, json!({"string1": "foo", "baz": null}), "/baz", HIDDEN).await;
}

/// A service in development can turn on that the response says what went wrong.
#[tokio::test]
async fn the_response_can_have_the_whole_failure() {
    for (failure, expected) in [
        (Throwable::from(std::io::Error::other("no user")), "Error: no user"),
        (InternalError::new("no result").into(), "Internal error: no result"),
    ] {
        let resolver = Resolver::new(move |_| ready(Err::<Value, _>(failure.clone())));
        let module = module(SDL).field("Query.string1", resolver).config(|config| config.error_details_enabled = true);
        assert_denied(module, "{ string1 }", json!({"string1": null}), "/string1", expected).await;
    }
}

#[tokio::test]
async fn types_are_checked_wherever_they_occur() {
    let denying = || nodes().type_checker("Baz", Checker::denying("type checker failed"));
    let message = "type checker failed";
    assert_denied(denying(), "{ baz { id } }", json!({"baz": null}), "/baz", message).await;
    assert_denied(denying(), "{ nonNullBaz { id } }", json!(null), "/nonNullBaz", message).await;
    assert_denied(denying(), r#"{ node(id: "a") { id } }"#, json!({"node": null}), "/node", message).await;
    let both = denying().checker("Query.baz", Checker::denying("field checker failed"));
    assert_denied(both, "{ baz { id } }", json!({"baz": null}), "/baz", "field checker failed").await;

    let allowing = nodes().type_checker("Baz", Checker::allowing()).checker("Query.baz", Checker::allowing()).engine();
    let expected = json!({"baz": {"id": "1"}, "node": {"id": "1", "x": 1, "y": "1"}});
    allowing.assert_data(r#"{ baz { id } node(id: "a") { id ... on Baz { x y } } }"#, expected).await;
}

#[tokio::test]
async fn each_item_of_a_list_is_checked() {
    let checker = |type_name, key: &'static str| {
        let check = move |_, data: CheckerData| {
            let value = data["key"].json(key)?;
            if value == json!("2") || value == json!(2) {
                return Err(failure("denied 2"));
            }
            Ok(())
        };
        Checker::new(check).requiring("key", required(type_name, key))
    };
    let baz = || nodes().type_checker("Baz", checker("Baz", "y"));
    let expected = json!({"bazList": [{"id": "1"}, null, {"id": "3"}]});
    assert_denied(baz(), "{ bazList { id } }", expected, "/bazList[1]", "denied 2").await;
    let both = baz().type_checker("Bar", checker("Bar", "z"));
    let expected = json!({"nodes": [{"id": "1"}, null, {"id": "3"}]});
    assert_denied(both, r#"{ nodes(ids: ["1"]) { id } }"#, expected, "/nodes[1]", "denied 2").await;
}

#[tokio::test]
async fn checkers_read_query_fields_with_variables() {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let checker = || {
        let seen = seen.clone();
        let check = move |_, data: CheckerData| {
            seen.lock().unwrap().push((data["key"].text("string2")?, data["key"].int("plusMany")?));
            Ok(())
        };
        // One number is coerced to a list.
        let selections = required("Query", "string2 plusMany(value: $v)").variables(&["v"], |_| Ok(json!({"v": 3})));
        Checker::new(check).requiring("key", selections)
    };
    let sum = |call: Call| async move {
        let numbers = call.args.json("value")?;
        Ok(json!(numbers.as_array().unwrap().iter().map(|number| number.as_i64().unwrap()).sum::<i64>() + 1))
    };
    let runner = nodes()
        .value("Query.string1", json!("foo"))
        .value("Query.string2", json!("query value"))
        .field("Query.plusMany", Resolver::new(sum))
        .checker("Query.string1", checker())
        .type_checker("Baz", checker())
        .engine();
    runner.assert_data("{ string1 baz { id } }", json!({"string1": "foo", "baz": {"id": "1"}})).await;
    assert_eq!(vec![("query value".to_owned(), 4); 2], *seen.lock().unwrap());
}

#[tokio::test]
async fn errors_of_checkers_are_reported_and_built() {
    let reported = Arc::new(Mutex::new(Vec::new()));
    let reports = reported.clone();
    let report = move |error: &Throwable, _: &str, _: &Metadata| reports.lock().unwrap().push(error.to_string());
    let build = |error: &Throwable, _: &Metadata| {
        let extensions = map(json!({"type": "FOO"}));
        Some(vec![GraphQLError { message: error.to_string(), path: None, locations: None, extensions }])
    };
    let checker = Checker::new(|_, data| match &*data["key"].text("id")? {
        "2" => Err(failure("permission denied")),
        _ => Ok(()),
    });
    let handler =
        CortenQLDataFetcherExceptionHandler { error_reporter: Arc::new(report), error_builder: Arc::new(build) };
    let runner = nodes()
        .value("Query.string1", json!("hello"))
        .checker("Query.string1", Checker::denying("permission denied"))
        .type_checker("Baz", checker.requiring("key", required("Baz", "id")))
        .config(|config| config.data_fetcher_exception_handler = Arc::new(handler))
        .engine();
    let result = runner.run("{ string1 bazList { id } }").await;
    assert_eq!(json!({"string1": null, "bazList": [{"id": "1"}, null, {"id": "3"}]}), data(&result));
    for error in &result.errors {
        assert!(error.message.contains("permission denied"));
        assert_eq!(json!("FOO"), error.extensions.as_ref().unwrap()["type"]);
    }
    assert_eq!((2, 2), (result.errors.len(), reported.lock().unwrap().len()));
}

/// The query selections of a type checker depend on a field of the checked object.
#[tokio::test]
async fn variables_of_a_type_checker_can_come_from_the_object() {
    let selections =
        required("Query", "__typename @include(if: $v)")
            .variables_from(&["v"], required("Obj", "x"), |context| Ok(json!({"v": context.object_data.json("x")?})));
    let runner = module("extend type Query { obj: Obj! } type Obj { x: Boolean! }")
        .object("Query.obj", json!({"x": true}))
        .type_checker("Obj", Checker::allowing().requiring("root", selections))
        .engine();
    runner.assert_data("{ obj { __typename } }", json!({"obj": {"__typename": "Obj"}})).await;
}

const NAMED: &str = "interface Named { policy(prefix: String): String }
    extend type Query implements Named { item: Item policy(prefix: String): String seed(prefix: String): String }
    type Item implements Named { policy(prefix: String): String checked: Int seed(prefix: String): String }
    type Other implements Named { policy(prefix: String): String other: String }";

/// Lets a checker of `Item.checked`, and one of `Item` if `checks_type`, read the required
/// selections. Gives the objects that they got. `policy` only accepts the prefix "selected".
async fn checker_inputs(root_type: &str, required: Required, checks_type: bool) -> Vec<SyncData> {
    let inputs = Arc::new(Mutex::new(Vec::new()));
    let checker = || {
        let inputs = inputs.clone();
        let check = move |_, data: CheckerData| {
            inputs.lock().unwrap().push(data["input"].clone());
            Ok(())
        };
        Checker::new(check).requiring("input", required.clone())
    };
    let policy = Resolver::new(|call| async move {
        assert_eq!("selected", call.args.text("prefix")?);
        Ok(json!("selected-policy"))
    });
    let mut module = module(NAMED)
        .object("Query.item", json!({}))
        .value("Item.checked", json!(7))
        .field(&format!("{root_type}.policy"), policy)
        .field(&format!("{root_type}.seed"), Resolver::new(|call| async move { call.args.json("prefix") }))
        .checker("Item.checked", checker());
    if checks_type {
        module = module.type_checker("Item", checker());
    }
    module.engine().assert_data("{ item { checked } }", json!({"item": {"checked": 7}})).await;
    let inputs = std::mem::take(&mut *inputs.lock().unwrap());
    inputs
}
async fn assert_both_read_policy(root_type: &str, required: Required) {
    let inputs = checker_inputs(root_type, required, true).await;
    let policies: Vec<_> = inputs.iter().map(|input| input.text("selected").unwrap()).collect();
    assert_eq!(vec!["selected-policy"; 2], policies);
}
/// Variables whose provider must not run.
fn never(names: &[&str], required: Required) -> Required {
    required.variables(names, |_| panic!("this provider must not run"))
}

#[tokio::test]
async fn providers_for_excluded_selections_of_checkers_do_not_run() {
    let ignored = "ignored: policy(prefix: $unused)";
    for root_type in ["Item", "Query"] {
        for directive in ["@skip(if: true)", "@include(if: false)"] {
            for (excluded, fragment) in [
                (format!("{ignored} {directive}"), String::new()),
                (format!("... on Named {directive} {{ {ignored} }}"), String::new()),
                (format!("...Ignored {directive}"), format!("fragment Ignored on Named {{ {ignored} }}")),
            ] {
                let selections = format!(
                    "fragment Main on {root_type} {{ ... on Named {{ selected: policy(prefix: $prefix) {excluded} }} }}
                    {fragment}"
                );
                let active = required(root_type, &selections);
                let active = active.variables(&["prefix"], |_| Ok(json!({"prefix": "selected"})));
                assert_both_read_policy(root_type, never(&["unused"], active)).await;
            }
        }
    }
}

/// Nothing on `Other` can apply to the checked objects.
#[tokio::test]
async fn checkers_resolve_interface_fields_on_the_concrete_type() {
    let condition = "@include(if: $onlyOther)";
    for root_type in ["Item", "Query"] {
        let selections = |seed: &str, prefix: &str, condition: &str| {
            let text = format!(
                r#"{seed} ... on Named {{
                    selected: policy(prefix: {prefix}) ignored: policy(prefix: "ignored") @skip(if: true)
                    ... on Other {{ other {condition} }}
                }}"#
            );
            required(root_type, &text)
        };
        let with_seed = |required: Required| {
            required.variables(&["onlyOther", "s"], |_| Ok(json!({"onlyOther": true, "s": "selected"})))
        };
        let seed = with_seed(required(root_type, "seed(prefix: $s)")).build(true, None);
        let from_seed = FromField::new("prefix", vec!["seed".into()], seed).unwrap();
        for required in [
            selections("", r#""selected""#, ""),
            selections("", r#""selected""#, condition).variables(&["onlyOther"], |_| Ok(json!({"onlyOther": true}))),
            selections("", "$prefix", condition)
                .variables(&["onlyOther", "prefix"], |_| Ok(json!({"onlyOther": true, "prefix": "selected"}))),
            never(&["onlyOther"], selections("", "$prefix", condition))
                .variables(&["prefix"], |_| Ok(json!({"prefix": "selected"}))),
            with_seed(selections("seed(prefix: $s)", "$prefix", condition)).variable(Arc::new(from_seed)),
        ] {
            assert_both_read_policy(root_type, required).await;
        }
    }
}

/// What a checker reads of `kept` and `guarded`: one of a field, one of a type, and one of a field
/// that selects the object.
async fn reads(selections: &str, flag: Option<bool>) -> Vec<Value> {
    let sdl = "extend type Query { item: Item gate: Int }
        type Item { kept: String guarded: String checked: Int }";
    let mut all = Vec::new();
    for kind in ["field", "type", "nested"] {
        let reads = Arc::new(Mutex::new(Value::Null));
        let result = reads.clone();
        let is_nested = kind == "nested";
        let mut selections = match is_nested {
            true => required("Query", &format!("item {{ {selections} }}")),
            false => required("Item", selections),
        };
        if let Some(flag) = flag {
            selections = selections.variables(&["flag"], move |_| Ok(json!({"flag": flag})));
        }
        let checker = Checker::new(move |_, data| {
            let item = if is_nested { child(&data["input"], "item")? } else { data["input"].clone() };
            *reads.lock().unwrap() = json!([item.json("kept")?, item.json("guarded")?]);
            Ok(())
        });
        let checker = checker.requiring("input", selections);
        let module = module(sdl)
            .object("Query.item", json!({"kept": "kept"}))
            .value("Query.gate", json!(1))
            .value("Item.guarded", json!("guarded"))
            .value("Item.checked", json!(7));
        let module = match kind {
            "field" => module.checker("Item.checked", checker),
            "type" => module.type_checker("Item", checker),
            _ => module.checker("Query.gate", checker),
        };
        module.engine().assert_data("{ gate item { checked } }", json!({"gate": 1, "item": {"checked": 7}})).await;
        all.push(result.lock().unwrap().clone());
    }
    all
}

#[tokio::test]
async fn checkers_read_excluded_selections_as_null() {
    let excluded = vec![json!(["kept", null]); 3];
    let included = vec![json!(["kept", "guarded"]); 3];
    for directive in ["@include(if: false)", "@skip(if: true)"] {
        assert_eq!(excluded, reads(&format!("kept guarded {directive}"), None).await, "{directive}");
        let twice = format!("kept guarded {directive} ... on Item {{ guarded }}");
        assert_eq!(included, reads(&twice, None).await, "{twice}");
    }
    for (directive, excluding) in [("@include(if: $flag)", false), ("@skip(if: $flag)", true)] {
        let selections = format!("kept guarded {directive}");
        assert_eq!(excluded, reads(&selections, Some(excluding)).await, "{directive}");
        assert_eq!(included, reads(&selections, Some(!excluding)).await, "{directive}");
    }
}

/// `guarded` was never selected on an `Item`, so reading it is a mistake.
#[tokio::test]
async fn checkers_cannot_read_what_is_only_excluded_on_another_type() {
    let sdl = "extend type Query { named: Named gate: Int }
        interface Named { kept: String }
        type Item implements Named { kept: String guarded: String }
        type Other implements Named { kept: String guarded: String }";
    for directive in ["@include(if: false)", "@skip(if: true)"] {
        let message = Arc::new(Mutex::new(String::new()));
        let failure = message.clone();
        let checker = Checker::new(move |_, data| {
            let named = child(&data["input"], "named")?;
            assert_eq!("kept", named.text("kept")?);
            *failure.lock().unwrap() = named.json("guarded").expect_err("guarded is not selected").to_string();
            Ok(())
        });
        let selections = format!("named {{ kept ... on Other {{ guarded {directive} }} }}");
        let module = module(sdl);
        let item = object(&module.schema, "Item", json!({"kept": "kept"}));
        let runner = module
            .value("Query.named", item)
            .value("Query.gate", json!(1))
            .checker("Query.gate", checker.requiring("input", required("Query", &selections)))
            .engine();
        runner.assert_data("{ gate }", json!({"gate": 1})).await;
        assert!(message.lock().unwrap().contains("guarded"));
    }
}

/// The value of the field cannot be used, which is not something that a client without access may know.
#[tokio::test]
async fn a_wrong_value_does_not_replace_the_denial() {
    let sdl = |hidden| {
        format!(
            "extend type Query {{ pet: Pet }} interface Pet {{ x: Int }} type Cat implements Pet {{ x: Int }} {hidden}"
        )
    };
    let wrong = |call: Call| async move { Ok(call.new_object("Secret", json!({"x": 1}))) };
    let module = || module(&sdl("type Secret { x: Int }")).field("Query.pet", Resolver::new(wrong));
    let (query, expected) = ("{ pet { x } }", json!({"pet": null}));
    let denied = module().checker("Query.pet", Checker::denying("no access"));
    assert_denied(denied, query, expected.clone(), "/pet", "no access").await;
    assert_denied(module(), query, expected, "/pet", "type 'Secret' is not a possible type for 'Pet'").await;

    // The error does not name a type that the client does not see.
    let result = module().engine_for(schema(&sdl(""))).run(query).await;
    let [error] = &errors(&result)[..] else { panic!("{:?}", result.errors) };
    assert!(error.contains("Runtime Object type is not a possible type for 'Pet'"), "{error}");
}
