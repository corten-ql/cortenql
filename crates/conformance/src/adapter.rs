//! Turns a case into a real engine, using only what `viaduct_engine` exports. Kotlin: `MockTenantModuleDSL`.
use std::sync::Arc;
use std::time::Duration;

use futures_util::future::{BoxFuture, FutureExt};
use viaduct_conformance_model::behaviour::Produced;
use viaduct_conformance_model::case::{
    Case, JsonMap, ObjectId, SchemaSpec, Timing, TypeKind, WorldValue, MUTATION, QUERY,
};
use viaduct_conformance_model::reference::{ErrorKind, Path, Segment};
use viaduct_engine::api::engine::Engine;
use viaduct_engine::api::engine_execution_context::EngineExecutionContext;
use viaduct_engine::api::engine_object_data::{
    EngineObject, EngineObjectData, GraphQLObjectType, SyncEngineObjectData,
};
use viaduct_engine::api::engine_schema::{EngineSchema, FullSchema};
use viaduct_engine::api::engine_value::EngineValue;
use viaduct_engine::api::field_resolver_executor::{FieldResolverExecutor, FieldResults, FieldSelector};
use viaduct_engine::api::graphql_error::{ErrorClassification, GraphQLError};
use viaduct_engine::api::required_selection_set::RequiredSelectionSet;
use viaduct_engine::api::resolver_error::PathSegment;
use viaduct_engine::api::resolver_instrumentation::ResolverInstrumentationContext;
use viaduct_engine::api::resolver_metadata::ResolverMetadata;
use viaduct_engine::runtime::tenant_loading::dispatcher_registry_factory::DispatcherRegistryFactory;
use viaduct_engine::runtime::tenant_loading::module_resolvers::{FieldExecutors, ModuleResolvers};
use viaduct_engine::wiring::engine_configuration::EngineConfiguration;
use viaduct_engine::wiring::engine_factory::EngineFactory;
use viaduct_errors::throwable::{IllegalStateException, Throwable};
use viaduct_graphql::default_schema_factory::{add_defaults, AddDefaults, IncludeNodeSchema};
use viaduct_graphql::graphql_schema::GraphQLSchema;
use viaduct_graphql::type_definition_registry::TypeDefinitionRegistry;

use crate::observe::Journal;

/// Begins the message of every failure that a case asks for, so that it is not mistaken for one of the engine.
const FAILURE: &str = "requested failure: ";

/// Parts of the messages for a value that the type of its field does not allow. The engine has no other sign for it.
const WRONG_VALUE: [&str; 5] = [
    "Can't serialize value (",
    "is not a possible type for",
    "Invariant: expected engine result to be",
    "Expected data to be an Iterable",
    "Invalid enum value '",
];

/// What the resolvers and objects of one engine share.
struct Shared {
    case: Case,
    schema: EngineSchema,
    journal: Journal,
}

/// The schema of a case, with the defaults that every application gets.
pub fn schema(case: &Case) -> Result<EngineSchema, Throwable> {
    schema_of(&case.schema, case.schema.to_sdl())
}
/// The same for another text, such as one with directives that a case does not have.
pub fn schema_of(spec: &SchemaSpec, mut sdl: String) -> Result<EngineSchema, Throwable> {
    if spec.types.iter().any(|ty| ty.name == MUTATION) {
        // The defaults would add a definition without the mutations, since they only know types that they add.
        sdl += "schema {\n  query: Query\n  mutation: Mutation\n}\n";
    }
    let mut registry = TypeDefinitionRegistry::parse(&sdl, "case.graphqls")?;
    // A case says itself whether it has nodes.
    let defaults = AddDefaults {
        include_node_definition: IncludeNodeSchema::Never,
        include_node_queries: IncludeNodeSchema::Never,
        allow_existing: true,
        ..AddDefaults::default()
    };
    add_defaults(&mut registry, defaults)?;
    Ok(EngineSchema::new(GraphQLSchema::make_unexecutable_schema(registry)?))
}

