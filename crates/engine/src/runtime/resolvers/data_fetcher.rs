//! Gets the values of fields.
//!
//! [`DataFetcher`] is what execution calls for one field, with a [`DataFetchingEnvironment`] that describes it.
//! [`data_fetcher_for`] picks the fetcher: the resolver of the field, introspection, or a fetcher that reads the
//! field from the value of the parent. The fetchers that read from the parent also notice when a resolver returned
//! an object without a selected field, and report it as a [`ResolverOutputMissingFieldException`].
use std::any::Any;
use std::fmt;
use std::sync::{Arc, LazyLock, OnceLock};

use apollo_compiler::ast::{Field, FieldDefinition};
use apollo_compiler::{Name, Node};
use cortenql_errors::throwable::{CortenQLException, IllegalStateException, Throwable};
use cortenql_graphql::source_location::SourceLocation;
use serde_json::Value as JsonValue;

use crate::api::data_fetching_environment::CortenQLDataFetchingEnvironment;
use crate::api::engine_execution_context::EngineExecutionContext;
use crate::api::engine_object_data::GraphQLObjectType;
use crate::api::engine_value::EngineValue;
use crate::api::error_reporter::Metadata;
use crate::api::graphql_error::GraphQLError;
use crate::api::resolver_metadata::ResolverMetadata;
use crate::api::result_path::ResultPath;
use crate::api::JsonMap;
use crate::runtime::execution::collect_fields::CollectedField;
use crate::runtime::execution::context::EngineExecutionContextImpl;
use crate::runtime::execution::field_helpers::ResolvedVariables;
use crate::runtime::execution::introspection;
use crate::runtime::execution::needed_fields::ToldArguments;
use crate::runtime::execution::parameters::ExecutionParameters;
use crate::runtime::execution::subscription::{EventFetcher, StartFetcher, SubscriptionStep};
use crate::runtime::object_data::lazy::{as_object_data, LazyEngineObjectData};
use crate::runtime::object_data::sync::UnreadableException;
use crate::runtime::resolvers::dispatcher::FieldResolverDispatcher;
use crate::runtime::resolvers::exception_handler::report;
use crate::runtime::resolvers::resolver_data_fetcher::ResolverDataFetcher;
use crate::runtime::value::Outcome;
use crate::runtime::value::Value;

/// Gets the value of a field. A value can be a [`DataFetcherResult`], as an opaque value.
pub trait DataFetcher: Send + Sync {
    /// Starts fetching the value. The result is either ready or pending.
    ///
    /// `Err` is for failures before the fetch starts; a failure of the fetch itself is in the pending value.
    fn get(&self, environment: &Arc<DataFetchingEnvironment>) -> Outcome<Value<EngineValue>>;
}

/// A value with errors. Items of a list can be such results too.
#[derive(Debug, Clone, Default)]
pub struct DataFetcherResult {
    /// The value of the field.
    pub data: EngineValue,
    /// Errors to add to the response for this field.
    pub errors: Vec<GraphQLError>,
    /// Says that there is no value, so that the null in `data` is not one. An access check or a
    /// resolver that requires the field gets this failure.
    pub missing: Option<Throwable>,
}
impl From<DataFetcherResult> for EngineValue {
    fn from(result: DataFetcherResult) -> Self {
        Self::Opaque(Arc::new(result))
    }
}

