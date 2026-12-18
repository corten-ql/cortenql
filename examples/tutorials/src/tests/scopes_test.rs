// Ported from SimpleScopesFeatureAppTest.kt
use super::*;
use crate::scopes::{module, schemas};

#[tokio::test]
async fn each_client_has_its_own_schema() {
    let service = crate::start(schemas().unwrap(), vec![module().unwrap()]).await;
    let service = service.unwrap_or_else(|error| panic!("{error}"));
    let [customer, admin, internal] =
        [("CUSTOMER_API", vec!["USER"]), ("ADMIN_API", vec!["ADMIN"]), ("INTERNAL_API", vec!["USER", "ADMIN"])]
            .map(|(id, scopes)| SchemaId::scoped(id, scopes).unwrap());
    let (orders, users) = (r#"{ myOrders(userId: "user-456") }"#, "{ allUserData }");
    let expected_orders = (json!({ "myOrders": ["Order #2001"] }), vec![]);
    let expected_users = (json!({ "allUserData": ["User: john", "User: jane"] }), vec![]);
    assert_eq!(expected_orders, run_for(&service, &customer, orders).await);
    assert_eq!(expected_users, run_for(&service, &admin, users).await);
    for (query, expected) in [(orders, expected_orders), (users, expected_users)] {
        assert_eq!(expected, run_for(&service, &internal, query).await);
    }
    let undefined = |field: &str| {
        let message = format!(
            "Validation error (FieldUndefined@[{field}]) : Field '{field}' in type 'Query' is undefined"
        );
        (Value::Null, vec![message])
    };
    assert_eq!(undefined("allUserData"), run_for(&service, &customer, users).await);
    assert_eq!(undefined("myOrders"), run_for(&service, &admin, orders).await);
    let (_, errors) = run_for(&service, &SchemaId::None, users).await;
    assert_eq!(["Schema not found for schemaId=SchemaId(id='NONE')"], errors[..]);
}
