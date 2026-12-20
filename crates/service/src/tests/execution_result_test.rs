// Ported from ViaductExecutionResultImplTest.kt
use cortenql_engine::api::execution_result::{
    CompletedEntry, IncrementalEntry as EngineEntry, IncrementalExecutionResult, IncrementalUpdate, PendingEntry,
};
use cortenql_engine::api::graphql_error::{ErrorClassification, GraphQLError};
use cortenql_engine::api::resolver_error::PathSegment;
use cortenql_engine::api::result_path::ResultPath;
use cortenql_graphql::source_location::SourceLocation;
use futures_util::stream::{self, StreamExt};

use super::*;
use crate::api::execution_result::IncrementalEntry;
use crate::execution_result::{initial_result, standard_result, update_result};

fn path() -> ResultPath {
    ResultPath::root().segment("users").segment(0)
}
fn segments() -> Vec<PathSegment> {
    vec!["users".into(), 0.into()]
}
fn error() -> GraphQLError {
    GraphQLError {
        path: Some(path().segment("name")),
        locations: Some(vec![SourceLocation::new(2, 3, Some("query.graphql".into()))]),
        error_type: ErrorClassification::VALIDATION_ERROR,
        extensions: Some(map(json!({"code": "TEST"}))),
        ..GraphQLError::new("Test error")
    }
}
fn error_json() -> JsonValue {
    json!({
        "message": "Test error",
        "locations": [{"line": 2, "column": 3}],
        "path": ["users", 0, "name"],
        "extensions": {"code": "TEST", "classification": "ValidationError"},
    })
}
fn pending(id: &str, path: ResultPath, label: Option<&str>) -> PendingEntry {
    PendingEntry { id: id.into(), path, label: label.map(Into::into) }
}

#[test]
fn complete_results() {
    let result = EngineResult {
        extensions: Some(map(json!({"trace": "123"}))),
        ..EngineResult::new(Some(map(json!({"users": [{"name": null}]}))), vec![error()])
    };
    let result = standard_result(result);
    assert_eq!(Some(&map(json!({"users": [{"name": null}]}))), result.data());
    assert!(result.is_data_present());
    assert_eq!(Some(&map(json!({"trace": "123"}))), result.extensions());
    let [only] = result.errors() else { panic!("{:?}", result.errors()) };
    assert_eq!("Test error", only.message);
    assert_eq!(Some(["users".into(), 0.into(), "name".into()].to_vec()), only.path);
    assert_eq!(Some("query.graphql"), only.locations.as_ref().unwrap()[0].source_name.as_deref());
    assert_eq!(map(json!({"code": "TEST"})), only.extensions);
    let expected =
        json!({"errors": [error_json()], "data": {"users": [{"name": null}]}, "extensions": {"trace": "123"}});
    assert_eq!(expected, JsonValue::from(result.to_specification()));

    // Missing data is not the same as null.
    let absent = standard_result(EngineResult::from_errors(vec![error()]));
    assert!(absent.data().is_none() && !absent.is_data_present());
    assert_eq!(json!({"errors": [error_json()]}), JsonValue::from(absent.to_specification()));
    let null = standard_result(EngineResult::new(None, vec![error()]));
    assert!(null.data().is_none() && null.is_data_present());
    assert_eq!(json!({"errors": [error_json()], "data": null}), JsonValue::from(null.to_specification()));
}

#[test]
fn initial_results() {
    let result = EngineResult {
        extensions: Some(map(json!({"trace": "123"}))),
        ..EngineResult::new(Some(map(json!({"users": [{}]}))), vec![error()])
    };
    let entries = vec![pending("0", path(), Some("details")), pending("1", ResultPath::root(), None)];
    let (initial, _) = initial_result(IncrementalExecutionResult::new(result, entries, true, stream::empty().boxed()));
    assert_eq!(Some(&map(json!({"users": [{}]}))), initial.data());
    assert!(initial.has_next());
    assert_eq!(Some(&map(json!({"trace": "123"}))), initial.extensions());
    assert_eq!("Test error", initial.errors()[0].message);
    let entries: Vec<_> = initial.pending().iter().map(|it| (it.id(), it.path().to_vec(), it.label())).collect();
    assert_eq!([("0", segments(), Some("details")), ("1", vec![], None)], entries[..]);
    let first = json!({"id": "0", "path": ["users", 0], "label": "details"});
    assert_eq!(first, JsonValue::from(initial.pending()[0].to_specification()));
    let expected = json!({
        "errors": [error_json()], "data": {"users": [{}]}, "extensions": {"trace": "123"},
        "pending": [first, {"id": "1", "path": []}], "hasNext": true,
    });
    assert_eq!(expected, JsonValue::from(initial.to_specification()));
}

