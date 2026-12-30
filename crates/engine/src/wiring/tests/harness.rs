//! Executes operations with resolvers and checkers made of closures, through a whole engine.
//! Kotlin: `EngineTestModule`, `MockTenantModuleDSL` and `QueryRunner`.
use std::collections::HashMap;
use std::future::Future;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use apollo_compiler::collections::{IndexMap, IndexSet};
use cortenql_errors::error::Error;
use cortenql_graphql::default_schema_factory::{add_defaults, AddDefaults};
use cortenql_graphql::graphql_schema::GraphQLSchema;
use cortenql_graphql::type_definition_registry::TypeDefinitionRegistry;
use futures_util::future::{ready, BoxFuture, FutureExt};
use futures_util::stream::{self, StreamExt};
use serde_json::Value as JsonValue;

use crate::api::checker_executor::{CheckerExecutor, CheckerExecutorFactory, CheckerSelectionSets, CheckerType};
use crate::api::checker_result::{CheckerError, CheckerResult, CheckerResultContext};
use crate::api::coordinate::Coordinate;
use crate::api::engine::Engine;
use crate::api::engine_execution_context::EngineExecutionContext;
use crate::api::engine_object_data::{
    EngineObject, EngineObjectData, GraphQLObjectType, RootFieldReference, SyncEngineObjectData,
};
use crate::api::engine_schema::{EngineSchema, FullSchema};
use crate::api::engine_selection_set::EngineSelectionSet;
use crate::api::engine_value::EngineValue;
use crate::api::event_source::EventSource;
use crate::api::execution_attribution::ExecutionAttribution;
use crate::api::execution_result::{EngineExecutionResult, ExecutionResult};
use crate::api::field_resolver_executor::{FieldResolverExecutor, FieldResults, FieldSelector};
use crate::api::node_resolver_executor::{NodeResolverExecutor, NodeResults, NodeSelector};
use crate::api::options::ResolveSelectionSetOptions;
use crate::api::required_selection_set::RequiredSelectionSet;
use crate::api::resolved_engine_object_data::EngineObjectDataBuilder;
use crate::api::resolver_metadata::{ModuleMetadata, ResolverMetadata};
use crate::api::result_path::ResultPath;
use crate::api::schema_id::SchemaId;
use crate::api::selection_set_variable::SelectionSetVariable;
use crate::api::selections_parser::parse_selections;
use crate::api::variables_resolver::{from_selection_set_variables, ResolveContext, VariablesResolver};
use crate::api::{ExecutionInput, JsonMap};
use crate::runtime::execution::parameters::ExecutionParameters;
pub use crate::runtime::execution::probe::{Probe, Step};
use crate::runtime::module_loading::dispatcher_registry_factory::DispatcherRegistryFactory;
use crate::runtime::module_loading::module_resolvers::{ModuleResolvers, ResolverOfField, ResolverOfNode};
use crate::runtime::select::create_selections_from_text;
use crate::wiring::builtin_resolvers::builtin_modules;
use crate::wiring::engine_configuration::EngineConfiguration;
use crate::wiring::schema_registry::SchemaRegistry;
use crate::wiring::standard_engine::StandardEngine;

pub type Outcome<T> = Result<T, Error>;
pub type SyncData = Arc<dyn SyncEngineObjectData>;
pub type Context = Arc<dyn EngineExecutionContext>;

pub fn failure(message: impl Into<String>) -> Error {
    Error::message(message)
}

/// A schema with the default definitions, such as `Query`, `Node` and the built-in directives.
pub fn schema(sdl: &str) -> EngineSchema {
    let mut registry = TypeDefinitionRegistry::parse(sdl, "test.graphqls").unwrap();
    add_defaults(&mut registry, AddDefaults::default()).unwrap();
    EngineSchema::new(GraphQLSchema::make_unexecutable_schema(registry).unwrap())
}

pub fn map(value: JsonValue) -> JsonMap {
    match value {
        JsonValue::Object(map) => map,
        other => panic!("not an object: {other}"),
    }
}

