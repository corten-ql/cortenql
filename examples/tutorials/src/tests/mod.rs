mod batching_test;
mod scopes_test;
mod users_test;
mod variables_test;

use serde_json::{json, Value};
use viaduct_service::api::execution_input::ExecutionInput;
use viaduct_service::api::schema_id::SchemaId;
use viaduct_service::api::viaduct::Viaduct;
use viaduct_service::schema_configuration::SchemaConfiguration;
use viaduct_service::standard_viaduct::StandardViaduct;
use viaduct_tenant_runtime::tenant_module::TenantModule;

async fn start(sdl: &str, module: TenantModule) -> StandardViaduct {
    let service = crate::start(SchemaConfiguration::from_sdl(sdl), vec![module]).await;
    service.unwrap_or_else(|error| panic!("{error}"))
}
/// The response with only the messages of the errors.
async fn run_for(service: &StandardViaduct, schema: &SchemaId, query: &str) -> (Value, Vec<String>) {
    let result = service.execute(ExecutionInput::new(query), schema).await.unwrap();
    let errors = result.errors().iter().map(|error| error.message.clone()).collect();
    (result.data().cloned().map_or(Value::Null, Value::Object), errors)
}
/// For requests without errors.
async fn data(service: &StandardViaduct, query: &str) -> Value {
    let (data, errors) = run_for(service, &SchemaId::Base, query).await;
    assert!(errors.is_empty(), "{errors:?}");
    data
}
