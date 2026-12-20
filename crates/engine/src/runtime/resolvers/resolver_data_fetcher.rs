//! The fetcher of a field that has a resolver.
//!
//! [`ResolverDataFetcher`] is created by `data_fetcher_for` for each field with a resolver. It resolves the
//! variables of the required selection sets, wraps the parent and query results as lazily read data, and calls the
//! dispatcher of the resolver in the request scope, under the tenant name of the field.
use std::sync::Arc;

use apollo_compiler::Name;
use cortenql_errors::throwable::Throwable;
use futures_util::future::{BoxFuture, FutureExt};

use crate::api::caller::Caller;
use crate::api::data_fetching_environment::CortenQLDataFetchingEnvironment;
use crate::api::engine_execution_context::EngineExecutionContext;
use crate::api::engine_object_data::SyncEngineObjectData;
use crate::api::engine_selection_set::EngineSelectionSet;
use crate::api::engine_value::EngineValue;
use crate::api::required_selection_set::RequiredSelectionSet;
use crate::api::resolver_instrumentation::ResolverInstrumentationContext;
use crate::api::result_path::ResultPath;
use crate::api::tenant_name_context::CortenQLTenantNameContext;
use crate::deferred::deferred::Outcome;
use crate::runtime::execution::field_helpers::{engine_selection_set, VariableSource};
use crate::runtime::execution::object_engine_result::ObjectEngineResult;
use crate::runtime::execution::parameters::ExecutionParameters;
use crate::runtime::instrumentation::dispatchers::InstrumentedFieldResolverDispatcher;
use crate::runtime::object_data::sync::Reader;
use crate::runtime::resolvers::data_fetcher::{DataFetcher, DataFetchingEnvironment};
use crate::runtime::resolvers::dispatcher::{EngineObjectDataFactory, FieldResolverDispatcher};
use crate::runtime::value::Value;

/// Runs the resolver of a field, with the objects that it requires.
pub struct ResolverDataFetcher {
    /// The type that declares the field.
    type_name: Name,
    /// The field that the resolver is for.
    field_name: Name,
    /// The tenant that owns the field, if the request can tell.
    tenant_name: Option<String>,
    /// The dispatcher of the resolver, wrapped with the resolver instrumentation of the request.
    dispatcher: Arc<InstrumentedFieldResolverDispatcher>,
}
impl ResolverDataFetcher {
    /// Creates the fetcher of `type_name.field_name`, with the instrumentation and tenant names of the request.
    pub fn new(
        type_name: &Name,
        field_name: &Name,
        dispatcher: Arc<dyn FieldResolverDispatcher>,
        parameters: &ExecutionParameters,
    ) -> Self {
        Self {
            type_name: type_name.clone(),
            field_name: field_name.clone(),
            tenant_name: parameters.request.tenant_name_resolver.resolve(type_name, field_name),
            dispatcher: Arc::new(InstrumentedFieldResolverDispatcher {
                dispatcher,
                instrumentation: parameters.request.resolver_instrumentation.clone(),
                coordinate: Some((type_name.to_string(), field_name.to_string())),
            }),
        }
    }
}

/// Finds the tenant that a field belongs to. By default, none is known.
pub trait TenantNameResolver: Send + Sync {
    /// The name of the tenant that owns the field, or `None` if it is unknown.
    fn resolve(&self, _type_name: &str, _field_name: &str) -> Option<String> {
        None
    }
}
/// Knows no tenant names.
pub struct NoTenantNames;
impl TenantNameResolver for NoTenantNames {}

impl DataFetcher for ResolverDataFetcher {
    fn get(&self, environment: &Arc<DataFetchingEnvironment>) -> Outcome<Value<EngineValue>> {
        let resolver = Caller {
            tenant_name: self.tenant_name.clone(),
            type_name: self.type_name.to_string(),
            field_name: Some(self.field_name.to_string()),
        };
        let tenant = CortenQLTenantNameContext::new(self.tenant_name.clone());
        let (dispatcher, environment) = (self.dispatcher.clone(), environment.clone());
        let scope = environment.parameters.scope().clone();
        let resolved = scope.start_deferred(tenant.scope(resolve(dispatcher, environment, resolver)));
        Ok(Value::from_deferred(resolved))
    }
}

/// Calls the resolver of the field of `environment`.
///
/// The variables of both required selection sets are resolved before the call, so a failure there fails the
/// field. The selections themselves are only waited for when the resolver reads `object_value` or `query_value`.
async fn resolve(
    dispatcher: Arc<InstrumentedFieldResolverDispatcher>,
    environment: Arc<DataFetchingEnvironment>,
    resolver: Caller,
) -> Outcome<EngineValue> {
    let parameters = &environment.parameters;
    let context = environment.context_impl().with_resolver(resolver);
    let source = VariableSource {
        context: context.clone(),
        arguments: environment.shared_arguments().clone(),
        current_result: parameters.current_object_engine_result.clone(),
        query_result: parameters.query_engine_result.clone(),
        instrumentation: None,
    };
    let object_value = Arc::new(RequiredData {
        result: source.current_result.clone(),
        selections: selections(&source, dispatcher.object_selection_set()).await?,
        error_message: "add it to @Resolver's objectValueFragment before accessing it via Context.objectValue",
        path: environment.path().parent().cloned(),
    });
    let query_value = Arc::new(RequiredData {
        result: source.query_result.clone(),
        selections: selections(&source, dispatcher.query_selection_set()).await?,
        error_message: "add it to @Resolver's queryValueFragment before accessing it via Context.queryValue",
        path: Some(ResultPath::root()),
    });
    let selected = engine_selection_set(parameters, &context)?;
    let arguments = environment.arguments().clone();
    let context: Arc<dyn EngineExecutionContext> = Arc::new(context);
    dispatcher.resolve(arguments, object_value, query_value, selected, &context, None).await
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

/// The selections that a resolver requires. They are only waited for if the resolver wants them.
struct RequiredData {
    /// The object result that the selections are read from.
    result: ObjectEngineResult,
    /// `None` if the resolver requires nothing: reading any field then fails.
    selections: Option<Arc<dyn EngineSelectionSet>>,
    /// Tells the author of the resolver how to fix a read of a field that was not required.
    error_message: &'static str,
    /// The path of the object in the response, for errors.
    path: Option<ResultPath>,
}
impl EngineObjectDataFactory for RequiredData {
    fn create<'a>(
        &'a self,
        instrumentation: Option<&'a ResolverInstrumentationContext>,
    ) -> BoxFuture<'a, Result<Arc<dyn SyncEngineObjectData>, Throwable>> {
        async move {
            let reader = Reader { error_message: self.error_message, skip_access_check: false, instrumentation };
            let data = reader.read(&self.result, self.selections.as_ref(), self.path.as_ref()).await?;
            Ok(Arc::new(data) as Arc<dyn SyncEngineObjectData>)
        }
        .boxed()
    }
}
