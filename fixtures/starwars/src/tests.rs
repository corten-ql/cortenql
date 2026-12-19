use serde_json::{json, Value};

use super::*;

async fn run(service: &StandardViaduct, query: &str) -> Result<Value> {
    let result = service.execute(ExecutionInput::new(query), &SchemaId::Base).await?;
    Ok(Value::Object(result.to_specification()))
}

fn assert_unknown_field(response: Value, field: &str) {
    let message = response["errors"][0]["message"].as_str().unwrap_or_default();
    assert!(message.contains(field) && message.contains("Query"), "{response}");
    assert!(response["data"].is_null(), "{response}");
}

#[tokio::test]
async fn both_tenants_answer_one_operation() -> Result<()> {
    let service = compose([characters::module()?, planets::module()?])?.build().await?;
    let expected = json!({ "data": { "hero": "Leia", "planet": "Alderaan" } });
    assert_eq!(run(&service, "{ hero planet }").await?, expected);
    Ok(())
}

#[tokio::test]
async fn the_order_of_the_tenants_does_not_change_the_response() -> Result<()> {
    let service = compose([characters::module()?, planets::module()?])?.build().await?;
    let reversed = compose([planets::module()?, characters::module()?])?.build().await?;
    let response = run(&service, "{ hero planet }").await?;
    assert_eq!(response, json!({ "data": { "hero": "Leia", "planet": "Alderaan" } }));
    assert_eq!(response, run(&reversed, "{ hero planet }").await?);
    Ok(())
}

#[tokio::test]
async fn omitting_a_tenant_removes_its_schema_and_resolvers() -> Result<()> {
    // Both libraries are linked. Only the selected tenant belongs to each service.
    let heroes = compose([characters::module()?])?.build().await?;
    let worlds = compose([planets::module()?])?.build().await?;
    assert_eq!(run(&heroes, "{ hero }").await?, json!({ "data": { "hero": "Leia" } }));
    assert_eq!(run(&worlds, "{ planet }").await?, json!({ "data": { "planet": "Alderaan" } }));
    assert_unknown_field(run(&heroes, "{ planet }").await?, "planet");
    assert_unknown_field(run(&worlds, "{ hero }").await?, "hero");
    Ok(())
}

#[tokio::test]
async fn two_services_with_different_tenants_work_side_by_side() -> Result<()> {
    let both = compose([characters::module()?, planets::module()?])?.build().await?;
    let one = compose([planets::module()?])?.build().await?;
    let expected = json!({ "data": { "hero": "Leia", "planet": "Alderaan" } });
    for _ in 0..2 {
        assert_eq!(run(&both, "{ hero planet }").await?, expected);
        assert_unknown_field(run(&one, "{ hero }").await?, "hero");
        assert_eq!(run(&one, "{ planet }").await?, json!({ "data": { "planet": "Alderaan" } }));
    }
    Ok(())
}
