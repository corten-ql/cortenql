//! What resolvers get.
use std::fmt;
use std::hash::{Hash, Hasher};
use std::ops::Deref;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use apollo_compiler::ast::{OperationDefinition, OperationType, VariableDefinition};
use cortenql_engine::api::caller::Caller;
use cortenql_engine::api::document_parser::parse_document;
use cortenql_engine::api::engine_execution_context::EngineExecutionContext;
use cortenql_engine::api::engine_selection_set::EngineSelectionSet;
use cortenql_engine::api::field_resolver_executor::{FieldSelector, SyncValueGetter};
use cortenql_engine::api::node_resolver_executor::NodeSelector;
use cortenql_engine::api::options::ResolveSelectionSetOptions;
use cortenql_engine::api::resolver_metadata::ResolverType;
use cortenql_engine::api::JsonMap;
use cortenql_errors::error::Error;
use cortenql_errors::types::{handle_framework_errors, handle_framework_errors_async};
use cortenql_graphql::ast_node::AstNode;
use cortenql_graphql::graphql_schema::GraphQLSchema;
use cortenql_graphql::parsed_selections::{FragmentDefinitions, ParsedSelections};
use cortenql_graphql::selections_parser::{parse_operation_selections, OperationSelections};
use cortenql_graphql::validation::{validate_document, ValidationError, ValidationErrorType};
use cortenql_graphql::values_resolver::coerce_variable_values;
use cortenql_graphql::variable_usages::collect_variable_definitions;

use crate::api::context::Context;
use crate::api::global_id::GlobalId;
use crate::api::input::Arguments;
use crate::api::object::{to_object, EngineObjectRef, Object};
use crate::api::output_value::usage_error;
use crate::api::reflect::{CompositeField, GraphQLType, Mutation, NodeObject, Query, RootObjectField};
use crate::api::resolver::{
    HasObjectValue, MutationField, ResolverField, SelectiveField, SelectiveNode, SubscriptionField,
};
use crate::api::selection_set::SelectionSet;
use crate::api::variables::Variables;
use cortenql_engine::runtime::select::create_selections;

/// What all resolvers can do: run a query, and refer to nodes and root fields that the engine resolves.
/// Dereferences to the [`Context`] that builders need.
#[derive(Clone)]
pub struct ResolverContext {
    inner: Arc<ResolverInner>,
}

/// The shared content of a [`ResolverContext`].
struct ResolverInner {
    context: Context,
    engine: Arc<dyn EngineExecutionContext>,
    /// The named fragments of the module, which operations can use.
    fragments: Arc<FragmentDefinitions>,
    /// Whether the resolver of a subscription has returned its stream, which goes on after the request.
    stream_runs: AtomicBool,
}

impl Deref for ResolverContext {
    type Target = Context;
    fn deref(&self) -> &Context {
        &self.inner.context
    }
}

impl ResolverContext {
    /// Called by the runtime. `fragments` are the named fragments of the module.
    pub fn new(engine: Arc<dyn EngineExecutionContext>, fragments: Arc<FragmentDefinitions>) -> Self {
        let context = Context::from_engine(&*engine);
        Self { inner: Arc::new(ResolverInner { context, engine, fragments, stream_runs: AtomicBool::new(false) }) }
    }

    /// Runs a query within the same request and returns its result as the query type. `operation` is a document
    /// with one query and any fragments, such as `query { viewer { name } }`. It can also use the named fragments
    /// of the module. Only what the operation selects can be read from the result.
    ///
    /// The operation is validated like that of a client, but against the full schema. Fails if it is invalid or uses
    /// `@defer`, or if `variables` has one that it does not declare or a value of another type. Also fails if a variable
    /// has no value, unless its type is nullable or it has a default value.
    ///
    /// The operation can also be only fields, such as `film(id: $id) { title }`. All of their variables need a value.
    ///
    /// ```no_run
    /// # include!(concat!(env!("CARGO_MANIFEST_DIR"), "/testdata/examples.rs"));
    /// # async fn example(ctx: FieldContext<query::CharacterSummary>) -> Result<()> {
    /// let query = "query ($name: String!) {
    ///     searchCharacter(search: { byName: $name }) { name }
    /// }";
    /// let variables = Variables::new().with("name", ctx.arguments().name()?);
    /// let result: Query = ctx.query(query, variables).await?;
    /// let character = result.try_search_character()?;
    /// # Ok(())
    /// # }
    /// # fn main() {}
    /// ```
    pub async fn query<Q: Query>(&self, operation: &str, variables: Variables) -> Result<Q, Error> {
        self.execute(OperationType::Query, operation, variables, ResolveSelectionSetOptions::default()).await
    }

