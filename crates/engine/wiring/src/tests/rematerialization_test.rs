// Ported from the engine 1 tests in SelectiveFieldExecutionContractTest.kt and
// SelectiveNodeExecutionContractTest.kt
use std::sync::{Arc, Mutex};

use futures_util::future::{BoxFuture, FutureExt};
use serde_json::{json, Value as JsonValue};
use vd_engine_api::batch_execution_context::invocation_context_for;
use vd_engine_api::caller::Caller;
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::engine_selection_set::EngineSelection;
use vd_engine_api::engine_value::{EngineValue, ParentManagedValue, ParentSuppliedValue, StandardResolutionValue};
use vd_engine_api::materialized_field_value_reader::{
    DefaultMaterializedFieldValueReader, MaterializedFieldValueReader, ReadResult,
};
use vd_engine_api::resolved_engine_object_data::EngineObjectDataBuilder;
use vd_engine_runtime::data_fetcher::DataFetcherResult;
use vd_engine_runtime::data_fetcher_exception_handler::ViaductDataFetcherExceptionHandler;
use vd_engine_runtime::exceptions::InternalEngineException;
use vd_service_api::error_reporter::Metadata;
use vd_service_api::global_id_codec::GlobalIDCodec;
use vd_service_api::global_id_codec_default::GlobalIDCodecDefault;
use vd_service_api::graph_ql_error::GraphQLError;
use vd_shared_errors::exceptions::TenantResolverException;
use vd_shared_errors::throwable::Throwable;

use super::harness::*;
use super::selective_helpers::*;

const XY: &str = "extend type Query { foo: Foo } type Foo { x: Int, y: Int }";

#[tokio::test]
async fn checkers_make_the_source_run_again() {
    for source in SOURCES {
        let run = |query: &'static str, change: fn(Module) -> Module| async move {
            let calls = Count::default();
            let count = calls.clone();
            let module = source.module(XY, move |selections| {
                count.next();
                Ok(pick(selections, "Foo", json!({ "x": 1, "y": 2 })))
            });
            let result = change(module).engine().run(query).await;
            (errors(&result).len(), calls.get())
        };
        let field_checker = |module: Module| {
            let checker = Checker::allowing().requiring("fields", required("Query", "foo { y }"));
            module.checker("Query.foo", checker)
        };
        assert_eq!((0, 2), run("{ foo { __typename } }", field_checker).await, "{source:?}");
        let type_checker = |module: Module| {
            let checker = Checker::allowing().requiring("fields", required("Foo", "x y"));
            module.type_checker("Foo", checker)
        };
        assert_eq!((0, 2), run("{ foo { y } }", type_checker).await, "{source:?}");
    }
}

/// Reports failures, and gives the one with `message` an error type.
fn classifying(message: &'static str) -> (Arc<Mutex<Vec<Throwable>>>, ViaductDataFetcherExceptionHandler) {
    let reported = Arc::new(Mutex::new(Vec::new()));
    let reports = reported.clone();
    let report = move |error: &Throwable, _: &str, _: &Metadata| reports.lock().unwrap().push(error.clone());
    let build = move |error: &Throwable, _: &Metadata| {
        ((**error).to_string() == message).then(|| {
            let extensions = map(json!({ "errorType": "NOT_FOUND", "fatal": false }));
            vec![GraphQLError { message: message.into(), path: None, locations: None, extensions }]
        })
    };
    (reported, ViaductDataFetcherExceptionHandler { error_reporter: Arc::new(report), error_builder: Arc::new(build) })
}