/// The engine of a case. The resolvers write to the journal.
pub fn engine(case: &Case, journal: Journal) -> Result<Arc<dyn Engine>, Throwable> {
    let schema = schema(case)?;
    let shared = Arc::new(Shared { case: case.clone(), schema: schema.clone(), journal });

    let mut resolvers: FieldExecutors = Vec::new();
    for ty in &case.schema.types {
        let TypeKind::Object { fields, .. } = &ty.kind else { continue };
        let is_root = ty.name == QUERY || ty.name == MUTATION;
        for field in fields.iter().filter(|field| is_root || case.has_resolver(&ty.name, &field.name)) {
            let resolver = Resolver {
                shared: shared.clone(),
                type_name: ty.name.clone(),
                field: field.name.clone(),
                coordinate: format!("{}.{}", ty.name, field.name),
                metadata: ResolverMetadata::for_mock("conformance"),
            };
            resolvers.push(((ty.name.clone(), field.name.clone()), Arc::new(resolver)));
        }
    }
    let module = ModuleResolvers::of_executors("conformance", resolvers, Vec::new());
    let config = EngineConfiguration::default();
    let factory = DispatcherRegistryFactory::new(&schema, config.resolver_instrumentation.clone());
    let registry = factory.create(&schema, &[module], &[])?;
    Ok(EngineFactory::new(FullSchema::from(schema.clone()), config, registry).create(schema))
}

async fn wait(timing: Timing) {
    match timing {
        Timing::Ready => {}
        Timing::Yields(count) => {
            for _ in 0..count {
                tokio::task::yield_now().await;
            }
        }
        Timing::Ticks(count) => tokio::time::sleep(Duration::from_millis(count.into())).await,
    }
}
fn to_result(shared: &Arc<Shared>, produced: Produced) -> Result<EngineValue, Throwable> {
    match produced {
        Produced::Value(value) => Ok(to_engine_value(shared, value)),
        Produced::Failed(message) => Err(IllegalStateException(format!("{FAILURE}{message}")).into()),
    }
}
fn to_engine_value(shared: &Arc<Shared>, value: WorldValue) -> EngineValue {
    match value {
        WorldValue::Null => EngineValue::Null,
        WorldValue::Scalar(value) => EngineValue::Scalar(value),
        WorldValue::List(items) => {
            items.into_iter().map(|item| to_engine_value(shared, item)).collect::<Vec<_>>().into()
        }
        WorldValue::Object(id) => {
            let object_type = shared.schema.schema().get_object(&id.type_name).expect("the case is valid").clone();
            let object: Arc<dyn EngineObjectData> = Arc::new(Object { shared: shared.clone(), id, object_type });
            object.into()
        }
    }
}

/// Plays the resolver of a field.
struct Resolver {
    shared: Arc<Shared>,
    type_name: String,
    field: String,
    coordinate: String,
    metadata: ResolverMetadata,
}
impl Resolver {
    async fn resolve(&self, arguments: &JsonMap) -> Result<EngineValue, Throwable> {
        let _running = self.shared.journal.start(&self.coordinate, arguments);
        let (produced, timing) = self.shared.case.resolve(&self.type_name, &self.field, arguments);
        wait(timing).await;
        to_result(&self.shared, produced)
    }
}
impl FieldResolverExecutor for Resolver {
    fn object_selection_set(&self) -> Option<&Arc<RequiredSelectionSet>> {
        None
    }
    fn query_selection_set(&self) -> Option<&Arc<RequiredSelectionSet>> {
        None
    }
    fn is_selective(&self) -> bool {
        false
    }
    fn resolver_id(&self) -> &str {
        &self.coordinate
    }
    fn metadata(&self) -> &ResolverMetadata {
        &self.metadata
    }
    fn is_batching(&self) -> bool {
        false
    }
    fn batch_resolve<'a>(
        &'a self,
        selectors: &'a [Arc<FieldSelector>],
        _: &'a Arc<dyn EngineExecutionContext>,
        _: Option<&'a ResolverInstrumentationContext>,
    ) -> BoxFuture<'a, Result<FieldResults, Throwable>> {
        async move {
            assert_eq!(1, selectors.len(), "{} does not accept batches", self.coordinate);
            let result = self.resolve(&selectors[0].arguments).await;
            Ok(FieldResults::from_iter([(selectors[0].clone(), result)]))
        }
        .boxed()
    }
}