#[test]
fn updates() {
    let entry = |data, errors, sub_path| EngineEntry::Object { id: "0".into(), data: map(data), errors, sub_path };
    let completed = |id: &str, errors| CompletedEntry { id: id.into(), errors };
    let update = update_result(IncrementalUpdate {
        has_next: true,
        incremental: vec![entry(json!({"name": null}), vec![error()], Some(ResultPath::root().segment("profile")))],
        completed: vec![completed("0", vec![]), completed("1", vec![error()])],
        pending: vec![pending("2", path().segment("profile"), Some(""))],
    });
    assert!(update.has_next());
    let [IncrementalEntry::Object(object)] = update.incremental() else { panic!("one entry expected") };
    assert_eq!(("0", &map(json!({"name": null}))), (object.id(), object.data()));
    assert_eq!(Some(&["profile".into()][..]), object.sub_path());
    assert_eq!("Test error", object.errors()[0].message);
    let ends: Vec<_> = update.completed().iter().map(|it| (it.id(), it.errors().len())).collect();
    assert_eq!([("0", 0), ("1", 1)], ends[..]);
    assert_eq!(("2", Some("")), (update.pending()[0].id(), update.pending()[0].label()));
    let expected = json!({
        "hasNext": true,
        "pending": [{"id": "2", "path": ["users", 0, "profile"], "label": ""}],
        "incremental": [{"id": "0", "data": {"name": null}, "errors": [error_json()], "subPath": ["profile"]}],
        "completed": [{"id": "0"}, {"id": "1", "errors": [error_json()]}],
    });
    assert_eq!(expected, JsonValue::from(update.to_specification()));
    assert_eq!(expected["incremental"][0], JsonValue::from(object.to_specification()));
    assert_eq!(expected["completed"][1], JsonValue::from(update.completed()[1].to_specification()));

    let update = update_result(IncrementalUpdate {
        has_next: false,
        incremental: vec![entry(json!({}), vec![], None)],
        completed: vec![],
        pending: vec![],
    });
    let expected = json!({"hasNext": false, "incremental": [{"id": "0", "data": {}}]});
    assert_eq!(expected, JsonValue::from(update.to_specification()));
}

#[test]
fn errors_are_sorted_by_path_and_then_by_message() {
    let at = |message: &str, path: ResultPath| GraphQLError { path: Some(path), ..GraphQLError::new(message) };
    let (a, root) = (ResultPath::root().segment("a"), ResultPath::root());
    let errors = vec![at("x", a.segment("b")), at("b", a.clone()), at("a", a), at("y", root), GraphQLError::new("z")];
    let sorted = ["y", "z", "a", "b", "x"];
    let in_json = |result: &JsonValue| -> Vec<String> {
        result["errors"].as_array().unwrap().iter().map(|it| it["message"].as_str().unwrap().to_owned()).collect()
    };

    let standard = standard_result(EngineResult::new(None, errors.clone()));
    assert_eq!(sorted.to_vec(), standard.errors().iter().map(|it| &*it.message).collect::<Vec<_>>());
    assert_eq!(sorted.to_vec(), in_json(&standard.to_specification().into()));

    let result = EngineResult::new(None, errors.clone());
    let (initial, _) = initial_result(IncrementalExecutionResult::new(result, vec![], true, stream::empty().boxed()));
    assert_eq!(sorted.to_vec(), initial.errors().iter().map(|it| &*it.message).collect::<Vec<_>>());
    assert_eq!(sorted.to_vec(), in_json(&initial.to_specification().into()));

    let update = update_result(IncrementalUpdate {
        has_next: false,
        incremental: vec![EngineEntry::Object {
            id: "1".into(),
            data: JsonMap::new(),
            errors: errors.clone(),
            sub_path: None,
        }],
        completed: vec![CompletedEntry { id: "1".into(), errors }],
        pending: vec![],
    });
    assert_eq!(sorted.to_vec(), update.incremental()[0].errors().iter().map(|it| &*it.message).collect::<Vec<_>>());
    assert_eq!(sorted.to_vec(), update.completed()[0].errors().iter().map(|it| &*it.message).collect::<Vec<_>>());
    let update = JsonValue::from(update.to_specification());
    assert_eq!(sorted.to_vec(), in_json(&update["incremental"][0]));
    assert_eq!(sorted.to_vec(), in_json(&update["completed"][0]));
}