#[tokio::test]
async fn failures_are_classified_by_the_embedder() {
    let assert_classified = |result: &vd_engine_api::execution_result::ExecutionResult, reported: &[Throwable]| {
        let extensions = result.errors[0].extensions.clone().unwrap();
        assert_eq!((json!("NOT_FOUND"), json!(false)), (extensions["errorType"].clone(), extensions["fatal"].clone()));
        assert_eq!((1, 1), (result.errors.len(), reported.len()));
        assert_eq!("not found", (*reported[0]).to_string());
    };
    // Runtimes of tenants say which resolver failed.
    let not_found = || Throwable::from(TenantResolverException::new(failure("not found"), "Foo"));
    for source in SOURCES {
        // The second call fails.
        let (reported, handler) = classifying("not found");
        let engine = source
            .module(XY, move |selections| match selections.contains_field("Foo", "y")? {
                true => Err(not_found()),
                false => Ok(json!({})),
            })
            .field("Foo.x", times("Foo", "y", 3))
            .config(|config| config.data_fetcher_exception_handler = Arc::new(handler))
            .engine();
        let result = engine.run("{ foo { x } }").await;
        assert_eq!((json!({ "foo": { "x": null } }), vec!["/foo/x".to_owned()]), (data(&result), error_paths(&result)));
        assert_classified(&result, &reported.lock().unwrap());

        // The first call fails.
        for (is_enabled, query) in [
            (false, "{ foo { x } }"),
            (true, "{ foo { x } }"),
            (false, "{ foo { __typename } }"),
            (true, "{ foo { __typename } }"),
        ] {
            let (reported, handler) = classifying("not found");
            let engine = source
                .module(XY, move |_| Err(not_found()))
                .config(|config| {
                    config.data_fetcher_exception_handler = Arc::new(handler);
                    config.mat.is_enabled = is_enabled;
                })
                .engine();
            let result = engine.run(query).await;
            assert_eq!((json!({ "foo": null }), vec!["/foo".to_owned()]), (data(&result), error_paths(&result)));
            assert_classified(&result, &reported.lock().unwrap());
        }
    }
}

/// Reads fields as usual, but changes the result.
struct Reader<F>(F);
impl<F> MaterializedFieldValueReader for Reader<F>
where
    F: Fn(&dyn EngineObjectData, &str, ReadResult) -> Outcome<ReadResult> + Send + Sync,
{
    fn read<'a>(
        &'a self,
        source: &'a dyn EngineObjectData,
        field_name: &'a str,
        response_key: &'a str,
    ) -> BoxFuture<'a, Outcome<ReadResult>> {
        async move {
            let result = DefaultMaterializedFieldValueReader.read(source, field_name, response_key).await?;
            (self.0)(source, field_name, result)
        }
        .boxed()
    }
}

#[tokio::test]
async fn failures_of_the_engine_stay_internal() {
    let (reported, handler) = classifying("");
    let sdl = "extend type Query { foo: Foo } type Foo { bar: Bar } type Bar { x: Int }";
    let broken = Reader(|_: &dyn EngineObjectData, _: &str, _| Err(failure("broken reader")));
    let engine = Source::Node
        .module(sdl, |_| Ok(json!({ "bar": { "x": 1 } })))
        .config(|config| {
            config.data_fetcher_exception_handler = Arc::new(handler);
            config.mat.field_value_reader = Arc::new(broken);
        })
        .engine();
    let expected = json!({ "foo": null });
    assert_fails(&engine, "{ foo { bar { x } } }", expected, "/foo", "broken reader").await;
    let reported = reported.lock().unwrap();
    assert_eq!(1, reported.len());
    assert!(reported[0].is::<InternalEngineException>(), "{:?}", reported[0]);
    assert!((*reported[0]).to_string().contains("broken reader"));
}

/// The reader adds a field that the object does not have.
#[tokio::test]
async fn reader_gives_the_required_fields() {
    for source in SOURCES {
        let bar_with_y = |source: &dyn EngineObjectData, field: &str, mut read: ReadResult| {
            if source.object_type().name == "Foo" && field == "bar" {
                if let EngineValue::Object(bar) = &read.value {
                    let mut data = EngineObjectDataBuilder::from(bar.object_type().clone());
                    data.put("y", json!(5));
                    read.value = data.build().into();
                }
            }
            Ok(read)
        };
        let calls = Count::default();
        let count = calls.clone();
        let x = Resolver::new(|call| async move { Ok(json!(child(&call.object, "bar")?.int("y")? * 3)) });
        let engine = source
            .module("extend type Query { foo: Foo } type Foo { x: Int, bar: Bar } type Bar { y: Int }", move |_| {
                count.next();
                Ok(json!({ "bar": {} }))
            })
            .field("Foo.x", x.object(required("Foo", "bar { y }")))
            .config(|config| config.mat.field_value_reader = Arc::new(Reader(bar_with_y)))
            .engine();
        engine.assert_data("{ foo { x } }", json!({ "foo": { "x": 15 } })).await;
        assert_eq!(1, calls.get());
    }
}

