// Ported from VariablesDirectivesFeatureAppTest.kt and VariablesForArgumentsFeatureAppTest.kt
use super::*;
use crate::variables::{module, SCHEMA};

#[tokio::test]
async fn a_variable_decides_what_is_resolved() {
    let service = start(SCHEMA, module().unwrap()).await;
    for (anonymous, expected) in [(true, json!(["Bad! (7)", "Great product!"])), (false, json!(["Great product!"]))] {
        let query = format!(r#"{{ user(id: "7") {{ reviews(anonymous: {anonymous}) }} }}"#);
        assert_eq!(json!({ "user": { "reviews": expected } }), data(&service, &query).await);
    }
}

#[tokio::test]
async fn variables_from_a_function() {
    let service = start(SCHEMA, module().unwrap()).await;
    for (user_type, expected) in
        [("admin", "Posts for admin with status all"), ("other", "Posts for guest with status published")]
    {
        let query = format!(r#"{{ dashboardPosts(userType: "{user_type}") }}"#);
        assert_eq!(json!({ "dashboardPosts": expected }), data(&service, &query).await);
    }
}
