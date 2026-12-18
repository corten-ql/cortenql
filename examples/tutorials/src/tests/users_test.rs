// Ported from SimpleFieldResolverFeatureAppTest.kt, SimpleNodeResolverFeatureAppTest.kt,
// SimpleResolversFeatureAppTest.kt and SimpleMutationsFeatureAppTest.kt
use std::sync::Arc;

use super::*;
use crate::users::{module, Database, SCHEMA};

async fn service() -> StandardViaduct {
    let database = Database::default();
    database.add("John", "Doe");
    database.add("Jane", "Roe");
    start(SCHEMA, module(Arc::new(database)).unwrap()).await
}

#[tokio::test]
async fn queries() {
    let service = service().await;
    let query = r#"{ user(id: "user-2") { firstname fullName } person { firstname lastname __typename } }"#;
    let expected = json!({
        "user": { "firstname": "Jane", "fullName": "Jane Roe" },
        "person": { "firstname": "John", "lastname": "Doe", "__typename": "User" },
    });
    assert_eq!(expected, data(&service, query).await);
    let query = r#"{ userWithArgs(firstname: "A", lastname: null) { fullName } }"#;
    assert_eq!(json!({ "userWithArgs": { "fullName": "A DefaultLast" } }), data(&service, query).await);
}

#[tokio::test]
async fn an_unknown_user() {
    let query = r#"{ user(id: "nobody") { firstname } }"#;
    let (data, errors) = run_for(&service().await, &SchemaId::Base, query).await;
    assert_eq!(Value::Null, data);
    assert_eq!(1, errors.len());
    assert!(errors[0].contains("User not found: nobody"), "{errors:?}");
}

#[tokio::test]
async fn mutations() {
    let service = service().await;
    let create = r#"mutation { createUser(input: { firstname: "Bob", lastname: "Wilson" }) { id fullName } }"#;
    let created = data(&service, create).await["createUser"].take();
    assert_eq!("Bob Wilson", created["fullName"]);
    // The ID is a global one, so the built-in field can find the user.
    let node = format!("{{ node(id: {}) {{ id ... on User {{ firstname }} }} }}", created["id"]);
    assert_eq!(json!({ "node": { "id": created["id"], "firstname": "Bob" } }), data(&service, &node).await);

    let update = |id: &str| {
        format!(
            r#"mutation {{ updateUser(id: "{id}", input: {{ firstname: "Rob", lastname: "W" }}) {{ id fullName }} }}"#
        )
    };
    let expected = json!({ "updateUser": { "id": created["id"], "fullName": "Rob W" } });
    assert_eq!(expected, data(&service, &update("user-3")).await);
    assert_eq!(json!({ "updateUser": null }), data(&service, &update("nobody")).await);
}
