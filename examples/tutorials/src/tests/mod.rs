mod batching_test;
mod scopes_test;
mod users_test;
mod variables_test;

use serde_json::{json, Value};
use viaduct::service::api::execution_input::ExecutionInput;
use viaduct::service::api::schema_id::SchemaId;
use viaduct::service::api::viaduct::Viaduct;
use viaduct::service::schema_configuration::SchemaConfiguration;
use viaduct::service::standard_viaduct::StandardViaduct;
use viaduct::tenant_runtime::tenant_module::TenantModule;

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
