//! Turns a case into a real engine, using only what `cortenql_engine` exports. Kotlin: `MockTenantModuleDSL`.
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use apollo_compiler::collections::IndexMap;
use cortenql_conformance_model::behaviour::Produced;
use cortenql_conformance_model::case::{
    is_root, Case, CheckerSpec, JsonMap, NodeSpec, ObjectId, OperationSpec, RequiredVariable, Requirement, SchemaSpec,
    Selection, Timing, TypeKind, VariableSource, WorldValue, MUTATION, QUERY, SUBSCRIPTION,
};
use cortenql_conformance_model::reference::{ErrorKind, Path, Segment};
use cortenql_engine::api::batch_execution_context::invocation_context_for;
use cortenql_engine::api::checker_executor::{
    CheckerExecutor, CheckerExecutorFactory, CheckerSelectionSets, CheckerType,
};
use cortenql_engine::api::checker_result::{CheckerError, CheckerResult, CheckerResultContext};
use cortenql_engine::api::engine::Engine;
use cortenql_engine::api::engine_execution_context::EngineExecutionContext;
use cortenql_engine::api::engine_object_data::{
    EngineObject, EngineObjectData, GraphQLObjectType, SyncEngineObjectData,
};
use cortenql_engine::api::engine_schema::{EngineSchema, FullSchema};
use cortenql_engine::api::engine_selection_set::EngineSelectionSet;
use cortenql_engine::api::engine_value::EngineValue;
use cortenql_engine::api::event_source::{EventSource, Events};
use cortenql_engine::api::field_resolver_executor::{FieldResolverExecutor, FieldResults, FieldSelector};
use cortenql_engine::api::graphql_error::{ErrorClassification, GraphQLError};
use cortenql_engine::api::node_resolver_executor::{NodeResolverExecutor, NodeResults, NodeSelector};
use cortenql_engine::api::options::ResolveSelectionSetOptions;
use cortenql_engine::api::required_selection_set::RequiredSelectionSet;
use cortenql_engine::api::resolver_error::PathSegment;
use cortenql_engine::api::resolver_instrumentation::ResolverInstrumentationContext;
use cortenql_engine::api::resolver_metadata::{ResolverMetadata, ResolverType};
use cortenql_engine::api::selection_set_variable::SelectionSetVariable;
use cortenql_engine::api::selections_parser::parse_selections;
use cortenql_engine::api::variables_resolver::from_selection_set_variables;
use cortenql_engine::runtime::module_loading::dispatcher_registry_factory::DispatcherRegistryFactory;
use cortenql_engine::runtime::module_loading::module_resolvers::{FieldExecutors, ModuleResolvers, NodeExecutors};
use cortenql_engine::wiring::engine_configuration::EngineConfiguration;
use cortenql_engine::wiring::engine_factory::EngineFactory;
use cortenql_errors::throwable::{IllegalStateException, Throwable};
use cortenql_graphql::default_schema_factory::{add_defaults, AddDefaults, IncludeNodeSchema};
use cortenql_graphql::graphql_schema::GraphQLSchema;
use cortenql_graphql::type_definition_registry::TypeDefinitionRegistry;
use futures_util::future::{join_all, BoxFuture, FutureExt};
use futures_util::stream::{self, StreamExt};
use serde_json::Value as JsonValue;

use crate::observe::Journal;

/// Begins the message of every failure that a case asks for, so that it is not mistaken for one of the engine.
const FAILURE: &str = "requested failure: ";
/// Begins the names of the root fields that give an object by its id.
const REFERENCE: &str = "the_";
/// Begins the message of every checker that denies access.
const DENIAL: &str = "access denied: ";

type Context = Arc<dyn EngineExecutionContext>;

/// Parts of the messages for a value that the type of its field does not allow. The engine has no other sign for it.
const WRONG_VALUE: [&str; 8] = [
    "has an invalid value: Variable '",
    "has an invalid value: Coerced Null value for NonNull type",
    "has coerced Null value for NonNull type",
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
}

