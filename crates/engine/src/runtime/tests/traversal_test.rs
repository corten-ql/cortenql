// Ported from ViaductFieldResolutionFatalExceptionTest.kt,
// ListItemCompletionOverlapTest.kt and NestedTraversalSchedulingTest.kt.
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde_json::json;

use super::execution_test_helpers::{data, error, Setup, Signal};
use crate::api::engine_value::EngineValue;
use crate::runtime::execution::probe::Step;

/// Failures of fetchers belong to their fields, but those of the engine fail the request.
#[tokio::test]
async fn failures_of_the_engine_fail_the_request() {
    let cases = [
        (Step::ExecuteField, "/hello"),
        (Step::ExecuteField, "/one/leaf"),
        (Step::ExecuteField, "/one/two/leaf"),
        (Step::FetchObject, ""),
        (Step::FetchObject, "/one/two"),
    ];
    for (failing, path) in cases {
        let sdl = "type Query { hello: String broken: String one: One }
            type One { leaf: String two: Two } type Two { leaf: String }";
        let setup = Setup::new(sdl)
            .fetch_value("Query.hello", json!("world"))
            .fetch("Query.broken", |_| Err(error("broken")))
            .fetch_value("Query.one", json!({ "leaf": "x" }))
            .fetch("One.two", |environment| {
                // Not there yet when the object around it is traversed.
                let two = environment.parameters.constants.scope.start(async {
                    tokio::time::sleep(Duration::from_millis(5)).await;
                    Ok(EngineValue::from(json!({ "leaf": "y" })))
                });
                Ok(two)
            });
        let setup = setup.on_step(move |step, parameters| {
            match step == failing && parameters.step_info.path.to_string() == path {
                true => Err(error("explosion")),
                false => Ok(()),
            }
        });
        let failure = setup.try_run("{ hello broken one { leaf two { leaf } } }").await.unwrap_err();
        assert!(format!("{failure:?}").contains("explosion"), "{path}: {failure:?}");
    }
}

#[tokio::test]
async fn items_of_a_list_do_not_wait_for_each_other() {
    let children = Arc::new([(); 2].map(|()| Signal::<EngineValue>::default()));
    let completions = Arc::new(Mutex::new(Vec::new()));
    let seen = completions.clone();
    let pending = children.clone();
    let sdl = "type Query { items: [Item] } type Item { id: Int child: Child } type Child { value: Int }";
    let setup = Setup::new(sdl).fetch_value("Query.items", json!([{ "id": 0 }, { "id": 1 }])).fetch(
        "Item.child",
        move |environment| {
            let path = environment.parameters.step_info.path.to_string();
            Ok(pending[usize::from(path.contains("[1]"))].value())
        },
    );
    let setup = setup.on_step(move |step, parameters| {
        if step == Step::CompleteField {
            seen.lock().unwrap().push(parameters.step_info.path.to_string());
        }
        Ok(())
    });
    let execution = setup.start("{ items { child { value } } }");

    children[0].set(Ok(json!({ "value": 10 }).into()));
    let is_done = async {
        while !completions.lock().unwrap().iter().any(|path| path == "/items[0]/child/value") {
            tokio::task::yield_now().await;
        }
    };
    tokio::time::timeout(Duration::from_secs(10), is_done).await.expect("the first item waits for the second");
    assert!(!execution.is_finished());
    children[1].set(Ok(json!({ "value": 11 }).into()));
    let result = execution.await.unwrap().unwrap();
    let expected = json!({ "items": [{ "child": { "value": 10 } }, { "child": { "value": 11 } }] });
    assert_eq!(expected, data(&result));
}