/// What a data fetcher knows about its field.
pub struct DataFetchingEnvironment {
    /// The execution parameters of the field: its path, parent object, plan and request.
    pub parameters: Arc<ExecutionParameters>,
    /// The field as collected from the plan, with all its occurrences.
    pub field: Arc<CollectedField>,
    /// The definition of the field in the schema.
    definition: Node<FieldDefinition>,
    /// The argument values, with variables and defaults applied.
    arguments: Arc<JsonMap>,
    /// The AST nodes of all occurrences, built on first use.
    merged_field: OnceLock<Vec<Node<Field>>>,
    /// The context of this field, built on first use.
    context: OnceLock<Arc<dyn EngineExecutionContext>>,
    /// The variables of what the resolver and the checker of the field require.
    resolved_variables: OnceLock<Arc<ResolvedVariables>>,
}
impl DataFetchingEnvironment {
    /// Fails if the parameters are not for a field, or if its arguments are invalid.
    pub fn new(parameters: &Arc<ExecutionParameters>) -> Outcome<Arc<Self>> {
        Self::with_arguments(parameters, parameters.step_info.arguments()?)
    }
    /// For the handler of a failure. The arguments are empty if they are what is invalid. Fails if the parameters
    /// are not for a field.
    pub fn of_failure(parameters: &Arc<ExecutionParameters>) -> Outcome<Arc<Self>> {
        Self::with_arguments(parameters, parameters.step_info.arguments().unwrap_or_default())
    }
    fn with_arguments(parameters: &Arc<ExecutionParameters>, arguments: Arc<JsonMap>) -> Outcome<Arc<Self>> {
        Ok(Arc::new(Self {
            field: parameters.field()?.clone(),
            definition: parameters.step_info.field_definition()?.clone(),
            arguments,
            parameters: parameters.clone(),
            merged_field: OnceLock::new(),
            context: OnceLock::new(),
            resolved_variables: OnceLock::new(),
        }))
    }
    /// The argument values, shared so that they can be passed on without a copy.
    pub fn shared_arguments(&self) -> &Arc<JsonMap> {
        &self.arguments
    }
    /// The variables of what the resolver and the checker of this field require, as far as they are resolved.
    pub fn resolved_variables(&self) -> &Arc<ResolvedVariables> {
        self.resolved_variables.get_or_init(Arc::default)
    }
    /// The engine execution context of this field.
    pub fn context_impl(&self) -> EngineExecutionContextImpl {
        let mut context = self.parameters.engine_execution_context();
        context.field_path = Some(self.path().clone());
        context
    }
    /// Where the first occurrence of the field is in its document, if that is known.
    pub fn location(&self) -> Option<SourceLocation> {
        field_location(&self.parameters, &self.field)
    }
    /// The resolver that resolves this field, possibly as part of an object above it.
    pub fn resolver_metadata(&self) -> Option<&ResolverMetadata> {
        let (type_name, field_name) = self.field.field().resolved_by_coordinate.as_ref()?;
        let resolver = self.parameters.request.dispatcher_registry.field_resolver(type_name, field_name)?;
        Some(resolver.resolver_metadata())
    }
    /// An error at this field. graphql-java: `GraphqlErrorBuilder.newError(environment)`.
    pub fn error(&self, message: impl Into<String>) -> GraphQLError {
        GraphQLError {
            locations: Some(self.location().into_iter().collect()),
            path: Some(self.path().clone()),
            ..GraphQLError::new(message)
        }
    }
}
impl CortenQLDataFetchingEnvironment for DataFetchingEnvironment {
    fn engine_execution_context(&self) -> &Arc<dyn EngineExecutionContext> {
        self.context.get_or_init(|| Arc::new(self.context_impl()))
    }
    fn merged_field(&self) -> &[Node<Field>] {
        let fields = || self.field.occurrences().iter().map(|occurrence| occurrence.field.field.clone()).collect();
        self.merged_field.get_or_init(fields)
    }
    fn field_definition(&self) -> &Node<FieldDefinition> {
        &self.definition
    }
    fn parent_type(&self) -> &GraphQLObjectType {
        self.parameters.current_object_engine_result.object_type()
    }
    fn arguments(&self) -> &JsonMap {
        &self.arguments
    }
    fn path(&self) -> &ResultPath {
        self.parameters.path()
    }
}

/// Where the field is in the document. Required selections have their own document.
pub fn field_location(parameters: &ExecutionParameters, field: &CollectedField) -> Option<SourceLocation> {
    parameters.plan.query_plan.fragments.source.source_location(field.field().field.location())
}