/// The text of the schema of a case.
pub fn sdl(case: &Case) -> String {
    let mut sdl = case.schema.to_sdl();
    if case.is_by_reference {
        let fields = case.schema.objects().map(|name| format!("  {REFERENCE}{name}(id: ID!): {name}\n"));
        sdl += &format!("extend type Query {{\n{}}}\n", fields.collect::<String>());
    }
    sdl + &roots(&case.schema)
}
/// The defaults would add a definition without the mutations, since they only know types that they add.
fn roots(spec: &SchemaSpec) -> String {
    let has = |root: &&str| spec.get(root).is_some();
    let others: Vec<_> = [MUTATION, SUBSCRIPTION].into_iter().filter(has).collect();
    if others.is_empty() {
        return String::new();
    }
    let others = others.iter().map(|root| format!("  {}: {root}\n", root.to_lowercase())).collect::<String>();
    format!("schema {{\n  query: Query\n{others}}}\n")
}
/// The schema of a case, with the defaults that every application gets.
pub fn schema(case: &Case) -> Result<EngineSchema, Throwable> {
    parse(&sdl(case))
}
/// The same for another text, such as one with directives that a case does not have.
pub fn schema_of(spec: &SchemaSpec, mut sdl: String) -> Result<EngineSchema, Throwable> {
    sdl += &roots(spec);
    parse(&sdl)
}
fn parse(sdl: &str) -> Result<EngineSchema, Throwable> {
    let mut registry = TypeDefinitionRegistry::parse(sdl, "case.graphqls")?;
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

/// The engine of a case. The resolvers write to the journal of the request.
pub fn engine(case: &Case) -> Result<Arc<dyn Engine>, Throwable> {
    let schema = schema(case)?;
    engine_for(case, schema.clone(), schema)
}
/// The same for clients that only see a part of the schema.
pub fn engine_for(case: &Case, schema: EngineSchema, visible: EngineSchema) -> Result<Arc<dyn Engine>, Throwable> {
    let shared = Arc::new(Shared { case: case.clone(), schema: schema.clone() });

    let mut resolvers: FieldExecutors = Vec::new();
    for ty in &case.schema.types {
        let TypeKind::Object { fields, .. } = &ty.kind else { continue };
        let is_root = is_root(&ty.name);
        for field in fields.iter().filter(|field| is_root || case.has_resolver(&ty.name, &field.name)) {
            let spec = case.resolver(&ty.name, &field.name);
            let mut requires = spec.map(|spec| spec.requires.clone()).unwrap_or_default();
            let subquery = (ty.name == MUTATION && !requires.query.is_empty()).then(|| {
                let text = OperationSpec::print(&std::mem::take(&mut requires.query));
                (text, std::mem::take(&mut requires.variables))
            });
            let resolver = Resolver {
                shared: shared.clone(),
                type_name: ty.name.clone(),
                field: field.name.clone(),
                coordinate: format!("{}.{}", ty.name, field.name),
                metadata: ResolverMetadata::new("conformance", ResolverType::Field, None),
                requires: Required::new(&ty.name, &requires, false)?,
                subquery,
                is_batching: spec.is_some_and(|spec| spec.is_batching),
                is_selective: spec.is_some_and(|spec| spec.is_selective),
            };
            resolvers.push(((ty.name.clone(), field.name.clone()), Arc::new(resolver)));
        }
    }
    for name in case.schema.objects().filter(|_| case.is_by_reference) {
        let (shared, metadata) = (shared.clone(), ResolverMetadata::new("conformance", ResolverType::Field, None));
        let referred = Referred { shared, type_name: name.to_owned(), metadata };
        resolvers.push(((QUERY.to_owned(), format!("{REFERENCE}{name}")), Arc::new(referred)));
    }
    let mut nodes: NodeExecutors = Vec::new();
    for spec in &case.nodes {
        let (shared, spec, metadata) =
            (shared.clone(), spec.clone(), ResolverMetadata::new("conformance", ResolverType::Node, None));
        nodes.push((spec.type_name.clone(), Arc::new(NodeResolver { shared, spec, metadata })));
    }
    let mut checkers = Checkers(HashMap::new());
    for spec in &case.checkers {
        let type_name = spec.on.split('.').next().expect("there is a first part");
        let required = Required::new(type_name, &spec.requires, true)?;
        let requires = required.object.map(|object| ("object".to_owned(), Some(object))).into_iter().collect();
        let spec = spec.clone();
        checkers.0.insert(spec.on.clone(), Arc::new(Checker { spec, requires }));
    }
    let module = ModuleResolvers::of_executors("conformance", resolvers, nodes);
    let mut config = EngineConfiguration::default();
    config.mat.is_enabled = case.is_selective();
    let factory = DispatcherRegistryFactory {
        checker_executor_factory: Arc::new(checkers),
        ..DispatcherRegistryFactory::new(&schema, config.resolver_instrumentation.clone())
    };
    let registry = factory.create(&schema, &[module], &[])?;
    Ok(EngineFactory::new(FullSchema::from(schema.clone()), config, registry).create(visible))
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
fn to_result(
    shared: &Arc<Shared>,
    context: &Context,
    produced: Produced,
    selected: &Selected,
) -> Result<EngineValue, Throwable> {
    match produced {
        Produced::Value(value) => Ok(to_engine_value(shared, context, value, selected)),
        Produced::Failed(message) => Err(IllegalStateException(format!("{FAILURE}{message}")).into()),
    }
}
fn to_engine_value(shared: &Arc<Shared>, context: &Context, value: WorldValue, selected: &Selected) -> EngineValue {
    match value {
        WorldValue::Null => EngineValue::Null,
        WorldValue::Scalar(value) => EngineValue::Scalar(value),
        WorldValue::List(items) => {
            items.into_iter().map(|item| to_engine_value(shared, context, item, selected)).collect::<Vec<_>>().into()
        }
        WorldValue::Object(id) if shared.case.node(&id.type_name).is_some() => {
            let object_type = shared.schema.schema().get_object(&id.type_name).expect("the case is valid");
            EngineValue::NodeReference(context.create_node_reference(&id.id, object_type))
        }
        WorldValue::Object(id) if shared.case.is_by_reference && selected.is_none() => {
            let object_type = shared.schema.schema().get_object(&id.type_name).expect("the case is valid");
            let arguments = JsonMap::from_iter([("id".to_owned(), id.id.into())]);
            let path = vec![format!("{REFERENCE}{}", id.type_name)];
            EngineValue::RootFieldReference(context.create_root_field_reference(path, object_type, arguments))
        }
        WorldValue::Object(id) => Object::of(shared, context, id, selected.clone()).into(),
    }
}

/// The resolver of a root field that only exists for references. The journal does not have it.
struct Referred {
    shared: Arc<Shared>,
    type_name: String,
    metadata: ResolverMetadata,
}
impl FieldResolverExecutor for Referred {
    fn object_selection_set(&self) -> Option<&Arc<RequiredSelectionSet>> {
        None
    }
    fn query_selection_set(&self) -> Option<&Arc<RequiredSelectionSet>> {
        None
    }
    fn is_selective(&self) -> bool {
        false
    }
    fn is_batching(&self) -> bool {
        false
    }
    fn resolver_id(&self) -> &str {
        &self.type_name
    }
    fn metadata(&self) -> &ResolverMetadata {
        &self.metadata
    }
    fn batch_resolve<'a>(
        &'a self,
        selectors: &'a [Arc<FieldSelector>],
        context: &'a Context,
        _: Option<&'a ResolverInstrumentationContext>,
    ) -> BoxFuture<'a, Result<FieldResults, Throwable>> {
        let resolve = |selector: &Arc<FieldSelector>| {
            let id = ObjectId::new(&self.type_name, selector.arguments["id"].as_str().expect("it is a text"));
            (selector.clone(), Ok(Object::of(&self.shared, context, id, None).into()))
        };
        let results = selectors.iter().map(resolve).collect();
        async move { Ok(results) }.boxed()
    }
}