#[tokio::test]
async fn a_field_can_be_excluded() {
    let calls = Count::default();
    let foo = |calls: Count| {
        Resolver::new(move |call| {
            calls.next();
            let fields = pick(call.selections.as_ref().unwrap(), "Foo", json!({ "y": 2 }));
            std::future::ready(Ok(call.new_object("Foo", fields)))
        })
    };
    let engine = module("extend type Query { enabled: Foo, disabled: Foo } type Foo { x: Int, y: Int }")
        .field("Query.enabled", foo(Count::default()).selective())
        .field("Query.disabled", foo(calls.clone()).selective())
        .field("Foo.x", times("Foo", "y", 3))
        .config(|config| config.mat.is_field_disabled = Arc::new(|_, field| field == "disabled"))
        .engine();
    let expected = json!({ "enabled": { "x": 6 }, "disabled": { "x": null } });
    assert_fails(&engine, "{ enabled { x } disabled { x } }", expected, "/disabled/x", "").await;
    assert_eq!(1, calls.get());
}

#[tokio::test]
async fn deep_selections_need_one_more_call() {
    const DEPTH: usize = 6;
    let nest = |inner: &str| (0..DEPTH).fold(inner.to_owned(), |inner, _| format!("next {{ {inner} }}"));
    for source in SOURCES {
        let calls = Count::default();
        let count = calls.clone();
        let summary = Resolver::new(|call| async move {
            let mut current = call.object.clone();
            for _ in 0..DEPTH {
                current = child(&current, "next")?;
            }
            Ok(json!(current.int("value")?))
        });
        let engine = source
            .module(
                "extend type Query { foo: Foo } type Foo { next: Foo, value: Int, summary: Int }",
                move |selections| {
                    count.next();
                    let all = (0..DEPTH).fold(json!({ "value": 42 }), |inner, _| json!({ "next": inner }));
                    Ok(if selections.contains_field("Foo", "next")? { all } else { json!({}) })
                },
            )
            .field("Foo.summary", summary.object(required("Foo", &nest("value"))))
            .engine();
        engine.assert_data("{ foo { summary } foo { summary } }", json!({ "foo": { "summary": 42 } })).await;
        assert_eq!(2, calls.get());
    }
}

fn with_errors(data: EngineValue) -> EngineValue {
    EngineValue::Opaque(Arc::new(DataFetcherResult { data, ..Default::default() }))
}

/// The results can have errors of their own, but not at the top of one that is fetched again.
#[tokio::test]
async fn results_with_errors() {
    let calls = Count::default();
    let count = calls.clone();
    let foo = Resolver::new(move |call| {
        count.next();
        let fields = pick(call.selections.as_ref().unwrap(), "Foo", json!({ "y": 2 }));
        std::future::ready(Ok(with_errors(call.new_object("Foo", fields))))
    });
    let engine =
        module(XY).field("Query.foo", foo.selective()).field("Foo.x", times("Foo", "y", 3)).engine();
    let message = "DataFetcherResult is not supported during selective field materialization";
    assert_fails(&engine, "{ foo { x } }", json!({ "foo": { "x": null } }), "/foo/x", message).await;
    assert_eq!(2, calls.get());

    let foo = Resolver::new(|call| {
        let fields = pick(call.selections.as_ref().unwrap(), "Foo", json!({ "x": 2 }));
        std::future::ready(Ok(vec![with_errors(call.new_object("Foo", fields))]))
    });
    let engine = module("extend type Query { foo: [Foo] } type Foo { x: Int, y: Int }")
        .field("Query.foo", foo.selective())
        .field("Foo.y", times("Foo", "x", 5))
        .engine();
    engine.assert_data("{ foo { y } }", json!({ "foo": [{ "y": 10 }] })).await;
}