    /// Parses the operation, has the engine resolve its selections on the root type, and wraps the data as `T`.
    async fn execute<T: Object>(
        &self,
        operation_type: OperationType,
        operation: &str,
        variables: Variables,
        options: ResolveSelectionSetOptions,
    ) -> Result<T, Error> {
        let name = operation_type.name();
        if self.inner.stream_runs.load(Ordering::Relaxed) {
            return Err(usage_error(format!(
                "ctx.{name} only works before the resolver of a subscription returns its stream. An event can refer to \
                 nodes with ctx.node_ref, and the engine loads them for each event."
            )));
        }
        let selections = handle_framework_errors("selectionsForOperation", || {
            self.selections(T::NAME, operation_type, operation, variables)
        })?;
        handle_framework_errors_async(name, async {
            let data = self.inner.engine.resolve_selection_set(&selections, options).await?;
            to_object(self, EngineObjectRef::Data(data))
        })
        .await
    }

    /// The selections of an operation with its variables. Fails if the operation uses `@defer`, is invalid, or gets
    /// other variables than it declares.
    fn selections(
        &self,
        type_name: &str,
        operation_type: OperationType,
        text: &str,
        variables: Variables,
    ) -> Result<Arc<dyn EngineSelectionSet>, Error> {
        let parsed =
            parse_operation_selections(type_name, operation_type, text, &self.inner.fragments, parse_document)?;
        let selections = &parsed.selections;
        let usages = selections.find_defer_usages();
        if !usages.is_empty() {
            let usages: Vec<_> = usages.iter().map(|usage| usage.to_string()).collect();
            return Err(usage_error(format!(
                "@defer is not allowed in ctx.query or ctx.mutation operations. \
                 These operations must resolve synchronously. Found: {}",
                usages.join(", ")
            )));
        }
        let schema = self.inner.engine.full_schema().schema();
        check_operation(schema, operation_type, &parsed)?;
        let mut variables = variables.into_data(self)?;
        if parsed.is_operation {
            complete_variables(schema, parsed.operation(), &mut variables)?;
        } else {
            check_undeclared_variables(schema, operation_type, selections, &mut variables)?;
        }
        create_selections(self.inner.engine.full_schema(), parsed.selections, variables)
    }

    /// A reference to the node with this ID, to return from a field resolver or to put into a builder. The engine
    /// resolves it with the node resolver of its type when the field resolver returns it. Only its ID can be read.
    ///
    /// Fails if the schema has no object type with the name of the ID.
    ///
    /// ```no_run
    /// # include!(concat!(env!("CARGO_MANIFEST_DIR"), "/testdata/examples.rs"));
    /// #[resolver]
    /// async fn user(ctx: FieldContext<query::User>) -> FieldResult<query::User> {
    ///     ctx.node_ref(&GlobalId::new(ctx.arguments().id()?))
    /// }
    /// # fn main() {}
    /// ```
    pub fn node_ref<T: NodeObject>(&self, id: &GlobalId<T>) -> Result<T, Error> {
        handle_framework_errors(&format!("nodeRef({})", id.type_name()), || {
            let object_type = self.object_type(id.type_name())?;
            let node = self.inner.engine.create_node_reference(&self.serialize_global_id(id), &object_type);
            to_object(self, EngineObjectRef::Node(node))
        })
    }