/// Plays the resolver of a field.
struct Resolver {
    shared: Arc<Shared>,
    type_name: String,
    field: String,
    coordinate: String,
    metadata: ResolverMetadata,
    requires: Required,
    /// What a mutation asks for itself, with the variables in it.
    subquery: Option<(String, Vec<RequiredVariable>)>,
    is_batching: bool,
    is_selective: bool,
}
impl Resolver {
    async fn resolve(&self, selector: &FieldSelector, context: &Context) -> Result<EngineValue, Throwable> {
        let arguments = &selector.arguments;
        let _running = Journal::of(context).start(&self.coordinate, arguments);
        let mut read = JsonMap::new();
        if self.requires.object.is_some() {
            read.insert("object".into(), read_all(&*(selector.sync_object_value_getter)().await?)?);
        }
        if self.requires.query.is_some() {
            read.insert("query".into(), read_all(&*(selector.sync_query_value_getter)().await?)?);
        }
        if let Some((selections, variables)) = &self.subquery {
            let value = |variable: &RequiredVariable| match &variable.from {
                VariableSource::Argument(name) => arguments.get(name).cloned().unwrap_or_default(),
                VariableSource::Object(_) => unreachable!("a mutation requires nothing of its object"),
            };
            let variables = variables.iter().map(|variable| (variable.name.clone(), value(variable))).collect();
            let selections = context.engine_selection_set_factory().from_text(QUERY, selections, variables)?;
            let data = context.resolve_selection_set(&selections, ResolveSelectionSetOptions::default()).await?;
            read.insert("query".into(), read_all(&*data)?);
        }
        let (produced, timing) = self.shared.case.resolve(&self.type_name, &self.field, arguments, &read);
        wait(timing).await;
        if let (SUBSCRIPTION, Produced::Value(_)) = (&self.type_name[..], &produced) {
            return Ok(EventSource::value(self.events(arguments.clone(), context.clone())));
        }
        let selected = selector.selections.clone().filter(|_| self.is_selective);
        to_result(&self.shared, context, produced, &selected)
    }
}
impl Resolver {
    /// Gives the events of the case, each one when the engine asks for it.
    fn events(&self, arguments: JsonMap, context: Context) -> Events {
        let (shared, field) = (self.shared.clone(), self.field.clone());
        let events = stream::iter(shared.case.events.clone()).then(move |event| {
            let (shared, context) = (shared.clone(), context.clone());
            let case = shared.case.at_event(&event);
            let (produced, timing) = case.resolve(SUBSCRIPTION, &field, &arguments, &JsonMap::new());
            async move {
                wait(timing).await;
                to_result(&shared, &context, produced, &None)
            }
        });
        events.boxed()
    }
}
impl FieldResolverExecutor for Resolver {
    fn object_selection_set(&self) -> Option<&Arc<RequiredSelectionSet>> {
        self.requires.object.as_ref()
    }
    fn query_selection_set(&self) -> Option<&Arc<RequiredSelectionSet>> {
        self.requires.query.as_ref()
    }
    fn is_selective(&self) -> bool {
        self.is_selective
    }
    fn resolver_id(&self) -> &str {
        &self.coordinate
    }
    fn metadata(&self) -> &ResolverMetadata {
        &self.metadata
    }
    fn is_batching(&self) -> bool {
        self.is_batching
    }
    fn batch_resolve<'a>(
        &'a self,
        selectors: &'a [Arc<FieldSelector>],
        context: &'a Context,
        _: Option<&'a ResolverInstrumentationContext>,
    ) -> BoxFuture<'a, Result<FieldResults, Throwable>> {
        assert!(self.is_batching || selectors.len() == 1, "{} does not accept batches", self.coordinate);
        let resolve = |selector: &'a Arc<FieldSelector>| async move {
            let context = invocation_context_for(context, &**selector).expect("it is in the batch");
            let result = self.resolve(selector, &context).await;
            (selector.clone(), result)
        };
        join_all(selectors.iter().map(resolve)).map(|results| Ok(results.into_iter().collect())).boxed()
    }
}