/// `Query.foo` gives `bar` with the selected ones of two fields, in the given wrapper. The checker of
/// `visible` needs `missing`, for which `foo` has to run again although there is a resolver for it.
async fn assert_parent_runs_again(
    wrap: fn(EngineValue) -> Outcome<EngineValue>,
    nested: Option<Resolver>,
    query: &str,
    expected: JsonValue,
) {
    let asked = Arc::new(Mutex::new(vec![]));
    let checked = Arc::new(Mutex::new(vec![]));
    let (log, checks) = (asked.clone(), checked.clone());
    let foo = Resolver::new(move |call| {
        let all = json!({ "bar": { "visible": "parent-visible", "missing": "parent-missing" } });
        let fields = pick(call.selections.as_ref().unwrap(), "Foo", all);
        log.lock().unwrap().push(fields["bar"].as_object().unwrap().keys().cloned().collect::<Vec<_>>());
        std::future::ready(wrap(call.new_object("Foo", fields)))
    });
    let checker = Checker::new(move |_, data| {
        checks.lock().unwrap().push(data["required"].text("missing")?);
        Ok(())
    });
    let not_used = || Resolver::new(|_| async { Err::<JsonValue, _>(failure("the parent has this")) });
    let sdl = "extend type Query { foo: Foo }
        type Foo { bar: Bar, own: String }
        type Bar { visible: String, missing: String }";
    let mut module = module(sdl)
        .field("Query.foo", foo.selective())
        .field("Bar.missing", not_used())
        .value("Foo.own", json!("own-resolver"))
        .checker("Bar.visible", checker.requiring("required", required("Bar", "missing")));
    if let Some(nested) = nested {
        module = module.field("Foo.bar", nested);
    }
    module.engine().assert_data(query, expected).await;
    assert_eq!(vec![vec!["visible".to_owned()], vec!["missing".to_owned()]], *asked.lock().unwrap());
    assert_eq!(vec!["parent-missing"], *checked.lock().unwrap());
}
fn managed(value: EngineValue) -> Outcome<EngineValue> {
    Ok(EngineValue::ParentManaged(ParentManagedValue::new(value)?))
}

#[tokio::test]
async fn parents_run_again_for_fields_they_give() {
    let failing = || Resolver::new(|_| async { Err::<JsonValue, _>(failure("the parent has this")) });
    let query = "{ foo { bar { visible } } }";
    let expected = json!({ "foo": { "bar": { "visible": "parent-visible" } } });
    for nested in [None, Some(failing()), Some(failing().selective())] {
        assert_parent_runs_again(managed, nested, query, expected.clone()).await;
    }
    let supplied = |value| {
        let value = ParentSuppliedValue::new(value, |object_type, field| {
            !(object_type.name == "Foo" && field == "own")
        })?;
        Ok(EngineValue::ParentSupplied(value))
    };
    let query = "{ foo { own bar { visible } } }";
    let expected = json!({ "foo": { "own": "own-resolver", "bar": { "visible": "parent-visible" } } });
    for nested in [failing(), failing().selective()] {
        assert_parent_runs_again(supplied, Some(nested), query, expected.clone()).await;
    }
}

#[tokio::test]
async fn parents_do_not_run_again_for_fields_with_standard_resolution() {
    let calls = Count::default();
    let count = calls.clone();
    let foo = Resolver::new(move |call| {
        count.next();
        async move {
            let object_type = call.context.full_schema().schema().get_object("Foo").unwrap().clone();
            let mut data = EngineObjectDataBuilder::from(object_type);
            data.put("visible", json!("parent-visible"));
            let bar = StandardResolutionValue::new(call.new_object("Bar", json!({})))?;
            data.put("bar", EngineValue::StandardResolution(bar));
            managed(data.build().into())
        }
    });
    let checker = Checker::new(|_, data| {
        assert_eq!("child-missing", child(&data["required"], "bar")?.text("missing")?);
        Ok(())
    });
    let sdl = "extend type Query { foo: Foo }
        type Foo { visible: String, bar: Bar }
        type Bar { initial: String, missing: String }";
    let engine = module(sdl)
        .field("Query.foo", foo.selective())
        .checker("Foo.visible", checker.requiring("required", required("Foo", "bar { missing }")))
        .value("Bar.initial", json!("child-initial"))
        .value("Bar.missing", json!("child-missing"))
        .engine();
    let expected = json!({ "foo": { "visible": "parent-visible", "bar": { "initial": "child-initial" } } });
    engine.assert_data("{ foo { visible bar { initial } } }", expected).await;
    assert_eq!(1, calls.get());
}

