//! Runs the variables provider of a resolver and checks what it returns.
use std::sync::Arc;

use crate::api::context::Context;
use crate::api::input::Arguments;
use crate::api::resolver::VariablesProvider;
use crate::api::resolver_context::VariablesContext;
use apollo_compiler::ast::{Type, VariableDefinition};
use apollo_compiler::collections::{IndexMap, IndexSet};
use apollo_compiler::{Name, Node};
use cortenql_engine::api::engine_execution_context::EngineExecutionContext;
use cortenql_engine::api::required_selection_set_support::parse_variable_type_entries;
use cortenql_engine::api::variables_resolver::{ResolveContext, VariablesResolver};
use cortenql_engine::api::JsonMap;
use cortenql_errors::error::{Error, InvalidArgumentError};
use cortenql_errors::types::handle_module_errors_async;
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
    pub fn new(provider: VariablesProvider<A>) -> Result<Self, Error> {
        let mut types = IndexMap::default();
        for (name, text) in parse_variable_type_entries(provider.types())? {
            let variable_type = parse_variable_type(&name, &text)?;
            types.insert(name, variable_type);
        }
        let mut definitions = Vec::with_capacity(types.len());
        for (name, variable_type) in &types {
            definitions.push(define_variable(name, variable_type)?);
        }
        Ok(Self { provider, types, definitions })
    }

    /// Calls the provider with the arguments of the field. Fails if it fails, or
    /// if it does not return exactly the declared variables, or a value does not have the declared type.
    async fn provide(
        &self,
        arguments: Arc<JsonMap>,
        engine_context: &Arc<dyn EngineExecutionContext>,
    ) -> Result<JsonMap, Error> {
        let context = Context::from_engine(&**engine_context);
        let provider_context = VariablesContext::new(context.clone(), arguments)?;
        let provided =
            handle_module_errors_async("VariablesProvider", async { self.provider.provide(provider_context).await })
                .await?;
        let variables = provided.into_data(&context)?;
        self.check_names(&variables)?;
        // The argument that gets the value can accept a null, or have a default value for it.
        check_variable_values(engine_context.full_schema().schema(), &self.definitions, &variables)?;
        Ok(variables)
    }

    /// Fails if the provider returned a variable that it does not declare, or left one out.
    fn check_names(&self, variables: &JsonMap) -> Result<(), Error> {
        let is_extra = |name: &&String| !self.types.contains_key(*name);
        let is_missing = |name: &&String| !variables.contains_key(*name);
        let extra: Vec<_> = variables.keys().filter(is_extra).map(String::as_str).collect();
        let missing: Vec<_> = self.types.keys().filter(is_missing).map(String::as_str).collect();
        if extra.is_empty() && missing.is_empty() {
            return Ok(());
        }
        let (extra, missing) = (extra.join(","), missing.join(","));
        let message =
            format!("VariablesProvider returned invalid variables. Extra keys: {extra}. Missing keys: {missing}.");
        Err(Error::message(message))
    }
}

/// The type that a provider declares for a variable, such as `[Int!]`.
fn parse_variable_type(name: &str, text: &str) -> Result<Type, InvalidArgumentError> {
    let invalid = || InvalidArgumentError(format!("The variable '{name}' has the invalid type '{text}'"));
    let variable_type = Type::parse(text, "type").map_err(|_| invalid())?;
    // The parser ignores what follows the type.
    if variable_type.to_string() != text.replace(' ', "") {
        return Err(invalid());
    }
    Ok(variable_type)
}

/// The definition of a variable without a default value. Fails if the name is not one that GraphQL allows.
fn define_variable(name: &str, variable_type: &Type) -> Result<VariableDefinition, InvalidArgumentError> {
    let name = Name::new(name).map_err(|error| InvalidArgumentError(error.to_string()))?;
    Ok(VariableDefinition {
        name,
        ty: Node::new(variable_type.clone()),
        default_value: None,
        directives: Default::default(),
    })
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
    ) -> BoxFuture<'a, Result<JsonMap, Error>> {
        self.provide(resolve_context.arguments.clone(), context).boxed()
    }
}