/// What a resolver or a checker requires, as the engine wants it.
#[derive(Default)]
struct Required {
    object: Option<Arc<RequiredSelectionSet>>,
    query: Option<Arc<RequiredSelectionSet>>,
}
impl Required {
    fn new(type_name: &str, requires: &Requirement, for_checker: bool) -> Result<Self, Throwable> {
        let parse = |type_name: &str, selections: &[Selection]| {
            let text = || OperationSpec::print(selections);
            (!selections.is_empty()).then(|| parse_selections(type_name, &text())).transpose()
        };
        let (object, query) = (parse(type_name, &requires.object)?, parse(QUERY, &requires.query)?);
        let variables = requires.variables.iter().map(|variable| match &variable.from {
            VariableSource::Argument(name) => SelectionSetVariable::from_argument(&variable.name, name),
            VariableSource::Object(key) => SelectionSetVariable::from_object_field(&variable.name, key),
        });
        let variables: Vec<_> = variables.collect();
        let variables = from_selection_set_variables(object.as_ref(), query.as_ref(), &variables, for_checker, None)?;
        let build = |selections| RequiredSelectionSet::new(selections, variables.clone(), for_checker).map(Arc::new);
        Ok(Self { object: object.map(build).transpose()?, query: query.map(build).transpose()? })
    }
}
/// All that was selected, or the first failure in it.
fn read_all(data: &dyn SyncEngineObjectData) -> Result<JsonValue, Throwable> {
    fn read(value: EngineValue) -> Result<JsonValue, Throwable> {
        match value {
            EngineValue::List(items) => items.iter().cloned().map(read).collect::<Result<_, _>>().map(JsonValue::Array),
            EngineValue::Object(object) => read_all(object.as_sync().expect("the engine has resolved it")),
            value => Ok(value.to_json().unwrap_or_else(|| panic!("a resolver cannot read {value:?}"))),
        }
    }
    let fields = data.get_selections()?.into_iter().map(|key| Ok((key.clone(), read(data.get(&key)?)?)));
    fields.collect::<Result<_, Throwable>>().map(JsonValue::Object)
}

