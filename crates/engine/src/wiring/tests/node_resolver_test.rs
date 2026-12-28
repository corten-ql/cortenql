//! Kotlin: `NodeResolverContract`, and the tests about callers of `NodeDataLoaderContract`.
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde_json::{json, Value};

use super::harness::*;
use crate::api::caller::Caller;
use crate::api::engine_value::EngineValue;

const SDL: &str = "extend type Query { baz: Baz bazList: [Baz]! }
    type Baz implements Node { id: ID! x: Int x2: String y: String z: Int anotherBaz: Baz }";

fn baz_with(id: &'static str) -> Resolver {
    Resolver::new(move |call| async move { Ok(call.node("Baz", id)) })
}
fn baz_list(ids: &'static [&'static str]) -> Resolver {
    Resolver::new(move |call| async move { Ok(ids.iter().map(|id| call.node("Baz", id)).collect::<Vec<_>>()) })
}

/// How many times each node was resolved.
#[derive(Clone, Default)]
struct Calls(Arc<Mutex<BTreeMap<String, usize>>>);
impl Calls {
    fn assert(&self, expected: &[(&str, usize)]) {
        let calls = self.0.lock().unwrap();
        assert_eq!(expected, calls.iter().map(|(id, count)| (id.as_str(), *count)).collect::<Vec<_>>());
    }
    /// Resolves nodes with these fields, or fails.
    fn resolver(&self, fields: impl Fn(&str) -> Outcome<Value> + Send + Sync + 'static) -> NodeResolver {
        let calls = self.clone();
        NodeResolver::new(move |selector, context| {
            *calls.0.lock().unwrap().entry(selector.id.clone()).or_default() += 1;
            let data = fields(&selector.id).map(|fields| object(context.full_schema(), "Baz", fields));
            async move {
                tokio::time::sleep(Duration::from_millis(5)).await;
                data
            }
        })
    }
}

#[tokio::test]
async fn a_node_resolver_runs_for_every_reference() {
    let runner = |calls: &Calls, fields: fn(&str) -> Outcome<Value>| {
        module(SDL).field("Query.baz", baz_with("1")).node("Baz", calls.resolver(fields)).engine()
    };
    let calls = Calls::default();
    runner(&calls, |_| Ok(json!({"x": 42}))).assert_data("{ baz { x } }", json!({"baz": {"x": 42}})).await;
    calls.assert(&[("1", 1)]);

    let calls = Calls::default();
    runner(&calls, |_| Ok(json!({}))).assert_data("{ baz { id } }", json!({"baz": {"id": "1"}})).await;
    calls.assert(&[("1", 1)]);

    let calls = Calls::default();
    let result = runner(&calls, |_| Err(failure("msg"))).run("{ baz { x } }").await;
    assert_eq!((json!({"baz": null}), vec!["/baz".to_owned()]), (data(&result), error_paths(&result)));
}

#[tokio::test]
async fn an_object_of_a_resolver_can_have_a_node_reference() {
    let baz = Resolver::new(|call| async move {
        let object_type = call.context.full_schema().schema().get_object("Baz").unwrap().clone();
        let mut data = crate::api::resolved_engine_object_data::EngineObjectDataBuilder::from(object_type);
        data.put("x", json!(1)).put("anotherBaz", call.node("Baz", "2"));
        Ok(data.build())
    });
    let nodes = Calls::default().resolver(|_| Ok(json!({"x": 99})));
    let runner = module(SDL).field("Query.baz", baz).node("Baz", nodes).engine();
    runner.assert_data("{ baz { x anotherBaz { x } } }", json!({"baz": {"x": 1, "anotherBaz": {"x": 99}}})).await;
}

#[tokio::test]
async fn a_failing_node_gives_one_error_even_if_its_fields_have_resolvers() {
    let nodes = Calls::default().resolver(|_| Err(failure("msg")));
    let runner = module(SDL).field("Query.baz", baz_with("1")).value("Baz.y", json!("a")).node("Baz", nodes).engine();
    let result = runner.run("{ baz { y } }").await;
    assert_eq!((json!({"baz": null}), vec!["/baz".to_owned()]), (data(&result), error_paths(&result)));
}