/// Each item only has to have the fields of its own type.
#[tokio::test]
async fn supplied_items_of_different_types() {
    let calls = Count::default();
    let count = calls.clone();
    let search = Resolver::new(move |call| {
        let content = |type_name: &str, mut item: JsonValue| {
            item["__typename"] = json!(type_name);
            let metadata =
                json!({ "id": type_name, "index": "search", "dataAttachment": "data", "summary": "summary" });
            json!({ "node": { "id": type_name, "metadata": metadata, "contentObject": item } })
        };
        let mut edges = vec![
            content("A", json!({ "id": "a", "chunk": "chunk" })),
            content("B", json!({ "article": "article", "reference": "reference" })),
        ];
        if count.next() > 0 {
            edges.reverse();
        }
        let connection = call.new_object("Connection", json!({ "edges": edges }));
        let value = ParentSuppliedValue::new(connection, |object_type, _| {
            ["Content", "Metadata", "A", "B"].contains(&object_type.name.as_str())
        });
        std::future::ready(Ok(EngineValue::ParentSupplied(value.unwrap())))
    });
    let failing = || Resolver::new(|_| async { Err::<JsonValue, _>(failure("the parent has this")) });
    let expecting = |field: &'static str, value: &'static str| {
        Checker::new(move |_, data| {
            assert_eq!(value, data["required"].text(field)?);
            Ok(())
        })
    };
    let sdl = "extend type Query { search: Connection }
        type Connection { edges: [Edge] }
        type Edge { node: Content }
        type Content { id: ID, metadata: Metadata, contentObject: Item }
        type Metadata { id: String, dataAttachment: String, index: String, summary: String }
        union Item = A | B
        type A { id: ID, chunk: String }
        type B { article: String, reference: String }";
    let engine = module(sdl)
        .field("Query.search", search.selective())
        .field("Content.id", failing())
        .field("Content.metadata", failing())
        .field("Content.contentObject", failing())
        .checker("A.chunk", expecting("id", "a").requiring("required", required("A", "id")))
        .checker("B.article", expecting("reference", "reference").requiring("required", required("B", "reference")))
        .engine();
    let query = "{ search { edges { node {
        metadata { summary } contentObject { ... on A { chunk } ... on B { article } }
    } } } }";
    let node = |item: JsonValue| json!({ "node": { "metadata": { "summary": "summary" }, "contentObject": item } });
    let edges = [node(json!({ "chunk": "chunk" })), node(json!({ "article": "article" }))];
    engine.assert_data(query, json!({ "search": { "edges": edges } })).await;
    assert_eq!(1, calls.get());
}

#[tokio::test]
async fn second_call_has_the_same_inputs() {
    let foo = Resolver::new(|call| async move {
        assert_eq!(Some(&"me"), call.context.request_context().and_then(|context| context.downcast_ref()));
        let y = call.object.int("x")? * call.args.int("y")?;
        let fields = pick(call.selections.as_ref().unwrap(), "Foo", json!({ "y": y }));
        Ok(call.new_object("Foo", fields))
    });
    let engine = module("extend type Query { x: Int, foo(y: Int!): Foo } type Foo { x: Int, y: Int }")
        .value("Query.x", json!(2))
        .field("Query.foo", foo.object(required("Query", "x")).selective())
        .field("Foo.x", times("Foo", "y", 5))
        .engine();
    let result = engine.run_for("{ foo(y: 3) { x } }", "me").await;
    assert_eq!((json!({ "foo": { "x": 30 } }), vec![]), (data(&result), errors(&result)));
}

