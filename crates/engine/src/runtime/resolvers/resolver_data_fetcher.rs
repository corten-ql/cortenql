//! The fetcher of a field that has a resolver.
//!
//! [`ResolverDataFetcher`] is created by `data_fetcher_for` for each field with a resolver. It resolves the
//! variables of the required selection sets, wraps the parent and query results as lazily read data, and calls the
//! dispatcher of the resolver in the request scope.
use std::sync::Arc;

use apollo_compiler::Name;
use cortenql_errors::throwable::Throwable;
use futures_util::future::{ready, BoxFuture, FutureExt};

use crate::api::caller::Caller;
use crate::api::engine_execution_context::EngineExecutionContext;
use crate::api::engine_object_data::SyncEngineObjectData;
use crate::api::engine_selection_set::EngineSelectionSet;
use crate::api::engine_value::EngineValue;
use crate::api::required_selection_set::RequiredSelectionSet;
use crate::runtime::execution::field_helpers::{engine_selection_set, VariableSource};
use crate::runtime::execution::object_engine_result::ObjectEngineResult;
use crate::runtime::object_data::sync::Reader;
use crate::runtime::resolvers::data_fetcher::{DataFetcher, DataFetchingEnvironment};
use crate::runtime::resolvers::dispatcher::EngineObjectDataFactory;
use crate::runtime::resolvers::loaders::FieldResolverDispatcher;
use crate::runtime::value::Outcome;
use crate::runtime::value::Value;

/// Runs the resolver of a field, with the objects that it requires.
pub struct ResolverDataFetcher {
    /// The type that declares the field.
    type_name: Name,
    /// The field that the resolver is for.
    field_name: Name,
    /// The module that the resolver belongs to, if its metadata says so.
    module_name: Option<String>,
    /// The dispatcher of the resolver.
    dispatcher: Arc<FieldResolverDispatcher>,
}
impl ResolverDataFetcher {
    /// Creates the fetcher of `type_name.field_name`.
    pub fn new(type_name: &Name, field_name: &Name, dispatcher: Arc<FieldResolverDispatcher>) -> Self {
        let module = dispatcher.resolver_metadata().module_metadata.as_ref();
        Self {
            type_name: type_name.clone(),
            field_name: field_name.clone(),
            module_name: module.and_then(|module| module.name.clone()),
            dispatcher,
        }
    }
}

impl DataFetcher for ResolverDataFetcher {
    fn get(&self, environment: &Arc<DataFetchingEnvironment>) -> Outcome<Value<EngineValue>> {
        let resolver = Caller {
            module_name: self.module_name.clone(),
            type_name: self.type_name.to_string(),
            field_name: Some(self.field_name.to_string()),
        };
        let (dispatcher, environment) = (self.dispatcher.clone(), environment.clone());
        let scope = environment.parameters.scope().clone();
        Ok(scope.start(resolve(dispatcher, environment, resolver)))
    }
}

/// Calls the resolver of the field of `environment`.
///
/// The variables of both required selection sets are resolved before the call, so a failure there fails the
/// field. The selections themselves are only waited for when the resolver reads `object_value` or `query_value`.
async fn resolve(
    dispatcher: Arc<FieldResolverDispatcher>,
    environment: Arc<DataFetchingEnvironment>,
    resolver: Caller,
) -> Outcome<EngineValue> {
    let parameters = &environment.parameters;
    let context = environment.context_impl().with_resolver(resolver);
    let source = VariableSource {
        context: context.clone(),
        arguments: environment.shared_arguments().clone(),
        current_result: parameters.current_object_engine_result.clone(),
        query_result: parameters.plan.query_engine_result.clone(),
        resolved: environment.resolved_variables().clone(),
    };
    let object_value: Arc<dyn EngineObjectDataFactory> = match environment.known_object() {
        Some(known) => Arc::new(KnownData(known.clone())),
        None => Arc::new(RequiredData {
            result: source.current_result.clone(),
            selections: selections(&source, dispatcher.object_selection_set()).await?,
            error_message: OBJECT_VALUE_MESSAGE,
        }),
    };
    let query_value = Arc::new(RequiredData {
        result: source.query_result.clone(),
        selections: selections(&source, dispatcher.query_selection_set()).await?,
        error_message: "add it to @Resolver's queryValueFragment before accessing it via Context.queryValue",
    });
    let selected = engine_selection_set(parameters, &context, false)?;
    let arguments = environment.shared_arguments().clone();
    let context: Arc<dyn EngineExecutionContext> = Arc::new(context);
    dispatcher.resolve(arguments, object_value, query_value, selected, &context).await
}

/// The required selections with the values of their variables, or `None` if nothing is required.
async fn selections(
    source: &VariableSource,
    required: Option<&Arc<RequiredSelectionSet>>,
) -> Outcome<Option<Arc<dyn EngineSelectionSet>>> {
    match required {
        Some(required) => source.selections(required).await.map(Some),
        None => Ok(None),
    }
}

/// Tells the author of a resolver how to fix a read of a field of its object that was not required.
pub(crate) const OBJECT_VALUE_MESSAGE: &str =
    "add it to @Resolver's objectValueFragment before accessing it via Context.objectValue";

/// What a resolver requires, if all of it was in memory.
struct KnownData(Arc<dyn SyncEngineObjectData>);
impl EngineObjectDataFactory for KnownData {
    fn create(&self) -> BoxFuture<'_, Result<Arc<dyn SyncEngineObjectData>, Throwable>> {
        ready(Ok(self.0.clone())).boxed()
    }
    fn known(&self) -> Option<&Arc<dyn SyncEngineObjectData>> {
        Some(&self.0)
    }
}

/// The selections that a resolver requires. They are only waited for if the resolver wants them.
struct RequiredData {
    /// The object result that the selections are read from.
    result: ObjectEngineResult,
    /// `None` if the resolver requires nothing: reading any field then fails.
    selections: Option<Arc<dyn EngineSelectionSet>>,
    /// Tells the author of the resolver how to fix a read of a field that was not required.
    error_message: &'static str,
}
impl EngineObjectDataFactory for RequiredData {
    fn create(&self) -> BoxFuture<'_, Result<Arc<dyn SyncEngineObjectData>, Throwable>> {
        async move {
            let reader = Reader { error_message: self.error_message, skip_access_check: false };
            let data = reader.read(&self.result, self.selections.as_ref()).await?;
            Ok(Arc::new(data) as Arc<dyn SyncEngineObjectData>)
        }
        .boxed()
    }
}