/// Ported from CompleteCollectedFieldsTest.kt. The fields of an object that does not exist are dropped, also if
/// they never end.
#[tokio::test]
async fn an_object_that_fails_does_not_wait_for_its_fields() {
    let endless = || Resolver::new(|_| std::future::pending::<Outcome<Value>>());
    let nodes = NodeResolver::new(|_, _| async {
        tokio::time::sleep(Duration::from_millis(5)).await;
        Err(failure("msg"))
    });
    let runner = module(SDL).field("Query.baz", baz_with("1")).field("Baz.y", endless()).node("Baz", nodes).engine();
    let result = tokio::time::timeout(Duration::from_secs(5), runner.run("{ baz { y } }")).await.unwrap();
    assert_eq!((json!({"baz": null}), vec!["/baz".to_owned()]), (data(&result), error_paths(&result)));

    let null = Resolver::new(|_| async {
        tokio::time::sleep(Duration::from_millis(5)).await;
        Ok(Value::Null)
    });
    let refer = Resolver::new(|call: Call| async move { Ok(call.root_field("Baz", "target", json!({}))) });
    let runner = module(&format!("{SDL} extend type Query {{ target: Baz }}"))
        .field("Query.baz", refer)
        .field("Query.target", null)
        .field("Baz.y", endless())
        .engine();
    let running = runner.assert_data("{ baz { y } }", json!({"baz": null}));
    tokio::time::timeout(Duration::from_secs(5), running).await.unwrap();
}

/// The response is normally made when all fields are there. After a failure, objects that are not in it anyway do not
/// hold it up.
#[tokio::test]
async fn a_failure_ends_the_wait_for_fields_that_do_not_matter_any_more() {
    let endless = || Resolver::new(|_| std::future::pending::<Outcome<Value>>());
    let items =
        |call: Call| async move { Ok(EngineValue::from(vec![EngineValue::Null, call.new_object("Item", json!({}))])) };
    let sdl = "extend type Query { guarded: Item secret: Secret items: [Item!] }
        type Item { endless: Int }
        type Secret { endless: Int }";
    let runner = module(sdl)
        .object("Query.guarded", json!({}))
        .object("Query.secret", json!({}))
        .field("Query.items", Resolver::new(items))
        .field("Item.endless", endless())
        .field("Secret.endless", endless())
        .checker("Query.guarded", Checker::denying("denied"))
        .type_checker("Secret", Checker::denying("denied"))
        .engine();
    for field in ["guarded", "secret", "items"] {
        let query = format!("{{ {field} {{ endless }} }}");
        let running = tokio::time::timeout(Duration::from_secs(5), runner.run(&query));
        let result = running.await.unwrap_or_else(|_| panic!("{query} waits for a field that never ends"));
        assert_eq!((json!({field: null}), 1), (data(&result), result.errors.len()), "for {query}");
    }
}

#[tokio::test]
async fn a_required_node_is_resolved_before_the_resolver_runs() {
    let nodes = Calls::default().resolver(|id| match id {
        "2" => Err(failure("expected err")),
        _ => Ok(json!({"x": 1})),
    });
    let z = Resolver::new(|call| async move {
        call.object.get("anotherBaz")?;
        Ok(json!(5))
    });
    let runner = module(SDL)
        .field("Query.baz", baz_with("1"))
        .field("Baz.anotherBaz", baz_with("2"))
        .field("Baz.z", z.object(required("Baz", "anotherBaz { id }")))
        .node("Baz", nodes)
        .engine();
    let result = runner.run("{ baz { z } }").await;
    assert_eq!((json!({"baz": {"z": null}}), vec!["/baz/z".to_owned()]), (data(&result), error_paths(&result)));
    assert!(result.errors[0].message.contains("expected err"));
}

/// The fields that are read from a node wait for it together. Those with a resolver must not wait with them: here
/// the node is only resolved once the resolver of `y` has run.
#[tokio::test]
async fn a_resolver_that_does_not_need_the_node_runs_before_the_node_is_there() {
    let y_ran = Arc::new(tokio::sync::Notify::new());
    let y = {
        let y_ran = y_ran.clone();
        Resolver::new(move |call| {
            y_ran.notify_one();
            async move { Ok(json!(call.object.get("id")?.to_json())) }
        })
    };
    let nodes = NodeResolver::new(move |_, context| {
        let (y_ran, data) = (y_ran.clone(), object(context.full_schema(), "Baz", json!({"x": 1, "x2": "a"})));
        async move {
            y_ran.notified().await;
            Ok(data)
        }
    });
    let z = Resolver::new(|call| async move { Ok(json!(call.object.int("x")? + 1)) });
    let runner = module(SDL)
        .field("Query.baz", baz_with("1"))
        .field("Baz.y", y.object(required("Baz", "id")))
        .field("Baz.z", z.object(required("Baz", "x")))
        .node("Baz", nodes)
        .engine();
    let expected = json!({"baz": {"x": 1, "y": "1", "z": 2, "x2": "a"}});
    let running = runner.assert_data("{ baz { x y z x2 } }", expected);
    tokio::time::timeout(Duration::from_secs(5), running).await.unwrap();
}