/// An object with these fields. Objects below it are made of the JSON too. A `__typename` in the JSON
/// is the type of its object.
pub fn object(schema: &EngineSchema, type_name: &str, fields: JsonValue) -> SyncData {
    fn convert(schema: &EngineSchema, type_name: &str, value: JsonValue) -> EngineValue {
        let is_object = schema.schema().get_object(type_name).is_some();
        match value {
            JsonValue::Object(fields) if is_object || fields.contains_key("__typename") => {
                object(schema, type_name, JsonValue::Object(fields)).into()
            }
            JsonValue::Array(items) => {
                items.into_iter().map(|item| convert(schema, type_name, item)).collect::<Vec<_>>().into()
            }
            other => other.into(),
        }
    }
    let mut fields = map(fields);
    let own_type = fields.shift_remove("__typename");
    let type_name = own_type.as_ref().map_or(type_name, |name| name.as_str().unwrap());
    let object_type = schema.schema().get_object(type_name).unwrap_or_else(|| panic!("no type {type_name}"));
    let mut data = EngineObjectDataBuilder::from(object_type.clone());
    for (name, value) in fields {
        let field_type = object_type.fields[name.as_str()].ty.inner_named_type().clone();
        data.put(name, convert(schema, &field_type, value));
    }
    data.build()
}

/// Reads fields of an object as JSON.
pub trait ReadJson {
    fn json(&self, name: &str) -> Outcome<JsonValue>;
    fn int(&self, name: &str) -> Outcome<i64> {
        self.json(name)?.as_i64().ok_or_else(|| failure(format!("{name} is not a number")))
    }
    fn text(&self, name: &str) -> Outcome<String> {
        match self.json(name)? {
            JsonValue::String(text) => Ok(text),
            other => Err(failure(format!("{name} is not a string but {other}"))),
        }
    }
}
impl ReadJson for SyncData {
    fn json(&self, name: &str) -> Outcome<JsonValue> {
        self.get(name)?.to_json().ok_or_else(|| failure(format!("{name} is not JSON")))
    }
}
impl ReadJson for JsonMap {
    fn json(&self, name: &str) -> Outcome<JsonValue> {
        Ok(self.get(name).cloned().unwrap_or_default())
    }
}
/// The object in a field.
pub fn child(data: &SyncData, name: &str) -> Outcome<SyncData> {
    match data.get(name)? {
        EngineValue::Object(value) => {
            let value = sync(&value).ok_or_else(|| failure(format!("{name} is not resolved")))?;
            Ok(value)
        }
        other => Err(failure(format!("{name} is not an object but {other:?}"))),
    }
}
/// Writes down for which fields or objects the engine takes a step.
#[derive(Clone, Default)]
pub struct Steps(Arc<Mutex<Vec<String>>>);
impl Steps {
    /// A probe that writes down what `describe` makes of the steps of one kind.
    pub fn probe(
        &self,
        wanted: Step,
        describe: impl Fn(&ExecutionParameters) -> Outcome<String> + Send + Sync + 'static,
    ) -> Probe {
        let steps = self.0.clone();
        let on_step = move |step, parameters: &Arc<ExecutionParameters>| {
            if step == wanted {
                steps.lock().unwrap().push(describe(parameters)?);
            }
            Ok(())
        };
        Probe { on_step: Some(Arc::new(on_step)), ..Default::default() }
    }
    /// A probe that writes down the paths of the steps of one kind.
    pub fn paths(&self, wanted: Step) -> Probe {
        self.probe(wanted, |parameters| Ok(parameters.step_info.path.to_string()))
    }
    pub fn get(&self) -> Vec<String> {
        self.0.lock().unwrap().clone()
    }
}

/// A probe that keeps the objects that the field at `path` is read from.
pub fn sources(path: &'static str) -> (Arc<Mutex<Vec<EngineValue>>>, Probe) {
    let sources = Arc::new(Mutex::new(Vec::new()));
    let seen = sources.clone();
    let on_step = move |step, parameters: &Arc<ExecutionParameters>| {
        if step == Step::FetchField && parameters.step_info.path.to_string() == path {
            seen.lock().unwrap().push(parameters.source.clone());
        }
        Ok(())
    };
    (sources, Probe { on_step: Some(Arc::new(on_step)), ..Default::default() })
}

