//! [`CortenQLBuilder`]: the settings of a service, and how a `CortenQL` is built from them.
use std::sync::Arc;
use std::time::Duration;

use cortenql_engine::api::checker_executor::CheckerExecutorFactory;
use cortenql_engine::api::engine_schema::EngineSchema;
use cortenql_engine::api::error_reporter::ErrorReporter;
use cortenql_engine::api::exceptions::GraphQLBuildError;
use cortenql_engine::api::global_id_codec::GlobalIDCodec;
use cortenql_engine::api::resolver_error_builder::{NoopResolverErrorBuilder, ResolverErrorBuilder};
use cortenql_engine::api::services::Services;
use cortenql_engine::runtime::instrumentation::Instrumentation;
use cortenql_engine::runtime::module_loading::default_id_validator::validate_default_ids;
use cortenql_engine::runtime::module_loading::dispatcher_registry_factory::DispatcherRegistryFactory;
use cortenql_engine::runtime::module_loading::module_resolvers::ModuleResolvers;
use cortenql_engine::runtime::query_plan::cached::MeterRegistry;
use cortenql_engine::runtime::resolvers::dispatcher::DispatcherRegistry;
use cortenql_engine::runtime::resolvers::exception_handler::CortenQLDataFetcherExceptionHandler;
use cortenql_engine::wiring::builtin_resolvers::builtin_modules;
use cortenql_engine::wiring::engine_configuration::EngineConfiguration;
use cortenql_engine::wiring::engine_factory::EngineFactory;
use cortenql_errors::throwable::{IllegalArgumentException, Throwable};

use crate::access_checks::CombinedCheckers;
use crate::cortenql::CortenQL;
use crate::document_provider::{CachingPreparsedDocumentProvider, DocumentProviderFactory, DEFAULT_MAXIMUM_BYTES};
use crate::engine_registry::EngineRegistry;
use crate::schema_configuration::{SchemaConfiguration, ScopeConfig};
use crate::schema_registry::SchemaRegistry;

/// Creates the factory of access checks once the full schema is known.
type CheckerExecutorFactoryCreator =
    Arc<dyn Fn(&EngineSchema) -> Result<Arc<dyn CheckerExecutorFactory>, Throwable> + Send + Sync>;

/// Makes the resolvers of modules when the service is built, with what the app gives them.
type ModuleSource = Arc<dyn Fn(&Services) -> Result<Vec<ModuleResolvers>, Throwable> + Send + Sync>;

/// The settings of a service. Create one with `CortenQL::builder()`.
///
/// It needs at least its schema ([`with_schema_configuration`](Self::with_schema_configuration)), and normally
/// the resolvers of its modules ([`with_modules`](Self::with_modules)). Everything else has a default.
/// [`build`](Self::build) validates the schema and the modules, so a service with a missing resolver or an
/// invalid required selection does not start.
///
/// Upstream reads some of the settings from a flag manager.
///
/// ```
/// # use cortenql::prelude::*;
/// # mod schema {
/// #     cortenql::schema!("../cortenql/schema/greetings.graphqls");
/// # }
/// # #[resolver]
/// # async fn greeting(_: FieldContext<schema::query::Greeting>) -> FieldResult<schema::query::Greeting> {
/// #     Ok("Hello, World!".into())
/// # }
/// # #[tokio::main(flavor = "current_thread")]
/// # async fn main() -> Result<()> {
/// let cortenql = CortenQL::builder()
///     .with_schema_configuration(SchemaConfiguration::from_sdl("extend type Query { greeting: String! @resolver }"))
///     .with_modules(load_modules([resolvers!("greetings")?])?)
///     .build()
///     .await?;
/// # Ok(())
/// # }
/// ```
#[derive(Clone)]
pub struct CortenQLBuilder {
    engine_configuration: EngineConfiguration,
    resolver_error_builder: Arc<dyn ResolverErrorBuilder>,
    schema_configuration: Option<SchemaConfiguration>,
    /// Replaces the scopes of the schema configuration.
    scopes: Option<Vec<ScopeConfig>>,
    /// Without it, each engine caches documents up to `document_cache_bytes`.
    document_provider_factory: Option<DocumentProviderFactory>,
    document_cache_bytes: u64,
    modules: Vec<ModuleResolvers>,
    /// Where `compose` has its modules.
    module_source: Option<ModuleSource>,
    /// What the app gives to those modules.
    services: Services,
    has_builtin_resolvers: bool,
    checker_executor_factory_creators: Vec<CheckerExecutorFactoryCreator>,
    lenient_resolver_validation: bool,
}
impl Default for CortenQLBuilder {
    fn default() -> Self {
        Self {
            engine_configuration: EngineConfiguration::default(),
            resolver_error_builder: Arc::new(NoopResolverErrorBuilder),
            schema_configuration: None,
            scopes: None,
            document_provider_factory: None,
            document_cache_bytes: DEFAULT_MAXIMUM_BYTES,
            modules: Vec::new(),
            module_source: None,
            services: Services::default(),
            has_builtin_resolvers: true,
            checker_executor_factory_creators: Vec::new(),
            lenient_resolver_validation: false,
        }
    }
}