#[tokio::test]
async fn nodes_of_a_list_are_resolved_and_fail_one_by_one() {
    let calls = Calls::default();
    let nodes = calls.resolver(|id| match id.parse::<i64>().unwrap() {
        even if even % 2 == 0 => Err(failure(format!("node resolution failed for {even}"))),
        odd => Ok(json!({"x": odd})),
    });
    let list = baz_list(&["1", "2", "3", "4", "5"]);
    let result = module(SDL).field("Query.bazList", list).node("Baz", nodes).engine().run("{ bazList { x } }").await;
    assert_eq!(json!({"bazList": [{"x": 1}, null, {"x": 3}, null, {"x": 5}]}), data(&result));
    assert_eq!(vec!["/bazList[1]", "/bazList[3]"], error_paths(&result));
    assert!(errors(&result)[0].contains("node resolution failed for 2"));
    calls.assert(&[("1", 1), ("2", 1), ("3", 1), ("4", 1), ("5", 1)]);
}

#[tokio::test]
async fn repeated_references_to_a_node_share_its_data() {
    let calls = Calls::default();
    let runner = module(SDL)
        .field("Query.baz", baz_with("1"))
        .field("Baz.anotherBaz", baz_with("1"))
        .node("Baz", calls.resolver(|_| Ok(json!({"x": 2, "x2": "foo"}))))
        .engine();
    let expected = json!({"baz": {"x": 2, "anotherBaz": {"id": "1", "x": 2}}});
    runner.assert_data("{ baz { x anotherBaz { id x } } }", expected).await;
    calls.assert(&[("1", 1)]);
    let expected = json!({"baz": {"x": 2, "anotherBaz": {"x": 2, "x2": "foo"}}});
    runner.assert_data("{ baz { x anotherBaz { x x2 } } }", expected).await;
    calls.assert(&[("1", 2)]);
}

#[tokio::test]
async fn a_selective_node_is_resolved_again_for_other_selections() {
    let calls = Calls::default();
    let runner = module(SDL)
        .field("Query.baz", baz_with("1"))
        .field("Baz.anotherBaz", baz_with("1"))
        .node("Baz", calls.resolver(|_| Ok(json!({"x": 2, "x2": "foo"}))).selective())
        .engine();
    let expected = json!({"baz": {"x": 2, "anotherBaz": {"x": 2, "x2": "foo"}}});
    runner.assert_data("{ baz { x anotherBaz { x x2 } } }", expected).await;
    calls.assert(&[("1", 2)]);
}

#[tokio::test]
async fn query_selections_read_the_same_node() {
    let calls = Calls::default();
    let x2 = Resolver::new(|call| async move { Ok(json!(child(&call.query, "baz")?.int("x")?.to_string())) });
    let runner = module(SDL)
        .field("Query.baz", baz_with("1"))
        .field("Baz.x2", x2.query(required("Query", "baz { x }")))
        .node("Baz", calls.resolver(|_| Ok(json!({"x": 10}))))
        .engine();
    runner.assert_data("{ baz { x x2 } }", json!({"baz": {"x": 10, "x2": "10"}})).await;
    calls.assert(&[("1", 1)]);
}

