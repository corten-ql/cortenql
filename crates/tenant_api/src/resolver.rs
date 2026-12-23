//! The traits that tenants implement to resolve fields and nodes.
use std::future::Future;
use std::sync::Arc;

use apollo_compiler::collections::IndexMap;
use cortenql_errors::throwable::Throwable;
use futures_util::future::{BoxFuture, FutureExt};

use crate::input::Arguments;
use crate::object::Object;
use crate::reflect::{NodeObject, OutputField, Query};
use crate::resolver_context::{FieldContext, NodeContext, VariablesContext};
use crate::variables::Variables;

/// A field with `@resolver`.
pub trait ResolverField: OutputField {
    /// The query type of the schema.
    type Query: Query;
    /// The arguments of the field, or `NoArguments` if it has none.
    type Arguments: Arguments;
    /// Whether the field has `@resolver(isSelective: true)`.
    const IS_SELECTIVE: bool;
}
/// A field whose resolver gets one object at a time.
pub trait UnbatchedField: ResolverField {}
/// A field with `@resolver(isBatching: true)`.
pub trait BatchedField: ResolverField {}
/// A field with `@resolver(isSelective: true)`, whose resolver can look at the selections.
pub trait SelectiveField: ResolverField {}
/// A field that is not a mutation, so that its resolver can require other fields.
pub trait HasObjectValue: ResolverField<Parent: Object> {}
/// A field of the mutation type.
pub trait MutationField: ResolverField {}

/// A type with `@resolver`.
pub trait ResolverNode: NodeObject {
    /// Whether the type has `@resolver(isSelective: true)`.
    const IS_SELECTIVE: bool;
}
/// A type whose resolver gets one ID at a time.
pub trait UnbatchedNode: ResolverNode {}
/// A type with `@resolver(isBatching: true)`.
pub trait BatchedNode: ResolverNode {}
/// A type with `@resolver(isSelective: true)`, whose resolver can look at the selections.
pub trait SelectiveNode: ResolverNode {}

/// A variable of required selections whose value the engine takes from somewhere else: an argument of the
/// field, or a field of the required selections. Paths have dots between the names.
///
/// For variables that have to be computed, use a [`VariablesProvider`].
///
/// ```ignore
/// #[resolver(
///     object = "anonymousReviews @include(if: $anonymous) verifiedReviews",
///     variables(anonymous = argument("anonymous")),
/// )]
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Variable {
    /// The name of the variable in the required selections, without the `$`.
    pub name: String,
    /// Where the value comes from.
    pub source: VariableSource,
}
/// Where the value of a [`Variable`] comes from, with the path to it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VariableSource {
    /// A field within the required selections on the object.
    ObjectField(String),
    /// A field within the required selections on the query type.
    QueryField(String),
    /// An argument of the field that the resolver is for, or a field within such an argument.
    Argument(String),
}
impl Variable {
    /// A variable `name` with the value of the field at `path` in the required selections on the object.
    pub fn from_object_field(name: impl Into<String>, path: impl Into<String>) -> Self {
        Self { name: name.into(), source: VariableSource::ObjectField(path.into()) }
    }
    /// A variable `name` with the value of the field at `path` in the required selections on the query type.
    pub fn from_query_field(name: impl Into<String>, path: impl Into<String>) -> Self {
        Self { name: name.into(), source: VariableSource::QueryField(path.into()) }
    }
    /// A variable `name` with the value of the argument at `path` of the field that the resolver is for.
    pub fn from_argument(name: impl Into<String>, path: impl Into<String>) -> Self {
        Self { name: name.into(), source: VariableSource::Argument(path.into()) }
    }
}