    /// The value of a field of the query type, which the engine resolves if it is needed. For example
    /// `ctx.root_field_ref(query::Viewer, NoArguments)`. Nothing of it can be read.
    pub fn root_field_ref<F: RootObjectField>(&self, _field: F, arguments: F::Arguments) -> Result<F::Type, Error> {
        let type_name = <F::Type as GraphQLType>::NAME;
        handle_framework_errors(&format!("rootFieldRef({type_name})"), || {
            let object_type = self.object_type(type_name)?;
            let path = F::PATH.iter().map(|name| name.to_string()).collect();
            let field = self.inner.engine.create_root_field_reference(path, &object_type, arguments.to_data());
            to_object(self, EngineObjectRef::RootField(field))
        })
    }
}

/// Fails if the operation is of another type or not valid.
fn check_operation(schema: &GraphQLSchema, expected: OperationType, parsed: &OperationSelections) -> Result<(), Error> {
    let actual = parsed.operation().operation_type;
    if actual != expected {
        return Err(usage_error(format!("ctx.{expected} cannot run a {actual}")));
    }
    let errors = validate_document(schema, &parsed.document);
    // Fields without `query { .. }` around them have no place to declare variables.
    let is_mistake =
        |error: &&ValidationError| parsed.is_operation || error.error_type != ValidationErrorType::UndefinedVariable;
    let messages: Vec<_> = errors.iter().filter(is_mistake).map(|error| error.message.as_str()).collect();
    if messages.is_empty() {
        return Ok(());
    }
    Err(usage_error(format!("The operation given to ctx.{expected} is not valid: {}", messages.join("; "))))
}

/// Checks the values against their types, as for a client, and adds the default values that the operation declares.
/// Fails if a variable is not declared, or if one that is not nullable has neither a value nor a default one.
fn complete_variables(
    schema: &GraphQLSchema,
    operation: &OperationDefinition,
    values: &mut JsonMap,
) -> Result<(), Error> {
    let is_declared = |name: &String| operation.variables.iter().any(|variable| variable.name == name.as_str());
    if let Some(name) = values.keys().find(|name| !is_declared(name)) {
        return Err(usage_error(format!("There is a value for ${name}, but the operation does not declare it")));
    }
    let is_missing = |variable: &VariableDefinition| {
        variable.ty.is_non_null() && variable.default_value.is_none() && !values.contains_key(&*variable.name)
    };
    if let Some(variable) = operation.variables.iter().find(|variable| is_missing(variable)) {
        let VariableDefinition { name, ty: variable_type, .. } = &**variable;
        return Err(usage_error(format!(
            "There is no value for ${name}, which the operation declares as {variable_type}"
        )));
    }
    let variables = operation.variables.iter().map(|variable| &**variable);
    coerce_variables(schema, operation.operation_type, variables, values)
}

/// Checks the values for fields without an operation around them, which cannot declare their variables. The types are
/// those of the arguments that use the variables.
///
/// The fields must use the same variables that have values. Otherwise a misspelled name would leave out an argument,
/// such as the one that limits a list to one user.
fn check_undeclared_variables(
    schema: &GraphQLSchema,
    operation_type: OperationType,
    selections: &ParsedSelections,
    values: &mut JsonMap,
) -> Result<(), Error> {
    let ParsedSelections { type_name, selections, fragments } = selections;
    let variables = collect_variable_definitions(AstNode::SelectionSet(selections), schema, type_name, fragments)?;
    if let Some(variable) = variables.iter().find(|variable| !values.contains_key(&*variable.name)) {
        return Err(usage_error(format!(
            "There is no value for ${name}. To leave it out on purpose, declare it with a nullable type, as in \
             {operation_type} (${name}: {}) {{ .. }}",
            variable.ty.as_ref().clone().nullable(),
            name = variable.name,
        )));
    }
    if let Some(name) = values.keys().find(|name| !variables.iter().any(|variable| variable.name == name.as_str())) {
        return Err(usage_error(format!("There is a value for ${name}, but the operation does not use it")));
    }
    coerce_variables(schema, operation_type, &variables, values)
}