/// The data fetcher of a field, before other instrumentation. Upstream finds it in the code registry
/// of the schema, and `ResolverDataFetcherInstrumentation` replaces it if there is a resolver.
pub fn data_fetcher_for(parameters: &ExecutionParameters, field_name: &Name) -> Arc<dyn DataFetcher> {
    static PROPERTY: LazyLock<Arc<dyn DataFetcher>> = LazyLock::new(|| Arc::new(PropertyDataFetcher));
    static INTROSPECTION: LazyLock<Arc<dyn DataFetcher>> =
        LazyLock::new(|| Arc::new(introspection::IntrospectionDataFetcher));

    let object = &parameters.current_object_engine_result;
    let object_type = object.object_type();
    if field_name.starts_with("__") || object_type.name.starts_with("__") {
        return INTROSPECTION.clone();
    }
    let resolver = |resolver: &Arc<dyn FieldResolverDispatcher>| -> Arc<dyn DataFetcher> {
        Arc::new(ResolverDataFetcher::new(&object_type.name, field_name, resolver.clone()))
    };
    let resolver =
        || parameters.request.dispatcher_registry.field_resolver(&object_type.name, field_name).map(resolver);
    if let Some(step) = &parameters.request.subscription {
        let root = &parameters.schema().schema().schema_definition.subscription;
        if root.as_ref().is_some_and(|root| root.name == object_type.name) {
            return match &**step {
                SubscriptionStep::Event { event, .. } => Arc::new(EventFetcher(event.clone())),
                SubscriptionStep::Start(_) => match resolver() {
                    Some(resolver) => Arc::new(StartFetcher { resolver, step: step.clone() }),
                    None => {
                        let message =
                            format!("{}.{field_name} has no resolver that gives its events", object_type.name);
                        Arc::new(EventFetcher(Err(IllegalStateException(message).into())))
                    }
                },
            };
        }
    }
    resolver().unwrap_or_else(|| PROPERTY.clone())
}

/// Reads the field from the source. Upstream: `ViaductWiringFactory.getDefaultDataFetcher`.
struct PropertyDataFetcher;
impl DataFetcher for PropertyDataFetcher {
    fn get(&self, environment: &Arc<DataFetchingEnvironment>) -> Outcome<Value<EngineValue>> {
        let source = &environment.parameters.source;
        let field_name = environment.field.field_name();
        if let EngineValue::Scalar(JsonValue::Object(properties)) = source {
            let value = properties.get(field_name.as_str()).cloned().map(EngineValue::from);
            return Ok(Value::Ready(value.unwrap_or_else(|| missing_field(environment, ToldArguments::These))));
        }
        let Some(mut data) = as_object_data(source) else {
            return Ok(Value::Ready(missing_field(environment, ToldArguments::These)));
        };
        // The object that a resolver returned for a node does not need to have the id, but the reference has it.
        if field_name != "id" && LazyEngineObjectData::of(&data).is_some() {
            data = environment.parameters.current_object_engine_result.data().unwrap_or(data);
        }
        let told = ToldArguments::of(&environment.parameters, environment.arguments())?;
        if told == ToldArguments::Others {
            let object_type = data.object_type().name.to_string();
            return Err(DifferentArgumentsException { object_type, field_name: field_name.to_string() }.into());
        }
        if let Some(sync) = data.as_sync() {
            let value = sync.get_field(field_name, environment.arguments(), environment.field.response_key());
            return value_or_missing(environment, told, value).map(Value::Ready);
        }
        let environment = environment.clone();
        let scope = environment.parameters.scope().clone();
        Ok(scope.start(async move {
            let field = &environment.field;
            let value = data.fetch_field(field.field_name(), environment.arguments(), field.response_key()).await;
            value_or_missing(&environment, told, value)
        }))
    }
}

