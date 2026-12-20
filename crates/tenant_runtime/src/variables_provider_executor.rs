//! Runs the variables provider of a resolver and checks what it returns.
use std::sync::Arc;

use apollo_compiler::collections::IndexSet;
use cortenql_engine::api::engine_execution_context::EngineExecutionContext;
use cortenql_engine::api::engine_object_data::SyncEngineObjectData;
use cortenql_engine::api::required_selection_set_support::parse_variable_type_entries;
use cortenql_engine::api::variable_definitions::VariableFromFunctionDefinitions;
use cortenql_engine::api::variables_resolver::{ResolveContext, VariablesResolver};
use cortenql_engine::api::JsonMap;
use cortenql_errors::exceptions::handle_tenant_errors_suspend;
use cortenql_errors::throwable::{IllegalStateException, Throwable};
use cortenql_tenant_api::context::Context;
use cortenql_tenant_api::input::Arguments;
use cortenql_tenant_api::resolver::VariablesProvider;
use cortenql_tenant_api::resolver_context::VariablesContext;
use futures_util::future::{BoxFuture, FutureExt};

/// Computes variables with a function of the tenant.
pub(crate) struct VariablesProviderExecutor<A> {
    /// The function of the tenant with the types of its variables.
    provider: VariablesProvider<A>,
    /// The names of the variables that the provider declares.
    names: IndexSet<String>,
}
impl<A: Arguments> VariablesProviderExecutor<A> {
    /// Fails if a declared type, such as `"first: Int"`, does not parse.
    pub fn new(provider: VariablesProvider<A>) -> Result<Self, Throwable> {
        let names = parse_variable_type_entries(provider.types())?.into_keys().collect();
        Ok(Self { provider, names })
    }

    /// Calls the provider with the arguments of the field. Fails if it fails, and with an `IllegalStateException`
    /// if it does not return exactly the declared variables.
    async fn provide(
        &self,
        arguments: &JsonMap,
        context: &Arc<dyn EngineExecutionContext>,
    ) -> Result<JsonMap, Throwable> {
        let context = Context::from_engine(&**context);
        let provider_context = VariablesContext::new(context.clone(), arguments)?;
        let variables =
            handle_tenant_errors_suspend("VariablesProvider", async { self.provider.provide(provider_context).await });
        let variables = variables.await?.into_data(&context)?;
        let extra: Vec<_> = variables.keys().filter(|name| !self.names.contains(*name)).map(String::as_str).collect();
        let missing: Vec<_> =
            self.names.iter().filter(|name| !variables.contains_key(*name)).map(String::as_str).collect();
        if !extra.is_empty() || !missing.is_empty() {
            return Err(IllegalStateException(format!(
                "VariablesProvider returned invalid variables. Extra keys: {}. Missing keys: {}.",
                extra.join(","),
                missing.join(",")
            ))
            .into());
        }
        Ok(variables)
    }
}
impl<A: Arguments> VariableFromFunctionDefinitions for VariablesProviderExecutor<A> {
    fn variable_names(&self) -> &IndexSet<String> {
        &self.names
    }
    fn provide_variables<'a>(
        &'a self,
        _: &'a Arc<dyn SyncEngineObjectData>,
        arguments: &'a JsonMap,
        context: &'a Arc<dyn EngineExecutionContext>,
    ) -> BoxFuture<'a, Result<JsonMap, Throwable>> {
        self.provide(arguments, context).boxed()
    }
}
impl<A: Arguments> VariablesResolver for VariablesProviderExecutor<A> {
    fn variable_names(&self) -> IndexSet<String> {
        self.names.clone()
    }
    fn resolve<'a>(
        &'a self,
        resolve_context: &'a ResolveContext,
        context: &'a Arc<dyn EngineExecutionContext>,
    ) -> BoxFuture<'a, Result<JsonMap, Throwable>> {
        self.provide(&resolve_context.arguments, context).boxed()
    }
}