/// Replaces the values by what they are as values of their types, and adds the default ones.
fn coerce_variables<'a>(
    schema: &GraphQLSchema,
    operation_type: OperationType,
    variables: impl IntoIterator<Item = &'a VariableDefinition>,
    values: &mut JsonMap,
) -> Result<(), Error> {
    *values = coerce_variable_values(schema, variables, values).map_err(|error| {
        usage_error(format!("A value for ctx.{operation_type} is wrong: {}", error.client_message()))
    })?;
    Ok(())
}

/// What the resolver of the field `F` gets: the arguments of the field, the values it required, and what
/// is selected on the field.
///
/// It dereferences to [`ResolverContext`] and from there to [`Context`], so it also has `node_ref`, `query`,
/// `request_context` and `global_id_for`, and can be passed to the builder of a type. Cheap to clone.
///
/// Which methods there are depends on the field: [`object_value`](Self::object_value) and
/// [`query_value`](Self::query_value) are not there for fields of the mutation type,
/// [`mutation`](Self::mutation) is only there for them, and [`selections`](Self::selections) is for fields
/// with `@resolver(isSelective: true)`.
///
/// ```no_run
/// # include!(concat!(env!("CARGO_MANIFEST_DIR"), "/testdata/examples.rs"));
/// #[resolver(object = "anonymousReviews verifiedReviews")]
/// async fn reviews(ctx: FieldContext<user::Reviews>) -> FieldResult<user::Reviews> {
///     let user = ctx.object_value().await?;
///     let mut reviews = vec![];
///     if ctx.arguments().anonymous()? {
///         reviews = user.try_anonymous_reviews()?;
///     }
///     reviews.extend(user.try_verified_reviews()?);
///     Ok(reviews)
/// }
/// # fn main() {}
/// ```
pub struct FieldContext<F: ResolverField> {
    inner: Arc<FieldInner<F>>,
}

/// The shared content of a [`FieldContext`].
struct FieldInner<F: ResolverField> {
    resolver: ResolverContext,
    arguments: F::Arguments,
    selections: Option<Arc<dyn EngineSelectionSet>>,
    object_value: SyncValueGetter,
    query_value: SyncValueGetter,
}

impl<F: ResolverField> Clone for FieldContext<F> {
    fn clone(&self) -> Self {
        Self { inner: self.inner.clone() }
    }
}
impl<F: ResolverField> Deref for FieldContext<F> {
    type Target = ResolverContext;
    fn deref(&self) -> &ResolverContext {
        &self.inner.resolver
    }
}

impl<F: ResolverField> FieldContext<F> {
    /// Called by the runtime.
    pub fn new(resolver: ResolverContext, selector: &FieldSelector) -> Result<Self, Error> {
        let arguments = F::Arguments::from_data(&resolver, selector.arguments.clone())?;
        let inner = FieldInner {
            arguments,
            resolver,
            selections: selector.selections.clone(),
            object_value: selector.sync_object_value_getter.clone(),
            query_value: selector.sync_query_value_getter.clone(),
        };
        Ok(Self { inner: Arc::new(inner) })
    }
    /// The arguments of the field, as the generated arguments type, or `NoArguments`. Each argument has a method
    /// that reads it, such as `ctx.arguments().name()?`.
    pub fn arguments(&self) -> &F::Arguments {
        &self.inner.arguments
    }
    /// The resolver that needs the value of this field, if it is not the client. Do not use this for
    /// authorization, since the engine can give the same value to other callers.
    pub fn caller(&self) -> Option<&Caller> {
        self.inner.resolver.inner.engine.field_scope().caller.as_deref()
    }
}

impl<F: HasObjectValue> FieldContext<F> {
    /// The object that has the field, with the fields that the resolver requires with `object = "..."`.
    /// Waits until they are resolved. Only those fields can be read; reading another one fails.
    pub async fn object_value(&self) -> Result<F::Parent, Error> {
        self.value("getObjectValue", &self.inner.object_value).await
    }
    /// The query type, with the fields that the resolver requires with `query = "..."`. Waits until they
    /// are resolved. Only those fields can be read.
    pub async fn query_value(&self) -> Result<F::Query, Error> {
        self.value("getQueryValue", &self.inner.query_value).await
    }
    /// Waits for required values and wraps them as the generated type.
    async fn value<T: Object>(&self, name: &str, getter: &SyncValueGetter) -> Result<T, Error> {
        handle_framework_errors_async(name, async { to_object(self, EngineObjectRef::Data(getter().await?)) }).await
    }
}