/// Plays the resolver of a node type.
struct NodeResolver {
    shared: Arc<Shared>,
    spec: NodeSpec,
    metadata: ResolverMetadata,
}
impl NodeResolver {
    async fn load(&self, selector: &NodeSelector, context: &Context) -> Result<Arc<dyn EngineObjectData>, Throwable> {
        let id = selector.id.as_str();
        let arguments = JsonMap::from_iter([("id".to_owned(), id.into())]);
        let _running = Journal::of(context).start(&self.spec.type_name, &arguments);
        wait(self.spec.timing).await;
        if self.spec.missing.iter().any(|missing| missing == id) {
            return Err(IllegalStateException(format!("{FAILURE}there is no {}#{id}", self.spec.type_name)).into());
        }
        let selected = self.spec.is_selective.then(|| selector.selections.clone());
        Ok(Object::of(&self.shared, context, ObjectId::new(&self.spec.type_name, id), selected))
    }
}
impl NodeResolverExecutor for NodeResolver {
    fn type_name(&self) -> &str {
        &self.spec.type_name
    }
    fn metadata(&self) -> &ResolverMetadata {
        &self.metadata
    }
    fn is_batching(&self) -> bool {
        self.spec.is_batching
    }
    fn is_selective(&self) -> bool {
        self.spec.is_selective
    }
    fn resolve<'a>(
        &'a self,
        selectors: &'a [NodeSelector],
        context: &'a Context,
        _: Option<&'a ResolverInstrumentationContext>,
    ) -> BoxFuture<'a, Result<NodeResults, Throwable>> {
        assert!(self.spec.is_batching || selectors.len() == 1, "{} does not accept batches", self.spec.type_name);
        let load = |selector: &'a NodeSelector| async move {
            let context = invocation_context_for(context, selector).expect("it is in the batch");
            (selector.clone(), self.load(selector, &context).await)
        };
        join_all(selectors.iter().map(load)).map(|results| Ok(results.into_iter().collect())).boxed()
    }
}