/// The object, if it can be read without waiting.
pub fn sync(data: &Arc<dyn EngineObjectData>) -> Option<SyncData> {
    data.as_sync().is_some().then(|| Arc::new(SharedSync(data.clone())) as SyncData)
}
/// Data that is known to be synchronous, although its type does not say so.
///
/// It lets an `Arc` of `EngineObjectData` be used where `SyncEngineObjectData` is needed. Reading panics if the
/// data is not synchronous, so it must be checked with `as_sync` before wrapping.
struct SharedSync(Arc<dyn EngineObjectData>);
impl SharedSync {
    /// The synchronous view of the data. Panics if there is none.
    fn sync(&self) -> &dyn SyncEngineObjectData {
        self.0.as_sync().expect("checked before wrapping")
    }
}
impl EngineObject for SharedSync {
    fn object_type(&self) -> &GraphQLObjectType {
        self.0.object_type()
    }
}
impl EngineObjectData for SharedSync {
    fn fetch<'a>(&'a self, selection: &'a str) -> BoxFuture<'a, Result<EngineValue, Error>> {
        self.0.fetch(selection)
    }
    fn fetch_selections(&self) -> BoxFuture<'_, Result<Vec<String>, Error>> {
        self.0.fetch_selections()
    }
    fn as_sync(&self) -> Option<&dyn SyncEngineObjectData> {
        Some(self)
    }
}
impl SyncEngineObjectData for SharedSync {
    fn get(&self, selection: &str) -> Result<EngineValue, Error> {
        self.sync().get(selection)
    }
    fn is_present(&self, selection: &str) -> bool {
        self.sync().is_present(selection)
    }
    fn get_field(&self, field_name: &str, arguments: &JsonMap, key: &str) -> Result<Option<EngineValue>, Error> {
        self.sync().get_field(field_name, arguments, key)
    }
    fn selections(&self) -> Result<Vec<String>, Error> {
        self.sync().selections()
    }
}

/// The results of a batch, from the result for each item.
pub fn each<S, T, R: FromIterator<(S, Outcome<T>)>>(items: Vec<S>, resolve: impl Fn(&S) -> Outcome<T>) -> Outcome<R> {
    let resolve = |item| {
        let result = resolve(&item);
        (item, result)
    };
    Ok(items.into_iter().map(resolve).collect())
}

/// What the function of a resolver gets.
pub struct Call {
    pub args: JsonMap,
    pub object: SyncData,
    pub query: SyncData,
    pub selections: Option<Arc<dyn EngineSelectionSet>>,
    pub context: Context,
}
impl Call {
    pub fn new_object(&self, type_name: &str, fields: JsonValue) -> EngineValue {
        object(self.context.full_schema(), type_name, fields).into()
    }
    pub fn node(&self, type_name: &str, id: &str) -> EngineValue {
        node_reference(&self.context, type_name, id)
    }
    /// A reference to a root field, with a path like `a.b.c`.
    pub fn root_field(&self, type_name: &str, path: &str, args: JsonValue) -> EngineValue {
        EngineValue::RootFieldReference(root_field_reference(&self.context, type_name, path, args))
    }
    pub async fn run_query(&self, selections: &str, variables: JsonValue) -> Outcome<SyncData> {
        execute_selections(&self.context, "Query", selections, variables).await
    }
    pub async fn run_mutation(&self, selections: &str, variables: JsonValue) -> Outcome<SyncData> {
        execute_selections(&self.context, "Mutation", selections, variables).await
    }
}
pub fn node_reference(context: &Context, type_name: &str, id: &str) -> EngineValue {
    let object_type = context.full_schema().schema().get_object(type_name).unwrap();
    EngineValue::NodeReference(context.create_node_reference(id, object_type))
}
pub fn root_field_reference(
    context: &Context,
    type_name: &str,
    path: &str,
    args: JsonValue,
) -> Arc<RootFieldReference> {
    let object_type = context.full_schema().schema().get_object(type_name).unwrap();
    context.create_root_field_reference(path.split('.').map(Into::into).collect(), object_type, map(args))
}
pub async fn execute_selections(
    context: &Context,
    type_name: &str,
    selections: &str,
    variables: JsonValue,
) -> Outcome<SyncData> {
    let selections = create_selections_from_text(context.full_schema(), type_name, selections, map(variables))?;
    let options = match type_name {
        "Mutation" => ResolveSelectionSetOptions::mutation(),
        _ => ResolveSelectionSetOptions::default(),
    };
    context.resolve_selection_set(&selections, options).await
}

type ResolveVariables = Arc<dyn Fn(ResolveContext, Context) -> BoxFuture<'static, Outcome<JsonMap>> + Send + Sync>;
struct TestVariables {
    names: Vec<String>,
    required: Option<Arc<RequiredSelectionSet>>,
    resolve: ResolveVariables,
}
impl VariablesResolver for TestVariables {
    fn variable_names(&self) -> IndexSet<String> {
        self.names.iter().cloned().collect()
    }
    fn required_selection_set(&self) -> Option<&Arc<RequiredSelectionSet>> {
        self.required.as_ref()
    }
    fn resolve<'a>(
        &'a self,
        resolve_context: &'a ResolveContext,
        context: &'a Context,
    ) -> BoxFuture<'a, Outcome<JsonMap>> {
        (self.resolve)(resolve_context.clone(), context.clone())
    }
}