/// Computes the variables of required selections from the arguments of the field.
///
/// ```ignore
/// #[resolver(
///     query = "posts(userId: $user, status: $status)",
///     variables(user = computed("String!"), status = computed("String!")),
///     provider = dashboard_variables,
/// )]
/// impl FieldResolver<query::DashboardPosts> for DashboardPosts { ... }
///
/// async fn dashboard_variables(ctx: VariablesContext<QueryDashboardPostsArguments>) -> Result<Variables> {
///     let (user, status) =
///         if ctx.arguments().user_type()? == "admin" { ("admin", "all") } else { ("guest", "published") };
///     Ok(Variables::new().with("user", user.to_owned()).with("status", status.to_owned()))
/// }
/// ```
#[derive(Clone)]
pub struct VariablesProvider<A> {
    /// The name and type of each variable, such as `"first: Int"`.
    types: Vec<String>,
    /// The function of the tenant.
    provide: Arc<dyn Fn(VariablesContext<A>) -> BoxFuture<'static, Result<Variables, Throwable>> + Send + Sync>,
}
impl<A> VariablesProvider<A> {
    /// `types` has the name and the type of each variable, such as `"first: Int"`. The function must
    /// give exactly these variables.
    pub fn new<F>(types: &[&str], provide: impl Fn(VariablesContext<A>) -> F + Send + Sync + 'static) -> Self
    where
        F: Future<Output = Result<Variables, Throwable>> + Send + 'static,
    {
        let types = types.iter().map(|ty| ty.to_string()).collect();
        Self { types, provide: Arc::new(move |context| provide(context).boxed()) }
    }
    /// The name and type of each variable that the function gives, as passed to [`new`](Self::new).
    pub fn types(&self) -> &[String] {
        &self.types
    }
    /// Calls the function. The tenant runtime does this once the arguments of the field are known, and fails the
    /// resolver if the result does not have exactly the declared variables.
    pub fn provide(&self, context: VariablesContext<A>) -> BoxFuture<'static, Result<Variables, Throwable>> {
        (self.provide)(context)
    }
}

/// What a resolver needs before it runs: fields of the object that has its field, and fields of the query
/// type. `A` is the type of the arguments of the field.
///
/// Normally made by `#[resolver(object = "...", query = "...")]`. Write the method `requires` of the resolver only
/// for requirements that are built at runtime.
///
/// The engine resolves these selections first, whether or not the client selects them, and the resolver
/// reads them with `ctx.object_value()` and `ctx.query_value()`. Reading a field that is not required fails.
///
/// A fragment is a list of fields, such as `"firstname lastname"` or `"species { name }"`, or a document of
/// fragments, such as `"fragment _ on Character { ...CharacterIdentityFields }"`. If a document has several
/// fragments, the one named `Main` counts. Both forms can use the named fragments of the module. A blank
/// fragment requires nothing. An invalid one makes the build of the service fail.
///
/// ```ignore
/// struct FullName;
/// #[resolver(object = "firstname lastname")]
/// impl FieldResolver<user::FullName> for FullName {
///     async fn resolve(&self, ctx: FieldContext<user::FullName>) -> Result<String> {
///         let user = ctx.object_value().await?;
///         Ok(format!("{} {}", user.firstname_or_throw()?, user.lastname_or_throw()?))
///     }
/// }
/// ```
pub struct Requirements<A> {
    /// Selections on the object, either a list of fields or a document of fragments.
    pub object_fragment: String,
    /// Selections on the query type.
    pub query_fragment: String,
    /// Variables of the fragments that take their value from an argument or a required field.
    pub variables: Vec<Variable>,
    /// A function that computes variables of the fragments.
    pub variables_provider: Option<VariablesProvider<A>>,
}
impl<A> Default for Requirements<A> {
    fn default() -> Self {
        Self {
            object_fragment: String::new(),
            query_fragment: String::new(),
            variables: vec![],
            variables_provider: None,
        }
    }
}
impl<A> Requirements<A> {
    /// Requires fields of the object that has the field. The resolver reads them with
    /// [`object_value`](crate::resolver_context::FieldContext::object_value).
    pub fn object(fragment: impl Into<String>) -> Self {
        Self::default().and_object(fragment)
    }
    /// Requires fields of the query type. The resolver reads them with
    /// [`query_value`](crate::resolver_context::FieldContext::query_value).
    pub fn query(fragment: impl Into<String>) -> Self {
        Self::default().and_query(fragment)
    }
    /// Sets the selections on the object, replacing earlier ones.
    pub fn and_object(mut self, fragment: impl Into<String>) -> Self {
        self.object_fragment = fragment.into();
        self
    }
    /// Sets the selections on the query type, replacing earlier ones.
    pub fn and_query(mut self, fragment: impl Into<String>) -> Self {
        self.query_fragment = fragment.into();
        self
    }
    /// Adds a variable that the fragments use. Ignored if there are no selections.
    pub fn with_variable(mut self, variable: Variable) -> Self {
        self.variables.push(variable);
        self
    }
    /// Sets the function that computes variables of the fragments. Ignored if there are no selections.
    pub fn with_variables_provider(mut self, provider: VariablesProvider<A>) -> Self {
        self.variables_provider = Some(provider);
        self
    }
}