impl<F: MutationField> FieldContext<F> {
    /// Runs a mutation within the same request and returns its result as the mutation type. `operation` is a
    /// document with one mutation. Only resolvers of mutation fields can do this.
    ///
    /// ```no_run
    /// # include!(concat!(env!("CARGO_MANIFEST_DIR"), "/testdata/examples.rs"));
    /// # async fn example(ctx: FieldContext<mutation::RenameCharacter>) -> Result<()> {
    /// let mutation = "mutation ($id: ID!, $name: String!) {
    ///     updateCharacterName(id: $id, name: $name) { name }
    /// }";
    /// let variables = Variables::new().with("id", ctx.arguments().id()?).with("name", ctx.arguments().name()?);
    /// let result: Mutation = ctx.mutation(mutation, variables).await?;
    /// # Ok(())
    /// # }
    /// # fn main() {}
    /// ```
    pub async fn mutation<M: Mutation>(&self, operation: &str, variables: Variables) -> Result<M, Error> {
        self.execute(OperationType::Mutation, operation, variables, ResolveSelectionSetOptions::mutation()).await
    }
}

impl<F: SelectiveField + CompositeField> FieldContext<F> {
    /// What is needed of the field: what the client selects, and what resolvers and access checks require. The
    /// resolver is called once for all of it.
    pub fn selections(&self) -> SelectionSet<F::Type> {
        SelectionSet::of(self.inner.selections.iter().cloned().collect())
    }
    /// The part of the selections that this resolver must provide. Leaves out fields and nodes that
    /// have their own resolver.
    pub fn owned_selections(&self) -> Result<SelectionSet<F::Type>, Error> {
        owned(self, self.inner.selections.as_ref(), ResolverType::Field)
    }
}

/// What the resolver of the subscription field `F` gets: the arguments of the field, and what it needs to make the
/// value for each event.
///
/// It dereferences to [`ResolverContext`] and from there to [`Context`], like a [`FieldContext`]. Cheap to clone.
///
/// The stream goes on after the request that started it. There, [`node_ref`](ResolverContext::node_ref),
/// [`root_field_ref`](ResolverContext::root_field_ref) and builders work, and the engine loads what they refer to anew
/// for each event. But [`query`](ResolverContext::query) only works before the resolver returns the stream.
pub struct SubscriptionContext<F: SubscriptionField> {
    inner: Arc<SubscriptionInner<F>>,
}

/// The shared content of a [`SubscriptionContext`].
struct SubscriptionInner<F: SubscriptionField> {
    resolver: ResolverContext,
    arguments: F::Arguments,
}

impl<F: SubscriptionField> Clone for SubscriptionContext<F> {
    fn clone(&self) -> Self {
        Self { inner: self.inner.clone() }
    }
}
impl<F: SubscriptionField> Deref for SubscriptionContext<F> {
    type Target = ResolverContext;
    fn deref(&self) -> &ResolverContext {
        &self.inner.resolver
    }
}
impl<F: SubscriptionField> SubscriptionContext<F> {
    /// Called by the module runtime.
    pub fn new(resolver: ResolverContext, selector: &FieldSelector) -> Result<Self, Error> {
        let arguments = F::Arguments::from_data(&resolver, selector.arguments.clone())?;
        Ok(Self { inner: Arc::new(SubscriptionInner { resolver, arguments }) })
    }
    /// Called by the module runtime when the resolver has returned its stream. Queries fail from then on.
    pub fn stream_runs(&self) {
        self.inner.resolver.inner.stream_runs.store(true, Ordering::Relaxed);
    }
    /// The arguments of the field, as the generated arguments type, or `NoArguments`.
    pub fn arguments(&self) -> &F::Arguments {
        &self.inner.arguments
    }
}