/// Which fields a resolver has to give depends on the type and on the place of the object.
#[tokio::test]
async fn selections_depend_on_the_type_at_each_place() {
    for source in SOURCES {
        let seen = Arc::new(Mutex::new(vec![]));
        let log = seen.clone();
        let foo = move |selections: &Selections| {
            if !selections.contains_field("Foo", "bar")? {
                return Ok(json!({}));
            }
            for field in ["bar", "baz"] {
                log.lock().unwrap().push(selections.selection_set_for_field("Foo", field)?.selections());
            }
            let bar = json!({ "__typename": "QuxA", "x": 2 });
            Ok(json!({ "bar": bar, "baz": { "__typename": "QuxB", "y": 3 } }))
        };
        let x = Resolver::new(|call| async move {
            Ok(json!(child(&call.object, "bar")?.int("x")? * child(&call.object, "baz")?.int("y")?))
        });
        let sdl = "extend type Query { foo: Foo }
            type Foo { x: Int, bar: Qux, baz: Qux }
            interface Qux { x: Int, y: Int }
            type QuxA implements Qux { x: Int, y: Int }
            type QuxB implements Qux { x: Int, y: Int }";
        let engine = source
            .module(sdl, foo)
            .field("Foo.x", x.object(required("Foo", "bar { x } baz { y }")))
            .value("QuxA.y", json!(5))
            .value("QuxB.x", json!(7))
            .engine();
        engine.assert_data("{ foo { x } }", json!({ "foo": { "x": 6 } })).await;
        let selection = |type_name: &str, field: &str| {
            let (type_condition, field_name) = (type_name.to_owned(), field.to_owned());
            vec![EngineSelection { type_condition, selection_name: field_name.clone(), field_name }]
        };
        assert_eq!(vec![selection("QuxA", "x"), selection("QuxB", "y")], *seen.lock().unwrap(), "{source:?}");
    }
}

#[tokio::test]
async fn returned_fields_with_resolvers_are_ignored() {
    for source in SOURCES {
        let engine = source.module(XY, |_| Ok(json!({ "x": 2 }))).value("Foo.x", json!(3)).engine();
        engine.assert_data("{ foo { x } }", json!({ "foo": { "x": 3 } })).await;
    }
}