/// Selections that a resolver or a checker requires, with the variables in them.
#[derive(Clone)]
pub struct Required {
    type_name: String,
    selections: String,
    /// Create the resolver of variables, for a checker or not.
    variables: Vec<Arc<dyn Fn(bool) -> Arc<dyn VariablesResolver> + Send + Sync>>,
    arguments: Vec<SelectionSetVariable>,
}
pub fn required(type_name: &str, selections: &str) -> Required {
    Required { type_name: type_name.into(), selections: selections.into(), variables: vec![], arguments: vec![] }
}
impl Required {
    pub fn variables(
        self,
        names: &[&str],
        resolve: impl Fn(&ResolveContext) -> Outcome<JsonValue> + Send + Sync + 'static,
    ) -> Self {
        self.variables_async(names, None, move |resolve_context, _| {
            let variables = resolve(&resolve_context);
            async move { variables }
        })
    }
    /// Variables that are computed from required selections of their own.
    pub fn variables_from(
        self,
        names: &[&str],
        from: Required,
        resolve: impl Fn(&ResolveContext) -> Outcome<JsonValue> + Send + Sync + 'static,
    ) -> Self {
        self.variables_async(names, Some(from), move |resolve_context, _| {
            let variables = resolve(&resolve_context);
            async move { variables }
        })
    }
    pub fn variables_async<F>(
        mut self,
        names: &[&str],
        from: Option<Required>,
        resolve: impl Fn(ResolveContext, Context) -> F + Send + Sync + 'static,
    ) -> Self
    where
        F: Future<Output = Outcome<JsonValue>> + Send + 'static,
    {
        let names: Vec<_> = names.iter().map(|name| name.to_string()).collect();
        let resolve: ResolveVariables = Arc::new(move |resolve_context, context| {
            let variables = resolve(resolve_context, context);
            async move { Ok(map(variables.await?)) }.boxed()
        });
        self.variables.push(Arc::new(move |for_checker| {
            let required = from.as_ref().map(|from| from.build(for_checker, None));
            Arc::new(TestVariables { names: names.clone(), required, resolve: resolve.clone() })
        }));
        self
    }
    pub fn variable(mut self, resolver: Arc<dyn VariablesResolver>) -> Self {
        self.variables.push(Arc::new(move |_| resolver.clone()));
        self
    }
    /// A variable with the value of an argument, or of a field in it.
    pub fn argument(mut self, name: &str, path: &str) -> Self {
        self.arguments.push(SelectionSetVariable::from_argument(name, path));
        self
    }
    pub fn build(&self, for_checker: bool, attribution: Option<ExecutionAttribution>) -> Arc<RequiredSelectionSet> {
        let selections = parse_selections(&self.type_name, &self.selections).unwrap();
        let both = Some(&selections);
        let arguments =
            from_selection_set_variables(both, both, &self.arguments, for_checker, attribution.as_ref()).unwrap();
        let variables = self.variables.iter().map(|create| create(for_checker)).chain(arguments).collect();
        let required = RequiredSelectionSet::new(selections, variables, for_checker).unwrap();
        Arc::new(required.with_attribution(Some(attribution.unwrap_or_default())))
    }
}

type ResolveFields =
    Arc<dyn Fn(Vec<Arc<FieldSelector>>, Context) -> BoxFuture<'static, Outcome<FieldResults>> + Send + Sync>;