/// The part of the selections that the resolver itself must provide, as the engine projects it.
fn owned<T>(
    context: &ResolverContext,
    selections: Option<&Arc<dyn EngineSelectionSet>>,
    resolver_type: ResolverType,
) -> Result<SelectionSet<T>, Error> {
    let project = |selections| context.inner.engine.project_owned_selections(selections, resolver_type);
    Ok(SelectionSet::of(selections.map(project).transpose()?.into_iter().collect()))
}

/// What the resolver of the node type `T` gets: the ID of the node to load and, for a selective type, what is
/// selected on it.
///
/// Like [`FieldContext`], it dereferences to [`ResolverContext`] and [`Context`], so it can be passed to the
/// builder of the node. It is equal only to its own clones, so that it can be the key for the results of a
/// batch.
///
/// ```no_run
/// # include!(concat!(env!("CARGO_MANIFEST_DIR"), "/testdata/examples.rs"));
/// #[resolver]
/// async fn book_node(ctx: NodeContext<Book>) -> NodeResult<Book> {
///     Book::builder(&ctx).id(ctx.id().clone()).build()
/// }
/// # fn main() {}
/// ```
pub struct NodeContext<T> {
    inner: Arc<NodeInner<T>>,
}

/// The shared content of a [`NodeContext`].
struct NodeInner<T> {
    resolver: ResolverContext,
    id: GlobalId<T>,
    selections: Arc<dyn EngineSelectionSet>,
}

impl<T> Clone for NodeContext<T> {
    fn clone(&self) -> Self {
        Self { inner: self.inner.clone() }
    }
}
impl<T> Deref for NodeContext<T> {
    type Target = ResolverContext;
    fn deref(&self) -> &ResolverContext {
        &self.inner.resolver
    }
}
impl<T> PartialEq for NodeContext<T> {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.inner, &other.inner)
    }
}
impl<T> Eq for NodeContext<T> {}
impl<T> Hash for NodeContext<T> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        Arc::as_ptr(&self.inner).hash(state);
    }
}
impl<T> fmt::Debug for NodeContext<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "NodeContext({:?})", self.inner.id)
    }
}

impl<T: NodeObject> NodeContext<T> {
    /// Called by the runtime.
    pub fn new(resolver: ResolverContext, selector: &NodeSelector) -> Result<Self, Error> {
        let id = resolver.deserialize_global_id(&selector.id)?;
        let selections = selector.selections.clone();
        Ok(Self { inner: Arc::new(NodeInner { resolver, id, selections }) })
    }
    /// The ID of the node to load. Use `internal_id()` for the key of the module's own data.
    pub fn id(&self) -> &GlobalId<T> {
        &self.inner.id
    }
}
/// For types with `@resolver(isSelective: true)`.
impl<T: SelectiveNode> NodeContext<T> {
    /// Everything that is needed of the node: by the client, by other resolvers and by access checks.
    pub fn selections(&self) -> SelectionSet<T> {
        SelectionSet::of(vec![self.inner.selections.clone()])
    }
    /// The part of the selections that this resolver must provide. Leaves out fields and nodes that
    /// have their own resolver.
    pub fn owned_selections(&self) -> Result<SelectionSet<T>, Error> {
        owned(self, Some(&self.inner.selections), ResolverType::Node)
    }
}

/// What a variables provider gets: the arguments of the field. Dereferences to [`Context`].
pub struct VariablesContext<A> {
    context: Context,
    arguments: A,
}
impl<A: Arguments> VariablesContext<A> {
    /// Called by the runtime.
    pub fn new(context: Context, arguments: Arc<JsonMap>) -> Result<Self, Error> {
        let arguments = A::from_data(&context, arguments)?;
        Ok(Self { context, arguments })
    }
    /// The arguments of the field whose resolver has the provider.
    pub fn arguments(&self) -> &A {
        &self.arguments
    }
}
impl<A> Deref for VariablesContext<A> {
    type Target = Context;
    fn deref(&self) -> &Context {
        &self.context
    }
}