/// The result of a resolver for the field `F`: a value of the type that the field has in the schema, with an `Option` if
/// it is nullable, or an error.
pub type FieldResult<F> = Result<<F as OutputField>::Value, Throwable>;
/// The result of a resolver for a node of type `T`.
pub type NodeResult<T> = Result<T, Throwable>;

/// The objects whose field `F` a resolver resolves at once, for a field with `@resolver(isBatching: true)`. Each context
/// is one object, with its own arguments.
pub type BatchFieldContext<F> = Vec<FieldContext<F>>;
/// The result for a [`BatchFieldContext`]: one [`FieldResult`] for each context, in the same order.
///
/// An inner `Err` fails the field of that object only. An outer `Err`, or a list with another length, fails the field of
/// every object in the batch.
pub type BatchFieldResult<F> = Result<Vec<FieldResult<F>>, Throwable>;
/// The nodes that a resolver loads at once, for a type with `@resolver(isBatching: true)`. A batch never has the same ID
/// twice.
pub type BatchNodeContext<T> = Vec<NodeContext<T>>;
/// The result for a [`BatchNodeContext`]: a [`NodeResult`] for each context, with the context as its key.
///
/// An `Err` for a context fails that node only. An outer `Err`, a missing context or one that was not in the batch
/// fails every node of the batch.
pub type BatchNodeResult<T> = Result<NodeResults<T>, Throwable>;
/// The result for each node of a batch, by its context.
pub type NodeResults<T> = IndexMap<NodeContext<T>, NodeResult<T>>;

/// Resolves the field `F`, one object at a time. `F` is the marker of a field with `@resolver` in the
/// schema, such as `query::Greet` or `character::DisplayName`.
///
/// Put `#[resolver]` on the `impl`, so that `tenant_module!` finds it. A resolver for a field that has no
/// `@resolver`, or that batches, does not compile. The service does not start if a field with `@resolver` has
/// no resolver.
///
/// ```ignore
/// struct Greet;
/// #[resolver]
/// impl FieldResolver<query::Greet> for Greet {
///     async fn resolve(&self, ctx: FieldContext<query::Greet>) -> Result<Option<String>> {
///         Ok(Some(format!("Hello, {}!", ctx.arguments().name()?)))
///     }
/// }
///
/// struct DisplayName;
/// #[resolver(object = "name")]
/// impl FieldResolver<character::DisplayName> for DisplayName {
///     async fn resolve(&self, ctx: FieldContext<character::DisplayName>) -> Result<Option<String>> {
///         ctx.object_value().await?.name_or_throw()
///     }
/// }
/// ```
pub trait FieldResolver<F: UnbatchedField>: Send + Sync + 'static {
    /// The fields that the resolver needs before it runs. None by default. The properties `object` and `query` of
    /// `#[resolver]` write this method. Called once, when the resolver is added to its module, not for each request.
    fn requires(&self) -> Requirements<F::Arguments> {
        Requirements::default()
    }
    /// Computes the value of the field for one object. The type of the value is that of the field in the schema,
    /// with an `Option` if it is nullable.
    ///
    /// An `Err` or a panic fails this field only: it becomes null with an error in the response, and the null
    /// moves up if the field is non-null. To return a node, use `ctx.node_ref` instead of loading it here.
    fn resolve(&self, ctx: FieldContext<F>) -> impl Future<Output = FieldResult<F>> + Send;
}