/// Plays a checker.
struct Checker {
    spec: CheckerSpec,
    requires: CheckerSelectionSets,
}
impl CheckerExecutor for Checker {
    fn required_selection_sets(&self) -> &CheckerSelectionSets {
        &self.requires
    }
    fn execute<'a>(
        &'a self,
        arguments: &'a JsonMap,
        data: &'a IndexMap<String, Arc<dyn SyncEngineObjectData>>,
        context: &'a Context,
        _: CheckerType,
    ) -> BoxFuture<'a, Result<CheckerResult, Throwable>> {
        async move {
            let _running = Journal::of(context).start(&format!("check {}", self.spec.on), arguments);
            let mut read = JsonMap::new();
            for (key, data) in data {
                read.insert(key.clone(), read_all(&**data)?);
            }
            wait(self.spec.timing).await;
            if !self.spec.denies(arguments, &read) {
                return Ok(CheckerResult::Success);
            }
            let error = Denied { on: self.spec.on.clone(), is_for_clients_only: self.spec.is_for_clients_only };
            Ok(CheckerResult::Error(Arc::new(error)))
        }
        .boxed()
    }
}
struct Denied {
    on: String,
    is_for_clients_only: bool,
}
impl CheckerError for Denied {
    fn error(&self) -> Throwable {
        IllegalStateException(format!("{DENIAL}{}", self.on)).into()
    }
    fn is_error_for_resolver(&self, _: &CheckerResultContext) -> bool {
        !self.is_for_clients_only
    }
    fn combine(self: Arc<Self>, of_field: Arc<dyn CheckerError>) -> Arc<dyn CheckerError> {
        let context = CheckerResultContext::default();
        let is_for_clients_only = self.is_for_clients_only && !of_field.is_error_for_resolver(&context);
        Arc::new(Self { on: format!("{} and its field", self.on), is_for_clients_only })
    }
}
struct Checkers(HashMap<String, Arc<dyn CheckerExecutor>>);
impl CheckerExecutorFactory for Checkers {
    fn checker_executor_for_field(
        &self,
        _: &EngineSchema,
        type_name: &str,
        field: &str,
    ) -> Result<Option<Arc<dyn CheckerExecutor>>, Throwable> {
        Ok(self.0.get(&format!("{type_name}.{field}")).cloned())
    }
    fn checker_executor_for_type(
        &self,
        _: &EngineSchema,
        type_name: &str,
    ) -> Result<Option<Arc<dyn CheckerExecutor>>, Throwable> {
        Ok(self.0.get(type_name).cloned())
    }
}

/// An object of the world. It is created when something refers to it, since objects form cycles.
struct Object {
    shared: Arc<Shared>,
    /// The one of the resolver that gave the object. References to nodes come from it.
    context: Context,
    id: ObjectId,
    object_type: GraphQLObjectType,
    selected: Selected,
}
/// What a selective resolver gives. It has no other fields, and the engine must not need them. `None` is for everything.
type Selected = Option<Arc<dyn EngineSelectionSet>>;
impl Object {
    fn of(shared: &Arc<Shared>, context: &Context, id: ObjectId, selected: Selected) -> Arc<dyn EngineObjectData> {
        let object_type = shared.schema.schema().get_object(&id.type_name).expect("the case is valid").clone();
        Arc::new(Self { shared: shared.clone(), context: context.clone(), id, object_type, selected })
    }
    fn is_plain(&self, field: &str) -> bool {
        let case = &self.shared.case;
        let type_name = &self.id.type_name;
        let is_selected = |selected: &Arc<dyn EngineSelectionSet>| selected.contains_field(type_name, field);
        case.schema.field(type_name, field).is_some()
            && !case.has_resolver(type_name, field)
            && self.selected.as_ref().is_none_or(|selected| is_selected(selected).expect("the field exists"))
    }
    fn fields(&self) -> Vec<String> {
        let fields = self.shared.case.schema.fields(&self.id.type_name).iter();
        fields.filter(|field| self.is_plain(&field.name)).map(|field| field.name.clone()).collect()
    }
    /// `None` for a field that the object does not have, or that has a resolver.
    fn read(&self, field: &str) -> Option<(Result<EngineValue, Throwable>, Timing)> {
        let (produced, timing) = self.is_plain(field).then(|| self.shared.case.read(&self.id, field))?;
        let (case, type_name) = (&self.shared.case, &self.id.type_name);
        let below = self.selected.as_ref().filter(|_| {
            case.schema.field(type_name, field).is_some_and(|field| case.schema.is_composite(field.ty.name()))
        });
        let below = below.map(|selected| selected.selection_set_for_field(type_name, field).expect("it is selected"));
        Some((to_result(&self.shared, &self.context, produced, &below), timing))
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
    } else if error.message.contains(DENIAL) {
        ErrorKind::Checker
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
