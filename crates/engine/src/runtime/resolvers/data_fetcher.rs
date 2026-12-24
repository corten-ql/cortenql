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
use crate::api::engine_object_data::{EngineObjectData, GraphQLObjectType};
use crate::api::engine_value::EngineValue;
use crate::api::error_reporter::Metadata;
use crate::api::graphql_error::GraphQLError;
use crate::api::resolver_metadata::ResolverMetadata;
use crate::api::result_path::ResultPath;
use crate::api::JsonMap;
use crate::runtime::execution::collect_fields::CollectedField;
use crate::runtime::execution::context::EngineExecutionContextImpl;
use crate::runtime::execution::introspection;
use crate::runtime::execution::needed_fields::ToldArguments;
use crate::runtime::execution::object_engine_result::Key;
use crate::runtime::execution::parameters::ExecutionParameters;
use crate::runtime::execution::subscription::{EventFetcher, StartFetcher, SubscriptionStep};
use crate::runtime::mat::{LedgerReader, ReadResult};
use crate::runtime::object_data::lazy::{as_object_data, LazyEngineObjectData};
use crate::runtime::resolvers::dispatcher::FieldResolverDispatcher;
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
        }))
    }
    /// The argument values, shared so that they can be passed on without a copy.
    pub fn shared_arguments(&self) -> &Arc<JsonMap> {
        &self.arguments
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
            return Ok(Value::Ready(properties.get(field_name.as_str()).cloned().unwrap_or_default().into()));
        }
        let Some(mut data) = as_object_data(source) else { return Ok(Value::Ready(EngineValue::Null)) };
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
            let value = sync.get_or_null(field_name)?;
            if !value.is_null() || sync.is_present(field_name) {
                return Ok(Value::Ready(value));
            }
            return Ok(Value::Ready(
                report_missing_field(environment, &sync.object_type().name, told).unwrap_or(value),
            ));
        }
        let environment = environment.clone();
        let scope = environment.parameters.scope().clone();
        Ok(scope.start(async move {
            let value = data.fetch_or_null(environment.field.field_name()).await?;
            if !value.is_null() || !is_missing(&data, &environment).await? {
                return Ok(value);
            }
            Ok(report_missing_field(&environment, &data.object_type().name, told).unwrap_or(value))
        }))
    }
}

/// Reads the field from a materialization.
pub(crate) struct LedgerDataFetcher {
    /// Reads values out of the materialization that the parent object came from.
    pub reader: LedgerReader,
    /// The key of the field in that materialization.
    pub key: Key,
}
impl DataFetcher for LedgerDataFetcher {
    fn get(&self, environment: &Arc<DataFetchingEnvironment>) -> Outcome<Value<EngineValue>> {
        let to_value = |read: ReadResult, environment: &DataFetchingEnvironment| {
            let report = || report_missing_field(environment, &environment.parent_type().name, ToldArguments::These);
            read.field_is_missing.then(report).flatten().unwrap_or(read.value)
        };
        if let Some(read) = self.reader.read_if_ready(&self.key)? {
            return Ok(Value::Ready(to_value(read, environment)));
        }
        let (reader, key, environment) = (self.reader.clone(), self.key.clone(), environment.clone());
        let scope = environment.parameters.scope().clone();
        Ok(scope.start(async move { Ok(to_value(reader.read(&key).await?, &environment)) }))
    }
}

/// Whether the object did not contain the field, as opposed to containing a null.
///
/// `false` if this cannot be found out: the object is not the output of a resolver, or its selections cannot be
/// read. A cancellation is passed on as `Err`.
async fn is_missing(data: &Arc<dyn EngineObjectData>, environment: &DataFetchingEnvironment) -> Outcome<bool> {
    if !environment.parameters.is_from_resolver {
        return Ok(false);
    }
    match data.fetch_selections().await {
        Ok(selections) => Ok(!selections.iter().any(|selection| selection == environment.field.field_name().as_str())),
        Err(failure) if failure.is_cancellation() => Err(failure),
        Err(_) => Ok(false),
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

/// Reports the field if a resolver is responsible for the object. Gives a value that has an error, if
/// the request wants that.
fn report_missing_field(
    environment: &DataFetchingEnvironment,
    object_type: &Name,
    told: ToldArguments,
) -> Option<EngineValue> {
    if !environment.parameters.is_from_resolver {
        return None;
    }
    let request = &environment.parameters.request;
    let field_name = environment.field.field_name().to_string();
    let exception: Throwable = ResolverOutputMissingFieldException {
        object_type: object_type.to_string(),
        field_name: field_name.clone(),
        depends_on_data: told == ToldArguments::None,
    }
    .into();
    let message = (*exception).to_string();
    let metadata = Metadata {
        field_name: Some(field_name),
        parent_type: Some(object_type.to_string()),
        is_framework_error: Some(false),
        request_context: request.request_context.clone(),
        ..Metadata::default()
    };
    request.missing_field_reporter.report_resolver_error(&exception, &message, &metadata);
    request.missing_field_errors_enabled.then(|| {
        let code = JsonValue::from(ResolverOutputMissingFieldException::GRAPHQL_ERROR_CODE);
        let extensions = Some(JsonMap::from_iter([("code".to_owned(), code)]));
        let error = GraphQLError { extensions, ..environment.error(message) };
        DataFetcherResult { errors: vec![error], ..DataFetcherResult::default() }.into()
    })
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