pub struct Resolver {
    id: String,
    metadata: ResolverMetadata,
    object_selections: Option<Arc<RequiredSelectionSet>>,
    query_selections: Option<Arc<RequiredSelectionSet>>,
    is_batching: bool,
    is_selective: bool,
    resolve: ResolveFields,
}
impl Resolver {
    fn from_batch(is_batching: bool, resolve: ResolveFields) -> Self {
        Self {
            id: String::new(),
            metadata: ResolverMetadata::for_mock("mock-resolver-name"),
            object_selections: None,
            query_selections: None,
            is_batching,
            is_selective: false,
            resolve,
        }
    }
    pub fn new<F, V>(resolve: impl Fn(Call) -> F + Send + Sync + 'static) -> Self
    where
        F: Future<Output = Outcome<V>> + Send + 'static,
        V: Into<EngineValue>,
    {
        let resolve = Arc::new(resolve);
        let resolve_one = move |selector: Arc<FieldSelector>, context: Context| {
            let resolve = resolve.clone();
            async move {
                let call = Call {
                    args: (*selector.arguments).clone(),
                    object: (selector.sync_object_value_getter)().await?,
                    query: (selector.sync_query_value_getter)().await?,
                    selections: selector.selections.clone(),
                    context,
                };
                resolve(call).await.map(Into::into)
            }
        };
        let resolve_one = Arc::new(resolve_one);
        Self::from_batch(
            false,
            Arc::new(move |selectors, context| {
                let resolve_one = resolve_one.clone();
                async move {
                    assert_eq!(1, selectors.len(), "Unbatched resolver should only receive single selector");
                    let selector = selectors[0].clone();
                    Ok(FieldResults::from_iter([(selector.clone(), resolve_one(selector, context).await)]))
                }
                .boxed()
            }),
        )
    }
    /// For a subscription field, whose only event is the value of this resolver.
    pub fn as_event(self) -> Self {
        let resolve = self.resolve.clone();
        let resolve = move |selectors, context| {
            let results = resolve(selectors, context);
            let event = |value: EngineValue| EventSource::value(stream::once(ready(Ok(value))).boxed());
            async move { Ok(results.await?.into_iter().map(|(key, value)| (key, value.map(event))).collect()) }.boxed()
        };
        Self { resolve: Arc::new(resolve), ..self }
    }
    /// Always gives this value.
    pub fn value(value: impl Into<EngineValue>) -> Self {
        let value = value.into();
        Self::new(move |_| std::future::ready(Ok(value.clone())))
    }
    pub fn batch<F>(resolve: impl Fn(Vec<Arc<FieldSelector>>, Context) -> F + Send + Sync + 'static) -> Self
    where
        F: Future<Output = Outcome<FieldResults>> + Send + 'static,
    {
        Self::from_batch(true, Arc::new(move |selectors, context| resolve(selectors, context).boxed()))
    }
    pub fn selective(mut self) -> Self {
        self.is_selective = true;
        self
    }
    pub fn named(mut self, name: &str) -> Self {
        self.metadata = ResolverMetadata::for_mock(name);
        self
    }
    pub fn of_module(mut self, name: &str) -> Self {
        self.metadata.module_metadata = Some(ModuleMetadata { name: Some(name.into()) });
        self
    }
    fn attribution(&self) -> Option<ExecutionAttribution> {
        Some(ExecutionAttribution::from_resolver(&self.metadata.name))
    }
    pub fn object(mut self, required: Required) -> Self {
        self.object_selections = Some(required.build(false, self.attribution()));
        self
    }
    pub fn query(mut self, required: Required) -> Self {
        self.query_selections = Some(required.build(false, self.attribution()));
        self
    }
    /// Object and query selections that share their variables. An empty text means no selections.
    /// Kotlin: `fieldWithFromFieldVariables`.
    pub fn selecting(
        mut self,
        type_name: &str,
        object: &str,
        query: &str,
        variables: &[SelectionSetVariable],
    ) -> Outcome<Self> {
        let parse = |type_name, text: &str| (!text.is_empty()).then(|| parse_selections(type_name, text)).transpose();
        let (object, query) = (parse(type_name, object)?, parse("Query", query)?);
        let resolvers = from_selection_set_variables(object.as_ref(), query.as_ref(), variables, false, None)?;
        let build = |selections| RequiredSelectionSet::new(selections, resolvers.clone(), false).map(Arc::new);
        self.object_selections = object.map(build).transpose()?;
        self.query_selections = query.map(build).transpose()?;
        Ok(self)
    }
}
impl FieldResolverExecutor for Resolver {
    fn object_selection_set(&self) -> Option<&Arc<RequiredSelectionSet>> {
        self.object_selections.as_ref()
    }
    fn query_selection_set(&self) -> Option<&Arc<RequiredSelectionSet>> {
        self.query_selections.as_ref()
    }
    fn is_selective(&self) -> bool {
        self.is_selective
    }
    fn resolver_id(&self) -> &str {
        &self.id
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
    ) -> BoxFuture<'a, Outcome<FieldResults>> {
        (self.resolve)(selectors.to_vec(), context.clone())
    }
}

type ResolveNodes = Arc<dyn Fn(Vec<NodeSelector>, Context) -> BoxFuture<'static, Outcome<NodeResults>> + Send + Sync>;
pub struct NodeResolver {
    type_name: String,
    metadata: ResolverMetadata,
    is_batching: bool,
    is_selective: bool,
    resolve: ResolveNodes,
}
impl NodeResolver {
    /// Resolves one node at a time, each from its ID.
    pub fn new<F>(resolve: impl Fn(NodeSelector, Context) -> F + Send + Sync + 'static) -> Self
    where
        F: Future<Output = Outcome<SyncData>> + Send + 'static,
    {
        let resolve = Arc::new(resolve);
        let resolver = Self::batch(move |selectors, context| {
            let resolve = resolve.clone();
            async move {
                let mut results = NodeResults::default();
                for selector in selectors {
                    let data = resolve(selector.clone(), context.clone()).await;
                    results.insert(selector, data.map(|data| data as Arc<dyn EngineObjectData>));
                }
                Ok(results)
            }
        });
        Self { is_batching: false, ..resolver }
    }
    pub fn batch<F>(resolve: impl Fn(Vec<NodeSelector>, Context) -> F + Send + Sync + 'static) -> Self
    where
        F: Future<Output = Outcome<NodeResults>> + Send + 'static,
    {
        Self {
            type_name: String::new(),
            metadata: ResolverMetadata::for_mock(""),
            is_batching: true,
            is_selective: false,
            resolve: Arc::new(move |selectors, context| resolve(selectors, context).boxed()),
        }
    }
    pub fn selective(mut self) -> Self {
        self.is_selective = true;
        self
    }
}
impl NodeResolverExecutor for NodeResolver {
    fn type_name(&self) -> &str {
        &self.type_name
    }
    fn metadata(&self) -> &ResolverMetadata {
        &self.metadata
    }
    fn is_batching(&self) -> bool {
        self.is_batching
    }
    fn is_selective(&self) -> bool {
        self.is_selective
    }
    fn resolve<'a>(
        &'a self,
        selectors: &'a [NodeSelector],
        context: &'a Context,
    ) -> BoxFuture<'a, Outcome<NodeResults>> {
        (self.resolve)(selectors.to_vec(), context.clone())
    }
}

pub type CheckerData = IndexMap<String, SyncData>;
type Check = Arc<dyn Fn(JsonMap, CheckerData, Context) -> BoxFuture<'static, Outcome<()>> + Send + Sync>;
/// Denies access if its function fails.
pub struct Checker {
    required: CheckerSelectionSets,
    check: Check,
    /// A resolver that reads the field with this directive is not denied access.
    bypass_directive: Option<&'static str>,
}
impl Checker {
    pub fn new(check: impl Fn(JsonMap, CheckerData) -> Outcome<()> + Send + Sync + 'static) -> Self {
        Self::new_async(move |args, data| std::future::ready(check(args, data)))
    }
    pub fn new_async<F>(check: impl Fn(JsonMap, CheckerData) -> F + Send + Sync + 'static) -> Self
    where
        F: Future<Output = Outcome<()>> + Send + 'static,
    {
        Self::with_context(move |args, data, _| check(args, data))
    }
    pub fn with_context<F>(check: impl Fn(JsonMap, CheckerData, Context) -> F + Send + Sync + 'static) -> Self
    where
        F: Future<Output = Outcome<()>> + Send + 'static,
    {
        let check: Check = Arc::new(move |args, data, context| check(args, data, context).boxed());
        Self { required: Default::default(), check, bypass_directive: None }
    }
    pub fn allowing() -> Self {
        Self::new(|_, _| Ok(()))
    }
    pub fn denying(message: &'static str) -> Self {
        Self::new(move |_, _| Err(failure(message)))
    }
    pub fn bypassed_by(mut self, directive: &'static str) -> Self {
        self.bypass_directive = Some(directive);
        self
    }
    pub fn requiring(mut self, key: &str, required: Required) -> Self {
        self.required.insert(key.into(), Some(required.build(true, None)));
        self
    }
}
struct Denied(Error, Option<&'static str>);
impl CheckerError for Denied {
    fn error(&self) -> Error {
        self.0.clone()
    }
    fn is_error_for_resolver(&self, context: &CheckerResultContext) -> bool {
        let is_bypassed = |name| context.field_directives.as_ref()?.has_directive(name, None).ok();
        !self.1.and_then(is_bypassed).unwrap_or(false)
    }
    fn combine(self: Arc<Self>, field_result: Arc<dyn CheckerError>) -> Arc<dyn CheckerError> {
        field_result
    }
}
impl CheckerExecutor for Checker {
    fn required_selection_sets(&self) -> &CheckerSelectionSets {
        &self.required
    }
    fn execute<'a>(
        &'a self,
        arguments: &'a JsonMap,
        object_data: &'a CheckerData,
        context: &'a Context,
        _checker_type: CheckerType,
    ) -> BoxFuture<'a, Outcome<CheckerResult>> {
        async move {
            Ok(match (self.check)(arguments.clone(), object_data.clone(), context.clone()).await {
                Ok(()) => CheckerResult::Success,
                Err(failure) => CheckerResult::Error(Arc::new(Denied(failure, self.bypass_directive))),
            })
        }
        .boxed()
    }
}

/// A schema with its resolvers and checkers. Coordinates are like `Type.field`.
#[derive(Clone)]
pub struct Module {
    pub schema: EngineSchema,
    fields: Vec<ResolverOfField>,
    nodes: Vec<ResolverOfNode>,
    checkers: Checkers,
    has_builtin_resolvers: bool,
    config: EngineConfiguration,
}
pub fn module(sdl: &str) -> Module {
    Module::of(schema(sdl))
}
impl Module {
    pub fn of(schema: EngineSchema) -> Self {
        // Kotlin: `EngineConfiguration.featureTestDefault`, which turns the runtime flags on.
        let config = EngineConfiguration { missing_field_errors_enabled: true, ..EngineConfiguration::default() };
        let (fields, nodes, checkers) = Default::default();
        Self { schema, fields, nodes, checkers, has_builtin_resolvers: true, config }
    }
    fn split(&self, coordinate: &str) -> Coordinate {
        let (type_name, field_name) = coordinate.split_once('.').unwrap();
        let object_type = self.schema.schema().get_object(type_name);
        let has_field = object_type.is_some_and(|object_type| object_type.fields.contains_key(field_name));
        assert!(has_field, "{coordinate} is not in the schema");
        Coordinate::new(type_name, field_name)
    }
    pub fn value(self, coordinate: &str, value: impl Into<EngineValue>) -> Self {
        self.field(coordinate, Resolver::value(value))
    }
    /// The field gives an object of its type with these fields.
    pub fn object(self, coordinate: &str, fields: JsonValue) -> Self {
        let Coordinate { type_name, field_name } = self.split(coordinate);
        let object_type = self.schema.schema().get_object(&type_name).unwrap();
        let field_type = object_type.fields[field_name.as_str()].ty.inner_named_type().clone();
        let value = object(&self.schema, &field_type, fields);
        self.value(coordinate, value)
    }
    pub fn field(mut self, coordinate: &str, resolver: Resolver) -> Self {
        let key = self.split(coordinate);
        let resolver = Resolver { id: coordinate.into(), ..resolver };
        self.fields.push(ResolverOfField { coordinate: key, executor: Arc::new(resolver) });
        self
    }
    pub fn checker(mut self, coordinate: &str, checker: Checker) -> Self {
        self.split(coordinate);
        assert!(self.checkers.0.insert(coordinate.into(), Arc::new(checker)).is_none(), "{coordinate} twice");
        self
    }
    pub fn type_checker(mut self, type_name: &str, checker: Checker) -> Self {
        assert!(self.checkers.0.insert(type_name.into(), Arc::new(checker)).is_none(), "{type_name} twice");
        self
    }
    pub fn node(mut self, type_name: &str, resolver: NodeResolver) -> Self {
        assert!(self.schema.schema().get_object(type_name).is_some(), "{type_name} is not in the schema");
        let metadata = ResolverMetadata::for_mock(format!("Node:{type_name}"));
        let resolver = NodeResolver { type_name: type_name.into(), metadata, ..resolver };
        self.nodes.push(ResolverOfNode { type_name: type_name.into(), executor: Arc::new(resolver) });
        self
    }
    /// Kotlin: `withoutDefaultQueryNodeResolvers`.
    pub fn without_builtin_resolvers(mut self) -> Self {
        self.has_builtin_resolvers = false;
        self
    }
    pub fn config(mut self, change: impl FnOnce(&mut EngineConfiguration)) -> Self {
        change(&mut self.config);
        self
    }
    /// Accepts queries of any size, up to what the engine itself can execute.
    pub fn any_query_size(self) -> Self {
        self.config(|config| (config.query_limits.max_fields, config.query_limits.max_depth) = (usize::MAX, usize::MAX))
    }
    /// For requests that only end because they take too long.
    pub fn short_timeout(self) -> Self {
        self.config(|config| config.request_timeout = Some(Duration::from_millis(100)))
    }
    pub fn engine(self) -> Runner {
        let schema = self.schema.clone();
        self.engine_for(schema)
    }
    /// The engine for clients that see another schema.
    pub fn engine_for(self, schema: EngineSchema) -> Runner {
        self.try_engine_for(schema).unwrap()
    }
    /// The error if the module is invalid.
    pub fn invalid(self) -> Error {
        let schema = self.schema.clone();
        self.try_engine_for(schema).err().expect("the module is valid")
    }
    fn try_engine_for(self, schema: EngineSchema) -> Outcome<Runner> {
        let builtin = if self.has_builtin_resolvers { builtin_modules(&self.schema) } else { vec![] };
        let module = ModuleResolvers::of_executors("test/module", self.fields, self.nodes);
        let factory = DispatcherRegistryFactory {
            checker_factories: vec![Arc::new(self.checkers)],
            ..DispatcherRegistryFactory::default()
        };
        let registry = factory.create(&self.schema, &[module], &builtin)?;
        let schemas = SchemaRegistry::with_base(FullSchema::from(self.schema), schema);
        let engine = StandardEngine::new(Arc::new(schemas), self.config, registry);
        Ok(Runner { engine: Arc::new(engine) })
    }
}

/// The checkers by `Type.field` or `Type`.
#[derive(Clone, Default)]
struct Checkers(HashMap<String, Arc<dyn CheckerExecutor>>);
impl CheckerExecutorFactory for Checkers {
    fn checker_executor_for_field(
        &self,
        _: &EngineSchema,
        type_name: &str,
        field_name: &str,
    ) -> Outcome<Option<Arc<dyn CheckerExecutor>>> {
        Ok(self.0.get(&format!("{type_name}.{field_name}")).cloned())
    }
    fn checker_executor_for_type(
        &self,
        _: &EngineSchema,
        type_name: &str,
    ) -> Outcome<Option<Arc<dyn CheckerExecutor>>> {
        Ok(self.0.get(type_name).cloned())
    }
}

#[derive(Clone)]
pub struct Runner {
    pub engine: Arc<dyn Engine>,
}
impl Runner {
    pub async fn run(&self, query: &str) -> ExecutionResult {
        self.run_input(ExecutionInput::new(query, SchemaId::Base)).await
    }
    pub async fn run_with(&self, query: &str, variables: JsonValue) -> ExecutionResult {
        let input = ExecutionInput::builder().schema_id(SchemaId::Base).operation_text(query).variables(map(variables));
        self.run_input(input.build().unwrap()).await
    }
    /// The result of a subscription is that of its first event.
    pub async fn run_input(&self, input: ExecutionInput) -> ExecutionResult {
        let is_subscription = input.operation_text.starts_with("subscription");
        let result = tokio::time::timeout(Duration::from_secs(10), self.engine.execute(input, is_subscription)).await;
        match result.expect("the execution hangs").unwrap() {
            EngineExecutionResult::Complete(result) => result,
            EngineExecutionResult::Subscription(mut results) => {
                let first = tokio::time::timeout(Duration::from_secs(10), results.next()).await;
                first.expect("the event hangs").expect("there is an event").unwrap()
            }
            _ => panic!("expected a complete result"),
        }
    }
    /// For a client that accepts deferred parts later.
    pub async fn run_incrementally(&self, query: &str, variables: JsonValue) -> EngineExecutionResult {
        let input = ExecutionInput::builder()
            .schema_id(SchemaId::Base)
            .operation_text(query)
            .variables(map(variables))
            .build()
            .unwrap();
        let result = tokio::time::timeout(Duration::from_secs(10), self.engine.execute(input, true)).await;
        result.expect("the execution hangs").unwrap()
    }
    pub async fn run_for(&self, query: &str, request_context: &'static str) -> ExecutionResult {
        let input = ExecutionInput::builder()
            .schema_id(SchemaId::Base)
            .operation_text(query)
            .request_context(Arc::new(request_context));
        self.run_input(input.build().unwrap()).await
    }
    /// Checks the data, and that there are no errors.
    #[track_caller]
    pub fn assert_data<'a>(&'a self, query: &'a str, expected: JsonValue) -> impl Future<Output = ()> + 'a {
        let caller = std::panic::Location::caller();
        async move {
            let result = self.run(query).await;
            assert_eq!(Vec::<String>::new(), errors(&result), "at {caller}");
            assert_eq!(expected, data(&result), "at {caller}");
        }
    }
}

/// The data of the response, or null.
pub fn data(result: &ExecutionResult) -> JsonValue {
    result.data.clone().map_or(JsonValue::Null, JsonValue::Object)
}
/// Whether the request was stopped, because it took too long.
pub fn is_too_long(result: &ExecutionResult) -> bool {
    result.data.is_none() && errors(result) == [": The request took too long."]
}
/// The path and message of each error, like `/a[0]/b: message`.
pub fn errors(result: &ExecutionResult) -> Vec<String> {
    let path = |path: &Option<ResultPath>| path.as_ref().map(ToString::to_string).unwrap_or_default();
    result.errors.iter().map(|error| format!("{}: {}", path(&error.path), error.message)).collect()
}
pub fn error_paths(result: &ExecutionResult) -> Vec<String> {
    errors(result).iter().map(|error| error.split(": ").next().unwrap_or_default().to_owned()).collect()
}
