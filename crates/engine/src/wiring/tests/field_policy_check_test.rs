//! Kotlin: `FieldPolicyCheckContract`.
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use serde_json::{json, Value};
use tokio::sync::Notify;

use super::harness::*;

const SDL: &str = "extend type Query { byReference(id: String!): Person! person: Person! field: String }
    type Person implements Node { id: ID! name: String! ssn: String! }";

fn people(checker: Checker) -> Module {
    let person = NodeResolver::new(|selector, context| async move {
        let fields = json!({"id": selector.id, "name": "john", "ssn": "social security number"});
        Ok(object(context.full_schema(), "Person", fields))
    });
    let by_reference = Resolver::new(|call| async move { Ok(call.node("Person", &call.args.text("id")?)) });
    module(SDL).field("Query.byReference", by_reference).node("Person", person).type_checker("Person", checker)
}

#[tokio::test]
async fn a_type_check_guards_a_referenced_node() {
    let called = Arc::new(AtomicBool::new(false));
    let was_called = called.clone();
    let checker = Checker::new(move |_, _| {
        called.store(true, Ordering::SeqCst);
        Ok(())
    });
    let query = r#"{ byReference(id: "person1") { id name ssn } }"#;
    let expected = json!({"byReference": {"id": "person1", "name": "john", "ssn": "social security number"}});
    people(checker).engine().assert_data(query, expected).await;
    assert!(was_called.load(Ordering::SeqCst));

    let result = people(Checker::denying("This field is not accessible")).engine().run(query).await;
    assert_eq!(Value::Null, data(&result));
    assert_eq!(vec!["/byReference"], error_paths(&result));
    assert!(errors(&result)[0].contains("This field is not accessible"));
}

#[tokio::test]
async fn a_field_check_fails_the_field_even_if_the_type_check_passes() {
    let type_check_passed = Arc::new(Notify::new());
    let passed = type_check_passed.clone();
    let type_checker = Checker::new(move |_, _| {
        passed.notify_one();
        Ok(())
    });
    let field_checker = Checker::new_async(move |_, _| {
        let passed = type_check_passed.clone();
        async move {
            passed.notified().await;
            Err(failure("This field is not accessible"))
        }
    });
    let runner = people(type_checker)
        .field("Query.person", Resolver::new(|call| async move { Ok(call.node("Person", "someId")) }))
        .checker("Query.person", field_checker)
        .engine();
    let result = runner.run("{ person { name ssn } }").await;
    assert_eq!((Value::Null, vec!["/person".to_owned()]), (data(&result), error_paths(&result)));
    assert!(errors(&result)[0].contains("This field is not accessible"));
}

#[tokio::test]
async fn a_field_check_decides_about_the_value() {
    let runner = |checker| {
        module(SDL).value("Query.field", json!("can see field")).checker("Query.field", checker).engine()
    };
    runner(Checker::allowing()).assert_data("{ field }", json!({"field": "can see field"})).await;
    let result = runner(Checker::denying("This field is not accessible")).run("{ field }").await;
    assert_eq!((json!({"field": null}), vec!["/field".to_owned()]), (data(&result), error_paths(&result)));
    assert!(errors(&result)[0].contains("This field is not accessible"));
}

fn policy(checker: Checker, summary: Resolver) -> Runner {
    module("extend type Query { policy: Policy } type Policy { title: String detail: String summary: String }")
        .object("Query.policy", json!({"title": "House rules"}))
        .value("Policy.detail", json!("lock code"))
        .checker("Policy.detail", checker)
        .field("Policy.summary", summary.object(required("Policy", "title detail")))
        .engine()
}

#[tokio::test]
async fn a_resolver_can_go_on_without_a_denied_field() {
    for allowed in [true, false] {
        let checker = if allowed { Checker::allowing() } else { Checker::denying("detail denied") };
        let summary = Resolver::new(|call| async move {
            let detail = call.object.text("detail").unwrap_or("unavailable".into());
            Ok(json!(format!("{}: {detail}", call.object.text("title")?)))
        });
        let result = policy(checker, summary).run("{ policy { title detail summary } }").await;
        let (detail, summary, paths) = match allowed {
            true => (json!("lock code"), "House rules: lock code", vec![]),
            false => (json!(null), "House rules: unavailable", vec!["/policy/detail"]),
        };
        let expected = json!({"policy": {"title": "House rules", "detail": detail, "summary": summary}});
        assert_eq!(expected, data(&result));
        assert_eq!(paths, error_paths(&result));
    }
}

#[tokio::test]
async fn a_resolver_that_needs_a_denied_field_fails_with_the_denial() {
    let summary = Resolver::new(|call| async move { call.object.json("detail") });
    let runner = policy(Checker::denying("detail denied"), summary);
    let result = runner.run("{ policy { title denied: detail hard: summary } }").await;
    assert_eq!(json!({"policy": {"title": "House rules", "denied": null, "hard": null}}), data(&result));
    let mut paths = error_paths(&result);
    paths.sort();
    assert_eq!(vec!["/policy/denied", "/policy/hard"], paths);
    for error in &result.errors {
        assert!(error.message.contains("detail denied"), "{}", error.message);
        assert!(!error.message.contains("FrameworkException"), "{}", error.message);
        let is_framework_error = error.extensions.as_ref().and_then(|extensions| extensions.get("isFrameworkError"));
        assert_ne!(Some("true"), is_framework_error.map(|value| value.to_string()).as_deref());
    }
}