/// A resolver returned an object without a field that was selected.
#[derive(Debug)]
pub struct ResolverOutputMissingFieldException {
    /// The type of the object that the resolver returned.
    object_type: String,
    /// The selected field that the object did not have.
    field_name: String,
    /// Whether the resolver could not be told about the field, because its arguments depend on data.
    depends_on_data: bool,
}
impl ResolverOutputMissingFieldException {
    /// The `code` extension of the error that the client sees.
    pub const GRAPHQL_ERROR_CODE: &'static str = "CORTENQL_RESOLVER_OUTPUT_MISSING_FIELD";
}
impl fmt::Display for ResolverOutputMissingFieldException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Resolver output did not contain requested field `{}.{}`", self.object_type, self.field_name)?;
        if self.depends_on_data {
            f.write_str(". Its arguments depend on other fields, so give the field a resolver of its own")?;
        }
        Ok(())
    }
}
impl std::error::Error for ResolverOutputMissingFieldException {}
impl CortenQLException for ResolverOutputMissingFieldException {}

/// A field without a resolver is needed with different arguments, and its object is from a selective resolver.
#[derive(Debug)]
pub struct DifferentArgumentsException {
    /// The type of the object that the resolver returned.
    object_type: String,
    /// The field, which has one value in that object.
    field_name: String,
}
impl fmt::Display for DifferentArgumentsException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self { object_type, field_name } = self;
        write!(
            f,
            "`{object_type}.{field_name}` is needed with different arguments, but the selective resolver that returned \
             its object can only give one value. Give the field a resolver of its own"
        )
    }
}
impl std::error::Error for DifferentArgumentsException {}
impl CortenQLException for DifferentArgumentsException {}

/// The value that was read from an object, or what stands for a missing one.
fn value_or_missing(
    environment: &DataFetchingEnvironment,
    told: ToldArguments,
    value: Outcome<Option<EngineValue>>,
) -> Outcome<EngineValue> {
    match value {
        Ok(value) => Ok(value.unwrap_or_else(|| missing_field(environment, told))),
        // The resolver returned an object that it had read itself, where the field was missing already.
        Err(failure) => match failure.downcast_ref::<UnreadableException>() {
            Some(UnreadableException { reason }) if reason.is::<ResolverOutputMissingFieldException>() => {
                Ok(missing_result(environment, reason.clone()))
            }
            _ => Err(failure),
        },
    }
}

/// The result of a field that its object does not have. Reports it if a resolver is responsible for the object.
fn missing_field(environment: &DataFetchingEnvironment, told: ToldArguments) -> EngineValue {
    let request = &environment.parameters.request;
    let object_type = environment.parameters.current_object_engine_result.object_type().name.to_string();
    let field_name = environment.field.field_name().to_string();
    let exception: Throwable = ResolverOutputMissingFieldException {
        object_type: object_type.clone(),
        field_name: field_name.clone(),
        depends_on_data: told == ToldArguments::None,
    }
    .into();
    if environment.parameters.is_from_resolver {
        let metadata = Metadata {
            field_name: Some(field_name),
            parent_type: Some(object_type),
            is_framework_error: Some(false),
            request_context: request.request_context.clone(),
            ..Metadata::default()
        };
        report(&*request.missing_field_reporter, &exception, &(*exception).to_string(), &metadata);
    }
    missing_result(environment, exception)
}

/// The client gets null, with an error only if the service wants that. Access checks and resolvers always get `missing`.
fn missing_result(environment: &DataFetchingEnvironment, missing: Throwable) -> EngineValue {
    let is_error =
        environment.parameters.request.missing_field_errors_enabled && environment.parameters.is_from_resolver;
    let error = is_error.then(|| {
        let code = JsonValue::from(ResolverOutputMissingFieldException::GRAPHQL_ERROR_CODE);
        let extensions = Some(JsonMap::from_iter([("code".to_owned(), code)]));
        GraphQLError { extensions, ..environment.error((*missing).to_string()) }
    });
    DataFetcherResult { data: EngineValue::Null, errors: error.into_iter().collect(), missing: Some(missing) }.into()
}

/// The result that an opaque value is, if any.
pub(crate) fn as_fetcher_result(value: &EngineValue) -> Option<&DataFetcherResult> {
    match value {
        EngineValue::Opaque(value) => {
            let value: &(dyn Any + Send + Sync) = &**value;
            value.downcast_ref()
        }
        _ => None,
    }
}