impl CortenQLBuilder {
    /// The schema, and which schemas clients can use. Required.
    pub fn with_schema_configuration(mut self, schema_configuration: SchemaConfiguration) -> Self {
        self.schema_configuration = Some(schema_configuration);
        self
    }
    /// Replaces the schemas that clients can use, as [`SchemaConfiguration::with_scopes`] does. For a service that
    /// gets its schema from its modules. It does not matter whether the schema is set before or after.
    pub fn with_scopes(mut self, scopes: impl IntoIterator<Item = ScopeConfig>) -> Self {
        self.scopes = Some(scopes.into_iter().collect());
        self
    }
    /// Adds the resolvers of modules, as `load_modules` returns them. Can be called
    /// several times.
    pub fn with_modules(mut self, modules: impl IntoIterator<Item = ModuleResolvers>) -> Self {
        self.modules.extend(modules);
        self
    }
    /// Gives a service to the resolvers of all modules, such as a database. A resolver takes it as a parameter,
    /// `database: &Database`. There is one service of each type, and a second one replaces the first.
    ///
    /// It is used in place of what a module makes for this type with `#[provide]`, so a test can give a fake. For a
    /// resolver that takes a `&dyn Mailer`, give an `Arc<dyn Mailer>`: `let mailer: Arc<dyn Mailer> = Arc::new(Fake);`.
    ///
    /// Only for modules that are made by `module!`, and `build` fails if none of them needs the service. The resolvers
    /// of a module that is put together by hand have theirs from `resolvers!`.
    ///
    /// ```no_run
    /// # use cortenql::prelude::*;
    /// # struct Database;
    /// # async fn example(accounts: Module, posts: Module, database: std::sync::Arc<Database>) -> Result<()> {
    /// let service = compose([accounts, posts])?.provide(database).build().await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn provide<T: ?Sized + Send + Sync + 'static>(mut self, service: Arc<T>) -> Self {
        self.services = self.services.with(service);
        self
    }
    /// Used by `compose`: `create` is called in `build`, and its failure fails the build.
    #[doc(hidden)]
    pub fn with_module_source(
        mut self,
        create: impl Fn(&Services) -> Result<Vec<ModuleResolvers>, Throwable> + Send + Sync + 'static,
    ) -> Self {
        self.module_source = Some(Arc::new(create));
        self
    }
    /// Turns off the resolvers for `Query.node`, `Query.nodes` and the fields of namespace types. Not
    /// needed if the schema does not have these fields.
    pub fn without_builtin_resolvers(mut self) -> Self {
        self.has_builtin_resolvers = false;
        self
    }
    /// If true, accepts `@resolver` on fields and types that have no resolver. By default `build` fails for them.
    ///
    /// Such a field is read from its object, which has one value for it. If the field has arguments, that value is used
    /// for all of them, so a request can get a wrong one.
    pub fn with_lenient_resolver_validation(mut self, is_lenient: bool) -> Self {
        self.lenient_resolver_validation = is_lenient;
        self
    }
    /// Adds access checks of fields and types. By default nothing is checked.
    ///
    /// Can be called several times. If several have a check for the same field or type, all of them must allow access:
    /// they run in the order in which they were added, and the first one that does not gives the error.
    pub fn with_checker_executor_factory(self, factory: Arc<dyn CheckerExecutorFactory>) -> Self {
        self.with_checker_executor_factory_creator(move |_| Ok(factory.clone()))
    }
    /// Like [`with_checker_executor_factory`](Self::with_checker_executor_factory), for a factory that needs the
    /// full schema. `create` is called once in `build`, and its failure fails the build.
    pub fn with_checker_executor_factory_creator(
        mut self,
        create: impl Fn(&EngineSchema) -> Result<Arc<dyn CheckerExecutorFactory>, Throwable> + Send + Sync + 'static,
    ) -> Self {
        self.checker_executor_factory_creators.push(Arc::new(create));
        self
    }
    /// Sets how the engine of each schema gets parsed and validated documents. By default each engine caches
    /// documents by their text.
    pub fn with_document_provider_factory(mut self, factory: DocumentProviderFactory) -> Self {
        self.document_provider_factory = Some(factory);
        self
    }
    /// How many fields an operation can select, by default 2,000. Every fragment counts wherever it is spread, and the
    /// items of a list count once. A query with more is refused with an error.
    pub fn with_max_query_fields(mut self, fields: usize) -> Self {
        self.engine_configuration.query_limits.max_fields = fields;
        self
    }
    /// How many fields a query can nest in each other, by default 50. Whatever the limit is, fields and fragments together
    /// can have at most 250 levels.
    pub fn with_max_query_depth(mut self, depth: usize) -> Self {
        self.engine_configuration.query_limits.max_depth = depth;
        self
    }
    /// How many bytes the arguments of an operation can take together, by default 32 MiB. Every field gets a copy of its
    /// arguments, so a variable counts wherever it is used. An operation with more is refused with an error.
    ///
    /// A client that sends little is allowed less: 1 MiB, and 8 bytes for each byte of the query and its variables.
    /// The same number limits what required selections copy: each object of a list has its own copy of an argument if
    /// another variable of the selections comes from the object.
    pub fn with_max_argument_bytes(mut self, bytes: usize) -> Self {
        self.engine_configuration.query_limits.max_argument_bytes = bytes;
        self
    }
    /// How long a request can take, by default 30 seconds. After that its resolvers are cancelled, and the client gets the
    /// error `The request took too long.` The log names the operation. What a mutation has changed until then stays.
    ///
    /// Parts with `@defer` have to be there within the same time. A subscription can go on for longer: the time is for its
    /// start, and for each event. `None` turns this off, and a Tokio runtime without timers needs that.
    pub fn with_request_timeout(mut self, timeout: impl Into<Option<Duration>>) -> Self {
        self.engine_configuration.request_timeout = timeout.into();
        self
    }
    /// Whether clients can ask about the schema with `__schema` and `__type`, as GraphiQL does. They can by default.
    ///
    /// Turning it off does not make a schema secret, since error messages name types and fields.
    pub fn with_introspection(mut self, is_allowed: bool) -> Self {
        self.engine_configuration.query_limits.allows_introspection = is_allowed;
        self
    }
    /// Limits how much memory remembered queries take, in bytes. It is an estimate. By default it is 192 MiB.
    ///
    /// A third is for parsed documents, in each schema that clients use, and the rest for query plans. A query that
    /// does not fit is parsed and planned again for each request. Each schema can take that third, so a service with many
    /// scopes can take more than `bytes` in total.
    pub fn with_query_cache_bytes(mut self, bytes: u64) -> Self {
        self.document_cache_bytes = bytes / 3;
        self.engine_configuration.query_plan_cache_bytes = bytes - bytes / 3;
        self
    }
    /// Told about failed resolvers.
    pub fn with_resolver_error_reporter(mut self, reporter: Arc<dyn ErrorReporter>) -> Self {
        self.engine_configuration.resolver_error_reporter = reporter;
        self
    }
    /// Turns failures of resolvers into the errors of the response.
    pub fn with_resolver_error_builder(mut self, builder: Arc<dyn ResolverErrorBuilder>) -> Self {
        self.resolver_error_builder = builder;
        self
    }
    /// Where the engine records its metrics, such as those of the query plan cache. By default there are none.
    ///
    /// This times each request, each operation and the resolver of each field. The first 500 names of operations have
    /// metrics of their own, and all others share the name `(other)`, because clients can invent names.
    pub fn with_meter_registry(mut self, meter_registry: MeterRegistry) -> Self {
        self.engine_configuration.meter_registry = Some(meter_registry);
        self
    }
    /// Observes requests, for example for metrics, tracing or logs.
    ///
    /// Several can be combined with `ChainedInstrumentation`.
    pub fn with_instrumentation(mut self, instrumentation: Arc<dyn Instrumentation>) -> Self {
        self.engine_configuration.instrumentation = instrumentation;
        self
    }
    /// All modules share this codec, so that they understand the IDs of each other.
    pub fn with_global_id_codec(mut self, codec: Arc<dyn GlobalIDCodec>) -> Self {
        self.engine_configuration.global_id_codec = codec;
        self
    }
    /// Reports fields that are missing from the output of a resolver as errors. By default the client only gets null.
    ///
    /// An access check that requires a missing field always denies access, and a resolver that reads one always fails.
    pub fn with_missing_field_errors(mut self, is_enabled: bool) -> Self {
        self.engine_configuration.missing_field_errors_enabled = is_enabled;
        self
    }
    /// Puts the whole failure of a field into the response: the type of the error, its message and its causes. By
    /// default the client only reads messages that were written for it, and the log has the rest.
    ///
    /// This is for development. A failure can have the name of a table or a secret, so do not turn it on where others
    /// can send requests. An error builder still decides about the errors that it handles.
    pub fn with_error_details(mut self, is_enabled: bool) -> Self {
        self.engine_configuration.error_details_enabled = is_enabled;
        self
    }

    /// Loads the schema and the modules, and validates them.
    ///
    /// Fails with an `IllegalArgumentException` if there is no schema configuration, with the error of the schema
    /// if it is invalid or breaks a rule, such as that a field with arguments has `@resolver`, and with a
    /// `GraphQLBuildError` if the modules do not fit the schema: a field or type with `@resolver` has no resolver
    /// (unless validation is lenient), or a required selection is invalid.
    pub async fn build(mut self) -> Result<CortenQL, Throwable> {
        let Some(mut schema_configuration) = self.schema_configuration.take() else {
            let message = "A service needs a schema: call with_schema_configuration";
            return Err(IllegalArgumentException(message.into()).into());
        };
        if let Some(scopes) = self.scopes.take() {
            schema_configuration = schema_configuration.with_scopes(scopes);
        }
        let schemas = SchemaRegistry::new(&schema_configuration)?;
        self.build_with(Arc::new(schemas)).await
    }

    /// Uses the schemas of another service, also those that are not built yet. Everything else is new.
    ///
    /// The schema and the scopes that were set on this builder are not used, also not those of
    /// [`with_scopes`](Self::with_scopes). For other scopes, use [`build`](Self::build).
    pub async fn build_with_reused_schemas(self, existing: &CortenQL) -> Result<CortenQL, Throwable> {
        self.build_with(existing.engine_registry().schemas().clone()).await
    }

    /// Checks the modules against the full schema, and creates the service. Its engines are created when they are first
    /// used.
    async fn build_with(mut self, schemas: Arc<SchemaRegistry>) -> Result<CortenQL, Throwable> {
        if self.module_source.is_none() {
            check_nothing_provided(&self.services)?;
        }
        if let Some(create_modules) = self.module_source.take() {
            let modules = create_modules(&self.services)?;
            self.modules.extend(modules);
        }
        let full_schema = schemas.full_schema().clone();
        validate_default_ids(&full_schema, &*self.engine_configuration.global_id_codec).map_err(to_build_error)?;
        let checkers = self.create_checkers(&full_schema)?;
        let dispatcher_registry = self.create_dispatcher_registry(checkers, &full_schema).map_err(to_build_error)?;

        let mut configuration = self.engine_configuration;
        configuration.data_fetcher_exception_handler = Arc::new(CortenQLDataFetcherExceptionHandler {
            error_reporter: configuration.resolver_error_reporter.clone(),
            error_builder: self.resolver_error_builder,
        });
        let engine_factory = EngineFactory::new(full_schema, configuration, dispatcher_registry);
        let create_document_provider =
            self.document_provider_factory.unwrap_or_else(|| caching_document_providers(self.document_cache_bytes));
        let engines = EngineRegistry::new(schemas, move |id, schema| {
            let document_provider = create_document_provider(id, &schema);
            engine_factory.create_with_document_provider(schema, document_provider)
        });
        Ok(CortenQL::new(engines))
    }

    /// The access checks of all factories that were added, in their order.
    fn create_checkers(&self, full_schema: &EngineSchema) -> Result<CombinedCheckers, Throwable> {
        let mut factories = Vec::new();
        for create_factory in &self.checker_executor_factory_creators {
            factories.push(create_factory(full_schema)?);
        }
        Ok(CombinedCheckers(factories))
    }

    /// The executors of all resolvers by field and node type, with the built-in ones unless they are turned off.
    fn create_dispatcher_registry(
        &self,
        checkers: CombinedCheckers,
        full_schema: &EngineSchema,
    ) -> Result<Arc<DispatcherRegistry>, Throwable> {
        let factory = DispatcherRegistryFactory {
            checker_executor_factory: Arc::new(checkers),
            allows_missing_resolvers: self.lenient_resolver_validation,
        };
        let builtin = if self.has_builtin_resolvers { builtin_modules(full_schema) } else { Vec::new() };
        factory.create(full_schema, &self.modules, &builtin)
    }
}

/// Fails if the app gave a service although no module can take it.
fn check_nothing_provided(services: &Services) -> Result<(), Throwable> {
    let Some((_, name)) = services.types().next() else { return Ok(()) };
    let message = format!("Nothing takes the {name} given with provide: only the modules of compose do");
    Err(IllegalArgumentException(message).into())
}

/// Gives each engine a cache of its own for up to `maximum_bytes` of documents.
fn caching_document_providers(maximum_bytes: u64) -> DocumentProviderFactory {
    Arc::new(move |_, _| Arc::new(CachingPreparsedDocumentProvider::new(maximum_bytes)))
}

/// Every failure of loading the modules is a `GraphQLBuildError` with its message.
fn to_build_error(cause: Throwable) -> Throwable {
    if cause.is::<GraphQLBuildError>() {
        return cause;
    }
    GraphQLBuildError::new(cause.to_string(), Some(cause)).into()
}