/// Also for fields of an object in the node, and if they have required selections.
#[tokio::test]
async fn the_node_resolver_is_the_caller_of_the_resolvers_below_it() {
    let sdl = "type Preamble implements Node { id: ID! text: String content: Content }
        type Content { config: String text: String }";
    let callers = Arc::new(Mutex::new(Vec::new()));
    let text = || {
        let callers = callers.clone();
        Resolver::new(move |call| {
            callers.lock().unwrap().push(call.context.field_scope().caller.clone());
            async { Ok(json!("text")) }
        })
    };
    let node = NodeResolver::new(|selector, context| async move {
        Ok(object(context.full_schema(), "Preamble", json!({"id": selector.id, "content": {"config": "cfg"}})))
    });
    let runner = module(sdl)
        .without_builtin_resolvers()
        .field("Query.node", Resolver::new(|call| async move { Ok(call.node("Preamble", "1")) }))
        .node("Preamble", node)
        .field("Preamble.text", text())
        .field("Content.text", text().object(required("Content", "config")))
        .engine();
    let query = r#"{ node(id: "1") { ... on Preamble { text content { text } } } }"#;
    runner.assert_data(query, json!({"node": {"text": "text", "content": {"text": "text"}}})).await;
    let caller = Some(Caller { module_name: None, type_name: "Preamble".into(), field_name: None });
    let caller = caller.map(Arc::new);
    assert_eq!(vec![caller.clone(), caller], *callers.lock().unwrap());
}

