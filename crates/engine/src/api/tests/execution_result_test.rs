use cortenql_graphql::source_location::SourceLocation;
use futures_util::{stream, StreamExt};
use serde_json::{json, Value};

use super::map;
use crate::api::execution_result::{
    CompletedEntry, EngineExecutionResult, ExecutionResult, IncrementalEntry, IncrementalExecutionResult,
    IncrementalUpdate, PendingEntry,
};
use crate::api::graphql_error::{ErrorClassification, GraphQLError};
use crate::api::result_path::ResultPath;

fn pending(path: ResultPath, label: Option<&str>) -> PendingEntry {
    PendingEntry { id: "pending-id".into(), path, label: label.map(str::to_owned) }
}

#[test]
fn paths() {
    let path = ResultPath::root().segment("users").segment(0).segment("name");
    assert_eq!("/users[0]/name", path.to_string());
    assert_eq!(json!(["users", 0, "name"]), path.to_json());
    assert_eq!(2, path.level());
    assert_eq!(path, path.to_vec().into_iter().collect());
    assert_eq!("/users[0]", path.parent().unwrap().to_string());
    assert!(ResultPath::root().is_root());
    assert_eq!("", ResultPath::root().to_string());
}

#[test]
fn errors() {
    let error = GraphQLError::new("failed");
    let expected = json!({
        "message": "failed", "locations": [], "extensions": { "classification": "DataFetchingException" }
    });
    assert_eq!(map(expected), error.to_specification());

    let error = GraphQLError {
        locations: Some(vec![SourceLocation::new(2, 3, None), SourceLocation::new(-1, -1, None)]),
        path: Some(ResultPath::root().segment("a").segment(1)),
        error_type: ErrorClassification::VALIDATION_ERROR,
        extensions: Some(map(json!({ "code": "DENIED" }))),
        ..error
    };
    let text = r#"{"message":"failed","locations":[{"line":2,"column":3}],"path":["a",1],"extensions":{"code":"DENIED","classification":"ValidationError"}}"#;
    assert_eq!(text, Value::from(error.to_specification()).to_string());

    let custom = Some(map(json!({ "classification": "Custom" })));
    let error = GraphQLError { extensions: custom, locations: None, ..GraphQLError::new("x") };
    let expected = json!({ "message": "x", "extensions": { "classification": "Custom" } });
    assert_eq!(map(expected), error.to_specification());
}

#[test]
fn complete_results() {
    let result = ExecutionResult::new(Some(map(json!({ "a": 1 }))), Vec::new());
    assert_eq!(map(json!({ "data": { "a": 1 } })), result.to_specification());

    let mut result = ExecutionResult::new(None, vec![GraphQLError::new("x")]);
    result.extensions = Some(map(json!({ "cost": 1 })));
    let keys: Vec<_> = result.to_specification().keys().cloned().collect();
    assert_eq!(["errors", "data", "extensions"], *keys);
    assert_eq!(Value::Null, result.to_specification()["data"]);

    let aborted = EngineExecutionResult::Complete(ExecutionResult::from_errors(vec![GraphQLError::new("x")]));
    assert!(!aborted.to_specification().contains_key("data"));
}

#[test]
fn pending_entries() {
    let root = pending(ResultPath::root(), None);
    assert_eq!(map(json!({ "id": "pending-id", "path": [] })), root.to_specification());
    let path = ResultPath::root().segment("aliasedItems").segment(2).segment("details");
    for label in ["details", ""] {
        let expected = json!({ "id": "pending-id", "path": ["aliasedItems", 2, "details"], "label": label });
        assert_eq!(map(expected), pending(path.clone(), Some(label)).to_specification());
    }
}
#[test]
fn object_entries() {
    let data = json!({ "name": "Ada", "details": { "value": null } });
    let entry =
        IncrementalEntry::Object { id: "id".into(), data: map(data.clone()), errors: Vec::new(), sub_path: None };
    assert_eq!(map(json!({ "id": "id", "data": data })), entry.to_specification());

    let sub_path = ResultPath::root().segment("items").segment(1);
    let errors = vec![GraphQLError::new("denied"), GraphQLError::new("missing")];
    let specifications: Vec<_> = errors.iter().map(GraphQLError::to_specification).collect();
    let entry = IncrementalEntry::Object {
        id: "id".into(),
        data: Default::default(),
        errors: errors.clone(),
        sub_path: Some(sub_path),
    };
    assert_eq!(("id", &*errors), (entry.id(), entry.errors()));
    let expected = json!({ "id": "id", "data": {}, "errors": specifications, "subPath": ["items", 1] });
    assert_eq!(map(expected), entry.to_specification());
}
#[test]
fn completed_entries() {
    let success = CompletedEntry { id: "id".into(), errors: Vec::new() };
    assert_eq!(map(json!({ "id": "id" })), success.to_specification());
    let errors = vec![GraphQLError::new("first"), GraphQLError::new("second")];
    let specifications: Vec<_> = errors.iter().map(GraphQLError::to_specification).collect();
    let failed = CompletedEntry { id: "id".into(), errors };
    assert_eq!(map(json!({ "id": "id", "errors": specifications })), failed.to_specification());
}

#[tokio::test]
async fn incremental_results() {
    let update = IncrementalUpdate {
        has_next: false,
        incremental: Vec::new(),
        completed: vec![CompletedEntry { id: "pending-id".into(), errors: Vec::new() }],
        pending: Vec::new(),
    };
    assert_eq!(map(json!({ "hasNext": false, "completed": [{ "id": "pending-id" }] })), update.to_specification());

    let result = IncrementalExecutionResult::new(
        ExecutionResult::new(Some(map(json!({ "a": 1 }))), Vec::new()),
        vec![pending(ResultPath::root(), None)],
        true,
        stream::iter([Ok(update.clone())]).boxed(),
    );
    let expected = json!({ "data": { "a": 1 }, "pending": [{ "id": "pending-id", "path": [] }], "hasNext": true });
    assert_eq!(map(expected), result.to_specification());
    let updates: Vec<_> = result.into_updates().map(Result::unwrap).collect().await;
    assert_eq!(vec![update], updates);
}