/// An object of the world. It is created when something refers to it, since objects form cycles.
struct Object {
    shared: Arc<Shared>,
    id: ObjectId,
    object_type: GraphQLObjectType,
}
impl Object {
    fn is_plain(&self, field: &str) -> bool {
        let case = &self.shared.case;
        case.schema.field(&self.id.type_name, field).is_some() && !case.has_resolver(&self.id.type_name, field)
    }
    fn fields(&self) -> Vec<String> {
        let fields = self.shared.case.schema.fields(&self.id.type_name).iter();
        fields.filter(|field| self.is_plain(&field.name)).map(|field| field.name.clone()).collect()
    }
    /// `None` for a field that the object does not have, or that has a resolver.
    fn read(&self, field: &str) -> Option<(Result<EngineValue, Throwable>, Timing)> {
        let (produced, timing) = self.is_plain(field).then(|| self.shared.case.read(&self.id, field))?;
        Some((to_result(&self.shared, produced), timing))
    }
    fn unset(&self, field: &str) -> Throwable {
        IllegalStateException(format!("{}.{field} is not set", self.id)).into()
    }
}
impl EngineObject for Object {
    fn object_type(&self) -> &GraphQLObjectType {
        &self.object_type
    }
}
impl EngineObjectData for Object {
    fn fetch<'a>(&'a self, selection: &'a str) -> BoxFuture<'a, Result<EngineValue, Throwable>> {
        async move {
            let (value, timing) = self.read(selection).ok_or_else(|| self.unset(selection))?;
            wait(timing).await;
            value
        }
        .boxed()
    }
    fn fetch_or_null<'a>(&'a self, selection: &'a str) -> BoxFuture<'a, Result<EngineValue, Throwable>> {
        async move {
            let Some((value, timing)) = self.read(selection) else { return Ok(EngineValue::Null) };
            wait(timing).await;
            value
        }
        .boxed()
    }
    fn fetch_selections(&self) -> BoxFuture<'_, Result<Vec<String>, Throwable>> {
        std::future::ready(Ok(self.fields())).boxed()
    }
    /// An object that does not make the engine wait is also one that can be read at once.
    fn as_sync(&self) -> Option<&dyn SyncEngineObjectData> {
        let is_ready = |field: &String| self.shared.case.read(&self.id, field).1.is_ready();
        self.fields().iter().all(is_ready).then_some(self)
    }
}
impl SyncEngineObjectData for Object {
    fn get(&self, selection: &str) -> Result<EngineValue, Throwable> {
        self.read(selection).ok_or_else(|| self.unset(selection))?.0
    }
    fn get_or_null(&self, selection: &str) -> Result<EngineValue, Throwable> {
        self.read(selection).map_or(Ok(EngineValue::Null), |(value, _)| value)
    }
    fn is_present(&self, selection: &str) -> bool {
        self.is_plain(selection)
    }
    fn get_selections(&self) -> Result<Vec<String>, Throwable> {
        Ok(self.fields())
    }
}

/// The path and the kind of an error in a response that has data.
pub fn classify(error: &GraphQLError) -> (Path, ErrorKind) {
    let segments = error.path.iter().flat_map(|path| path.to_vec());
    let path = Path(segments.map(to_segment).collect());
    let kind = if error.error_type == ErrorClassification::NULL_VALUE_IN_NON_NULLABLE_FIELD {
        ErrorKind::NonNull
    } else if error.message.contains(FAILURE) {
        ErrorKind::Resolver
    } else if WRONG_VALUE.iter().any(|part| error.message.contains(part)) {
        ErrorKind::Coercion
    } else {
        ErrorKind::Other(format!("{}: {}", error.error_type, error.message))
    };
    (path, kind)
}
fn to_segment(segment: PathSegment) -> Segment {
    match segment {
        PathSegment::Key(key) => Segment::Key(key),
        PathSegment::Index(index) => Segment::Index(index),
    }
}