/// Resolves the field `F` of several objects at once, for a field with `@resolver(isBatching: true)`.
///
/// The engine collects the calls for the same field that start together into one batch, so that the resolver
/// can fetch what it needs with one call.
///
/// ```ignore
/// struct Stock {
///     catalog: Arc<Catalog>,
/// }
/// #[resolver(object = "id")]
/// #[inject(catalog)]
/// impl BatchFieldResolver<product::Stock> for Stock {
///     async fn batch_resolve(&self, contexts: BatchFieldContext<product::Stock>) -> BatchFieldResult<product::Stock> {
///         self.catalog.stock_calls.fetch_add(1, Ordering::Relaxed);
///         let mut results = vec![];
///         for ctx in contexts {
///             let id = ctx.object_value().await?.id_or_throw()?;
///             results.push(Ok(id.internal_id().len() as i32 * 10));
///         }
///         Ok(results)
///     }
/// }
/// ```
pub trait BatchFieldResolver<F: BatchedField>: Send + Sync + 'static {
    /// The fields that the resolver needs before it runs. None by default. The properties `object` and `query` of
    /// `#[resolver]` write this method. Called once, when the resolver is added to its module, not for each request.
    fn requires(&self) -> Requirements<F::Arguments> {
        Requirements::default()
    }
    /// Gives one result for each context, in the same order. Each context is one object, with its own arguments.
    ///
    /// An inner `Err` fails the field of that object only. An outer `Err`, a panic, or a list with another
    /// length fails the field of every object in the batch.
    fn batch_resolve(&self, contexts: BatchFieldContext<F>) -> impl Future<Output = BatchFieldResult<F>> + Send;
}

/// Resolves nodes of type `T` by their ID, one at a time. `T` is an object type that implements `Node` and
/// has `@resolver` in the schema.
///
/// The engine calls it for every reference to such a node, as made with `ctx.node_ref`, and for the fields
/// `node` and `nodes` of the query type.
///
/// ```ignore
/// /// Called for every reference to a user.
/// struct UserNode {
///     database: Arc<Database>,
/// }
/// #[resolver]
/// #[inject(database)]
/// impl NodeResolver<User> for UserNode {
///     async fn resolve(&self, ctx: NodeContext<User>) -> Result<User> {
///         let id = ctx.id().internal_id();
///         let user = self.database.users.lock().unwrap().get(id).cloned();
///         let (firstname, lastname) = user.ok_or_else(|| Throwable::message(format!("User not found: {id}")))?;
///         User::builder(&ctx).id(ctx.id().clone()).firstname(firstname).lastname(lastname).build()
///     }
/// }
/// ```
pub trait NodeResolver<T: UnbatchedNode>: Send + Sync + 'static {
    /// Loads the node with the ID of the context. An `Err` fails every field that refers to the node.
    ///
    /// The node must be made with a builder, and not with
    /// [`node_ref`](crate::resolver_context::ResolverContext::node_ref). It needs the fields that have no
    /// resolver of their own; a selective resolver can leave out those that are not selected.
    fn resolve(&self, ctx: NodeContext<T>) -> impl Future<Output = NodeResult<T>> + Send;
}

/// Resolves several nodes of type `T` at once, for a type with `@resolver(isBatching: true)`. A batch never
/// has the same ID twice.
///
/// ```ignore
/// /// Gets all characters of a request at once.
/// struct CharacterNode {
///     characters: Arc<Characters>,
/// }
/// #[resolver]
/// #[inject(characters)]
/// impl BatchNodeResolver<Character> for CharacterNode {
///     async fn batch_resolve(&self, contexts: BatchNodeContext<Character>) -> BatchNodeResult<Character> {
///         let character = |ctx: &NodeContext<Character>| {
///             let id = ctx.id().internal_id();
///             let character = self.characters.get(id).ok_or_else(|| invalid(format!("Character not found: {id}")))?;
///             character.to_graphql(ctx, id)
///         };
///         Ok(contexts.into_iter().map(|ctx| (ctx.clone(), character(&ctx))).collect())
///     }
/// }
/// ```
pub trait BatchNodeResolver<T: BatchedNode>: Send + Sync + 'static {
    /// Gives a result for each context, with the context as its key. The order does not matter.
    ///
    /// An `Err` for a context fails that node only. An outer `Err`, a panic, a missing context or one that was
    /// not in the batch fails every node of the batch. As for [`NodeResolver`], nodes must be made with a builder.
    fn batch_resolve(&self, contexts: BatchNodeContext<T>) -> impl Future<Output = BatchNodeResult<T>> + Send;
}
