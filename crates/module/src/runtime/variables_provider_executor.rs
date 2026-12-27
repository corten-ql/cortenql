//! Runs the variables provider of a resolver and checks what it returns.
use std::sync::Arc;

use crate::api::context::Context;
use crate::api::input::Arguments;
use crate::api::resolver::VariablesProvider;
use crate::api::resolver_context::VariablesContext;
use apollo_compiler::ast::{Type, VariableDefinition};
use apollo_compiler::collections::{IndexMap, IndexSet};
use apollo_compiler::{InvalidNameError, Name, Node};
use cortenql_engine::api::engine_execution_context::EngineExecutionContext;
use cortenql_engine::api::required_selection_set_support::parse_variable_type_entries;
use cortenql_engine::api::variables_resolver::{ResolveContext, VariablesResolver};
use cortenql_engine::api::JsonMap;
use cortenql_errors::exceptions::handle_module_errors_async;
use cortenql_errors::throwable::{IllegalArgumentException, IllegalStateException, Throwable};
use cortenql_graphql::values_resolver::check_variable_values;
use futures_util::future::{BoxFuture, FutureExt};

/// Computes variables with a function of the module.
pub(crate) struct VariablesProviderExecutor<A> {
    /// The function of the module with the types of its variables.
    provider: VariablesProvider<A>,
    /// The variables that the provider declares, with their types.
    types: IndexMap<String, Type>,
    /// The same, to check the values.
    definitions: Vec<VariableDefinition>,
}
impl<A: Arguments> VariablesProviderExecutor<A> {
    /// Fails if a declared type, such as `"first: Int"`, does not parse. Whether it fits is checked with the schema.
    pub fn new(provider: VariablesProvider<A>) -> Result<Self, Throwable> {
        let parse = |(name, text): (String, String)| match Type::parse(&text, "type") {
            // The parser ignores what follows the type.
            Ok(ty) if ty.to_string() == text.replace(' ', "") => Ok((name, ty)),
            _ => Err(IllegalArgumentException(format!("The variable '{name}' has the invalid type '{text}'"))),
        };
        let types = parse_variable_type_entries(provider.types())?.into_iter().map(parse).collect::<Result<_, _>>()?;
        let types: IndexMap<String, Type> = types;
        let define = |(name, ty): (&String, &Type)| {
            let ty = Node::new(ty.clone());
            Ok(VariableDefinition { name: Name::new(name)?, ty, default_value: None, directives: Default::default() })
        };
        let definitions = types.iter().map(define).collect::<Result<_, InvalidNameError>>();
        let definitions = definitions.map_err(|error| IllegalArgumentException(error.to_string()))?;
        Ok(Self { provider, types, definitions })
    }

    /// Calls the provider with the arguments of the field. Fails if it fails, and with an `IllegalStateException`
    /// if it does not return exactly the declared variables, or a value does not have the declared type.
    async fn provide(
        &self,
        arguments: Arc<JsonMap>,
        engine_context: &Arc<dyn EngineExecutionContext>,
    ) -> Result<JsonMap, Throwable> {
        let context = Context::from_engine(&**engine_context);
        let provider_context = VariablesContext::new(context.clone(), arguments)?;
        let variables =
            handle_module_errors_async("VariablesProvider", async { self.provider.provide(provider_context).await });
        let variables = variables.await?.into_data(&context)?;
        let extra: Vec<_> =
            variables.keys().filter(|name| !self.types.contains_key(*name)).map(String::as_str).collect();
        let missing: Vec<_> =
            self.types.keys().filter(|name| !variables.contains_key(*name)).map(String::as_str).collect();
        if !extra.is_empty() || !missing.is_empty() {
            return Err(IllegalStateException(format!(
                "VariablesProvider returned invalid variables. Extra keys: {}. Missing keys: {}.",
                extra.join(","),
                missing.join(",")
            ))
            .into());
        }
        // The argument that gets the value can accept a null, or have a default value for it.
        check_variable_values(engine_context.full_schema().schema(), &self.definitions, &variables)?;
        Ok(variables)
    }
}
impl<A: Arguments> VariablesResolver for VariablesProviderExecutor<A> {
    fn variable_names(&self) -> IndexSet<String> {
        self.types.keys().cloned().collect()
    }
    fn declared_types(&self) -> IndexMap<String, Type> {
        self.types.clone()
    }
    fn resolve<'a>(
        &'a self,
        resolve_context: &'a ResolveContext,
        context: &'a Arc<dyn EngineExecutionContext>,
    ) -> BoxFuture<'a, Result<JsonMap, Throwable>> {
        self.provide(resolve_context.arguments.clone(), context).boxed()
    }
}
