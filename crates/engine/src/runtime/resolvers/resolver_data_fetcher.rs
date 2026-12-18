use std::sync::Arc;

use apollo_compiler::Name;
use futures_util::future::{BoxFuture, FutureExt};
use viaduct_errors::throwable::Throwable;

use crate::api::caller::Caller;
use crate::api::engine_execution_context::EngineExecutionContext;
use crate::api::engine_object_data::SyncEngineObjectData;
use crate::api::engine_selection_set::EngineSelectionSet;
use crate::api::engine_value::EngineValue;
use crate::api::required_selection_set::RequiredSelectionSet;
use crate::api::result_path::ResultPath;
use crate::api::viaduct_data_fetching_environment::ViaductDataFetchingEnvironment;
use crate::api::viaduct_resolver_instrumentation::ResolverInstrumentationContext;
use crate::api::viaduct_tenant_name_context::ViaductTenantNameContext;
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
    type_name: Name,
    field_name: Name,
    tenant_name: Option<String>,
    dispatcher: Arc<InstrumentedFieldResolverDispatcher>,
}
impl ResolverDataFetcher {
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
    fn resolve(&self, _type_name: &str, _field_name: &str) -> Option<String> {
        None
    }
}
pub struct NoTenantNames;
impl TenantNameResolver for NoTenantNames {}

impl DataFetcher for ResolverDataFetcher {
    fn get(&self, environment: &Arc<DataFetchingEnvironment>) -> Outcome<Value<EngineValue>> {
        let resolver = Caller {
            tenant_name: self.tenant_name.clone(),
            type_name: self.type_name.to_string(),
            field_name: Some(self.field_name.to_string()),
        };
        let tenant = ViaductTenantNameContext::new(self.tenant_name.clone());
        let (dispatcher, environment) = (self.dispatcher.clone(), environment.clone());
        let scope = environment.parameters.scope().clone();
        let resolved = scope.start_deferred(tenant.scope(resolve(dispatcher, environment, resolver)));
        Ok(Value::from_deferred(resolved))
    }
}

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
    result: ObjectEngineResult,
    selections: Option<Arc<dyn EngineSelectionSet>>,
    error_message: &'static str,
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