#[tokio::test]
async fn required_selections_of_the_actual_type() {
    let id = |type_name| GlobalIDCodec::serialize(&GlobalIDCodecDefault, type_name, "1");
    for kill_switch in [false, true] {
        let calls = Count::default();
        let count = calls.clone();
        let node = |type_name: &'static str| {
            NodeResolver::new(move |_, context| {
                std::future::ready(Ok(object(context.full_schema(), type_name, json!({}))))
            })
        };
        let with_variable = required("Query", "__typename @include(if: $include)").variables(&["include"], move |_| {
            count.next();
            Ok(json!({ "include": true }))
        });
        let engine = module("type Foo implements Node { id: ID! } type Bar implements Node { id: ID! }")
            .node("Foo", node("Foo"))
            .node("Bar", node("Bar"))
            .field("Foo.id", Resolver::value(json!("foo")).query(required("Query", "__typename")))
            .field("Bar.id", Resolver::value(json!("bar")).query(with_variable))
            .config(|config| {
                config.field_rss_origin_filtering_kill_switch_enabled = kill_switch;
                config.mat.is_enabled = false;
            })
            .engine();
        engine
            .assert_data(&format!(r#"{{ node(id: "{}") {{ id }} }}"#, id("Foo")), json!({ "node": { "id": "foo" } }))
            .await;
        assert_eq!(0, calls.get());
        engine
            .assert_data(&format!(r#"{{ node(id: "{}") {{ id }} }}"#, id("Bar")), json!({ "node": { "id": "bar" } }))
            .await;
        assert!(calls.get() > 0);
    }
}

/// The node resolver runs although the engine knows these fields, so that missing nodes are noticed.
#[tokio::test]
async fn node_is_resolved_for_fields_of_the_engine() {
    for (query, expected) in [
        ("{ foo { id __typename } }", json!({ "id": "foo", "__typename": "Foo" })),
        ("{ foo { id @skip(if: true) } }", json!({})),
    ] {
        let calls = Count::default();
        let count = calls.clone();
        let foo = move |_: &Selections| {
            count.next();
            Ok(json!({ "x": 2 }))
        };
        let engine = Source::Node.module(XY, foo).engine();
        engine.assert_data(query, json!({ "foo": expected })).await;
        assert_eq!(1, calls.get(), "{query}");
    }
}

#[tokio::test]
async fn second_batch_of_nodes() {
    type Shape = (String, Vec<String>);
    let batches = Arc::new(Mutex::new(Vec::<Vec<Shape>>::new()));
    let callers = Arc::new(Mutex::new(vec![]));
    let (log, caller_log) = (batches.clone(), callers.clone());
    let foo = NodeResolver::batch(move |selectors, context| {
        let mut batch: Vec<Shape> = vec![];
        for selector in &selectors {
            let names = selector.selections.selections().into_iter().map(|field| field.field_name).collect();
            let caller = invocation_context_for(&context, selector).unwrap().field_scope().caller.clone().unwrap();
            let Caller { type_name, field_name, .. } = caller;
            caller_log.lock().unwrap().push((selector.id.clone(), type_name, field_name));
            batch.push((selector.id.clone(), names));
        }
        batch.sort();
        log.lock().unwrap().push(batch);
        std::future::ready(each(selectors, |selector| {
            let id: i64 = selector.id.parse().unwrap();
            let fields = pick(&selector.selections, "Foo", json!({ "z": id * 5, "w": id * 7 }));
            Ok(object(context.full_schema(), "Foo", fields) as _)
        }))
    });
    let sdl = "extend type Query { foo: Foo, bar: Foo }
        type Foo implements Node { id: ID!, x: Int, y: Int, z: Int, w: Int }";
    let engine = module(sdl)
        .field("Query.foo", refer("Foo", "2"))
        .field("Query.bar", refer("Foo", "3"))
        .field("Foo.x", times("Foo", "z", 11))
        .field("Foo.y", times("Foo", "w", 13))
        .node("Foo", foo.selective())
        .engine();
    engine.assert_data("{ foo { x } bar { y } }", json!({ "foo": { "x": 110 }, "bar": { "y": 273 } })).await;
    let batch = |a: &str, b: &str| vec![("2".to_owned(), vec![a.to_owned()]), ("3".to_owned(), vec![b.to_owned()])];
    assert_eq!(vec![batch("x", "y"), batch("z", "w")], *batches.lock().unwrap());
    let mut callers = callers.lock().unwrap().clone();
    callers.sort();
    let caller = |id: &str, field: &str| (id.to_owned(), "Query".to_owned(), Some(field.to_owned()));
    assert_eq!(vec![caller("2", "foo"), caller("2", "foo"), caller("3", "bar"), caller("3", "bar")], callers);
}

/// The same node with different arguments is two items of a batch, and only one of them fails.
#[tokio::test]
async fn failure_for_one_shape_of_a_node() {
    let foo = NodeResolver::batch(|selectors, context| {
        std::future::ready(each(selectors, |selector| {
            let y = selector.selections.selections().into_iter().find(|field| field.field_name == "y");
            let Some(y) = y else { return Ok(object(context.full_schema(), "Foo", json!({})) as _) };
            let arguments = selector.selections.arguments_of_selection("Foo", &y.selection_name)?.unwrap();
            match arguments.int("a")? {
                2 => Err(failure("selector 2 failed")),
                a => Ok(object(context.full_schema(), "Foo", json!({ "y": a * 10 })) as _),
            }
        }))
    });
    let x = Resolver::new(|call| async move { Ok(json!(call.object.int("y")?)) });
    let engine = module(
        "extend type Query { a: Foo, b: Foo } type Foo implements Node { id: ID!, x(a: Int!): Int, y(a: Int!): Int }",
    )
    .field("Query.a", refer("Foo", "foo"))
    .field("Query.b", refer("Foo", "foo"))
    .field("Foo.x", x.object(required("Foo", "y(a: $a)").argument("a", "a")))
    .node("Foo", foo.selective())
    .engine();
    let expected = json!({ "a": { "x": 10 }, "b": { "x": null } });
    assert_fails(&engine, "{ a { x(a: 1) } b { x(a: 2) } }", expected, "/b/x", "selector 2 failed").await;
}

/// A field that was selected but not returned counts as fetched.
#[tokio::test]
async fn selected_field_that_is_omitted() {
    for source in SOURCES {
        let calls = Count::default();
        let count = calls.clone();
        let x = Resolver::new(|call| async move {
            let y = call.object.get_or_null("y")?.to_json().and_then(|y| y.as_i64()).unwrap_or(2);
            Ok(json!(y * 3))
        });
        let engine = source
            .module(XY, move |_| {
                count.next();
                Ok(json!({}))
            })
            .field("Foo.x", x.object(required("Foo", "y")))
            .config(|config| config.missing_field_errors_enabled = false)
            .engine();
        engine.assert_data("{ foo { y x } }", json!({ "foo": { "y": null, "x": 6 } })).await;
        assert_eq!(1, calls.get());
    }
}