#[tokio::test]
async fn builtin_resolvers_find_nodes_by_global_id() {
    let codec = crate::api::global_id_codec_default::GlobalIDCodecDefault;
    let id = |type_name| crate::api::global_id_codec::GlobalIDCodec::serialize(&codec, type_name, "7");
    let sdl = "type Baz implements Node { id: ID! x: Int } type Other { x: Int }";
    let runner = module(sdl).node("Baz", Calls::default().resolver(|_| Ok(json!({"x": 1})))).engine();
    let baz = id("Baz");
    let query = format!(r#"{{ node(id: "{baz}") {{ id ... on Baz {{ x }} }} nodes(ids: ["{baz}"]) {{ id }} }}"#);
    runner.assert_data(&query, json!({"node": {"id": baz, "x": 1}, "nodes": [{"id": baz}]})).await;
    // Base64 of `Baz:%37`, which is another way to write `Baz:7`.
    let query = r#"{ node(id: "QmF6OiUzNw==") { id } nodes(ids: ["QmF6OiUzNw"]) { id } }"#;
    runner.assert_data(query, json!({"node": {"id": baz}, "nodes": [{"id": baz}]})).await;
    let failures = [("Other", "that extends the Node interface"), ("Missing", "object type in the schema")];
    for (type_name, message) in failures {
        let result = runner.run(&format!(r#"{{ node(id: "{}") {{ id }} }}"#, id(type_name))).await;
        assert_eq!(json!({"node": null}), data(&result));
        assert!(errors(&result)[0].contains(message), "{:?}", errors(&result));

        let query = format!(r#"{{ nodes(ids: ["{}", "{baz}", "junk"]) {{ id }} }}"#, id(type_name));
        let result = runner.run(&query).await;
        assert_eq!(json!({"nodes": [null, {"id": baz}, null]}), data(&result));
        assert_eq!(2, errors(&result).len(), "{:?}", errors(&result));
    }
}

/// The resolver of a hidden type must not run for a client, and the error must not tell that there is such a type.
#[tokio::test]
async fn clients_cannot_ask_for_nodes_of_hidden_types() {
    let codec = crate::api::global_id_codec_default::GlobalIDCodecDefault;
    let id = |type_name| crate::api::global_id_codec::GlobalIDCodec::serialize(&codec, type_name, "7");
    let visible = "extend type Query { own: String required: String } type Baz implements Node { id: ID! }";
    let calls = Arc::new(AtomicUsize::new(0));
    let counter = calls.clone();
    let load_secret = NodeResolver::new(move |_, context| {
        counter.fetch_add(1, Ordering::SeqCst);
        async move { Ok(object(context.full_schema(), "Secret", json!({"x": 1}))) }
    });
    let secret = id("Secret");
    let selection = format!(r#"node(id: "{secret}") {{ id }}"#);
    let selected = selection.clone();
    let own = Resolver::new(move |call| {
        let selection = selected.clone();
        async move { child(&call.run_query(&selection, json!({})).await?, "node")?.json("id") }
    });
    let read = Resolver::new(|call| async move { child(&call.object, "node")?.json("id") });
    let runner = module(&format!("{visible} type Secret implements Node {{ id: ID! x: Int }} type Plain {{ x: Int }}"))
        .node("Baz", Calls::default().resolver(|_| Ok(json!({}))))
        .node("Secret", load_secret)
        .field("Query.own", own)
        .field("Query.required", read.object(required("Query", &selection)))
        .engine_for(schema(visible));

    for type_name in ["Secret", "Plain", "Missing"] {
        let wrong = id(type_name);
        let query = format!(r#"{{ node(id: "{wrong}") {{ id }} nodes(ids: ["{wrong}", "{}"]) {{ id }} }}"#, id("Baz"));
        let result = runner.run(&query).await;
        assert_eq!(json!({"node": null, "nodes": [null, {"id": id("Baz")}]}), data(&result));
        let message = format!(
            "IllegalArgumentException: Expected GlobalId \"{wrong}\" with type name '{type_name}' to match a named \
             object type in the schema"
        );
        assert_eq!([format!("/node: {message}"), format!("/nodes[0]: {message}")], errors(&result)[..]);
    }
    assert_eq!(0, calls.load(Ordering::SeqCst));
    // Resolvers see everything.
    runner.assert_data("{ own }", json!({"own": secret})).await;
    runner.assert_data("{ required }", json!({"required": secret})).await;
    // Also if the client asks for the same node, which must not get an error for it that tells more.
    for query in [format!("{{ {selection} required }}"), format!("{{ required {selection} }}")] {
        let result = runner.run(&query).await;
        assert_eq!(json!({"node": null, "required": secret}), data(&result), "{query}");
        assert!(errors(&result).len() == 1 && errors(&result)[0].contains("type in the schema"), "{query}");
    }
}

/// Like a hidden type, for a type that the client sees, but not that it is a node.
#[tokio::test]
async fn a_node_type_that_is_no_node_for_the_client_is_hidden() {
    let codec = crate::api::global_id_codec_default::GlobalIDCodecDefault;
    let id = crate::api::global_id_codec::GlobalIDCodec::serialize(&codec, "Hidden", "7");
    let selection = format!(r#"node(id: "{id}") {{ id }}"#);
    let rest = "type Baz implements Node { id: ID! } type Hidden";
    let sdl = |hidden| format!("extend type Query {{ required: String }} {rest} {hidden} {{ id: ID! }}");
    let read = Resolver::new(|call| async move { child(&call.object, "node")?.json("id") });
    let runner = module(&sdl("implements Node"))
        .node("Baz", Calls::default().resolver(|_| Ok(json!({}))))
        .node("Hidden", Calls::default().resolver(|_| Ok(json!({}))))
        .field("Query.required", read.object(required("Query", &selection)))
        .engine_for(schema(&sdl("")));
    for query in [format!("{{ {selection} required }}"), format!("{{ required {selection} }}")] {
        let result = runner.run(&query).await;
        assert_eq!(json!({"node": null, "required": id}), data(&result), "{query}");
    }
}

/// Two resolvers share the load of a node, and the one that started it stops waiting.
#[tokio::test]
async fn a_shared_node_is_loaded_again_if_the_first_caller_gives_up() {
    let started = Arc::new(tokio::sync::Notify::new());
    let (is_first, has_started) = (AtomicBool::new(true), started.clone());
    let thing = NodeResolver::new(move |_, context| {
        let (is_first, started) = (is_first.swap(false, Ordering::SeqCst), started.clone());
        async move {
            if is_first {
                started.notify_one();
                std::future::pending::<()>().await;
            }
            Ok(object(context.full_schema(), "Thing", json!({"name": "a"})))
        }
    });
    let name =
        |call: Call| async move { child(&call.run_query("thing { name }", json!({})).await?, "thing")?.json("name") };
    let hasty = Resolver::new(move |call| async move {
        let _ = tokio::time::timeout(Duration::from_millis(50), name(call)).await;
        Ok(json!("gave up"))
    });
    let patient = Resolver::new(move |call| {
        let has_started = has_started.clone();
        async move {
            has_started.notified().await;
            name(call).await
        }
    });
    let sdl = "extend type Query { thing: Thing hasty: String patient: String }
        type Thing implements Node { id: ID! name: String }";
    let runner = module(sdl)
        .field("Query.thing", Resolver::new(|call| async move { Ok(call.node("Thing", "1")) }))
        .field("Query.hasty", hasty)
        .field("Query.patient", patient)
        .node("Thing", thing)
        .engine();
    runner.assert_data("{ patient hasty }", json!({"patient": "a", "hasty": "gave up"})).await;
}
