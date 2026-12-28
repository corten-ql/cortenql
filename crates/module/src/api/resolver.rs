//! What resolvers get and return, and the traits that `#[resolver]` implements for them.
use std::future::Future;
use std::sync::Arc;

use apollo_compiler::collections::IndexMap;
use cortenql_errors::throwable::{IllegalArgumentException, Throwable};
use futures_util::future::{BoxFuture, FutureExt};
use futures_util::stream::BoxStream;

use crate::api::input::Arguments;
use crate::api::object::Object;
use crate::api::reflect::{NodeObject, OutputField, Query};
use crate::api::resolver_context::{FieldContext, NodeContext, SubscriptionContext, VariablesContext};
use crate::api::variables::Variables;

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
#[diagnostic::on_unimplemented(
    message = "the resolver of `{Self}` cannot have a `FieldContext`",
    note = "a field with `@resolver(isBatching: true)` needs a `BatchFieldContext`, and a field of the subscription type a \
            `SubscriptionContext`"
)]
pub trait UnbatchedField: ResolverField {}
/// A field with `@resolver(isBatching: true)`.
#[diagnostic::on_unimplemented(
    message = "the resolver of `{Self}` cannot have a `BatchFieldContext`",
    note = "a field with `@resolver` needs `isBatching: true` in the schema for it, and a `FieldContext` without it"
)]
pub trait BatchedField: ResolverField {}
/// A field with `@resolver(isSelective: true)`, whose resolver can look at the selections.
pub trait SelectiveField: ResolverField {}
/// A field that is not a mutation, so that its resolver can require other fields.
#[diagnostic::on_unimplemented(
    message = "the resolver of the mutation `{Self}` cannot require fields, and has no object to read",
    note = "use `ctx.query` in the resolver, with the fields that it needs"
)]
pub trait HasObjectValue: ResolverField<Parent: Object> {}
/// Used by `#[resolver(object = "...")]`, to refuse it on a mutation.
#[doc(hidden)]
pub const fn can_require_fields<F: HasObjectValue>() {}
/// A field of the mutation type.
pub trait MutationField: ResolverField {}
#[diagnostic::on_unimplemented(message = "`{Self}` is not a field of the subscription type")]
/// A field of the subscription type. Its resolver gives a value for each event, and gets a [`SubscriptionContext`].
pub trait SubscriptionField: ResolverField {}

/// A type with `@resolver`.
pub trait ResolverNode: NodeObject {
    /// Whether the type has `@resolver(isSelective: true)`.
    const IS_SELECTIVE: bool;
}
/// A type whose resolver gets one ID at a time.
#[diagnostic::on_unimplemented(
    message = "the resolver of `{Self}` cannot have a `NodeContext`",
    note = "it has to be a type with `@resolver` that implements `Node`. With `isBatching: true`, it needs a \
            `BatchNodeContext`"
)]
pub trait UnbatchedNode: ResolverNode {}
/// A type with `@resolver(isBatching: true)`.
#[diagnostic::on_unimplemented(
    message = "the resolver of `{Self}` cannot have a `BatchNodeContext`",
    note = "it has to be a type with `@resolver(isBatching: true)` that implements `Node`. Without `isBatching`, it \
            needs a `NodeContext`"
)]
pub trait BatchedNode: ResolverNode {}
/// A type with `@resolver(isSelective: true)`, whose resolver can look at the selections.
pub trait SelectiveNode: ResolverNode {}

/// A variable of required selections whose value the engine takes from somewhere else: an argument of the
/// field, or a field of the required selections. Paths have dots between the names.
///
/// For variables that have to be computed, use a [`VariablesProvider`].
///
/// ```no_run
/// # include!(concat!(env!("CARGO_MANIFEST_DIR"), "/testdata/examples.rs"));
/// #[resolver(
///     object = "anonymousReviews @include(if: $anonymous) verifiedReviews",
///     variables(anonymous = argument("anonymous")),
/// )]
/// # async fn reviews(ctx: FieldContext<user::Reviews>) -> FieldResult<user::Reviews> {
/// #     ctx.object_value().await?.verified_reviews_or_throw()
/// # }
/// # fn main() {}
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
/// ```no_run
/// # include!(concat!(env!("CARGO_MANIFEST_DIR"), "/testdata/examples.rs"));
/// #[resolver(
///     query = "posts(userId: $user, status: $status)",
///     variables(user = computed("String!"), status = computed("String!")),
///     provider = dashboard_variables,
/// )]
/// async fn dashboard_posts(ctx: FieldContext<query::DashboardPosts>) -> FieldResult<query::DashboardPosts> {
///     ctx.query_value().await?.posts_or_throw()
/// }
///
/// async fn dashboard_variables(ctx: VariablesContext<QueryDashboardPostsArguments>) -> Result<Variables> {
///     let (user, status) =
///         if ctx.arguments().user_type()? == "admin" { ("admin", "all") } else { ("guest", "published") };
///     Ok(Variables::new().with("user", user.to_owned()).with("status", status.to_owned()))
/// }
/// # fn main() {}
/// ```
#[derive(Clone)]
pub struct VariablesProvider<A> {
    /// The name and type of each variable, such as `"first: Int"`.
    types: Vec<String>,
    /// The function of the module.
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
    /// Calls the function. The runtime does this once the arguments of the field are known, and fails the
    /// resolver if the result does not have exactly the declared variables.
    pub fn provide(&self, context: VariablesContext<A>) -> BoxFuture<'static, Result<Variables, Throwable>> {
        (self.provide)(context)
    }
}

/// What a resolver needs before it runs: fields of the object that has its field, and fields of the query
/// type. `A` is the type of the arguments of the field.
///
/// Made by `#[resolver(object = "...", query = "...")]`.
///
/// The engine resolves these selections first, whether or not the client selects them, and the resolver
/// reads them with `ctx.object_value()` and `ctx.query_value()`. Reading a field that is not required fails.
///
/// A fragment is a list of fields, such as `"firstname lastname"` or `"species { name }"`, or a document of
/// fragments, such as `"fragment _ on Character { ...CharacterIdentityFields }"`. If a document has several
/// fragments, the one named `Main` counts. Both forms can use the named fragments of the module. A blank
/// fragment requires nothing. An invalid one makes the build of the service fail.
///
/// ```no_run
/// # include!(concat!(env!("CARGO_MANIFEST_DIR"), "/testdata/examples.rs"));
/// #[resolver(object = "firstname lastname")]
/// async fn full_name(ctx: FieldContext<user::FullName>) -> FieldResult<user::FullName> {
///     let user = ctx.object_value().await?;
///     Ok(format!("{} {}", user.firstname_or_throw()?, user.lastname_or_throw()?))
/// }
/// # fn main() {}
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
    /// [`object_value`](crate::api::resolver_context::FieldContext::object_value).
    pub fn object(fragment: impl Into<String>) -> Self {
        Self::default().and_object(fragment)
    }
    /// Requires fields of the query type. The resolver reads them with
    /// [`query_value`](crate::api::resolver_context::FieldContext::query_value).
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

/// The result of a resolver for the subscription field `F`: a stream with a [`FieldResult`] for each event, or an error
/// if the subscription cannot start.
///
/// The first `Err` in the stream ends the subscription, after the client got it as an error. An event that only this
/// client should not see is left out with `filter`.
pub type SubscriptionResult<F> = Result<BoxStream<'static, FieldResult<F>>, Throwable>;

/// The objects whose field `F` a resolver resolves at once, for a field with `@resolver(isBatching: true)`. Each context
/// is one object, with its own arguments. [`Batch`] has methods to make the results.
pub type BatchFieldContext<F> = Vec<FieldContext<F>>;
/// The result for a [`BatchFieldContext`]: one [`FieldResult`] for each context, in the same order.
///
/// An inner `Err` fails the field of that object only. An outer `Err`, or a list with another length, fails the field of
/// every object in the batch.
pub type BatchFieldResult<F> = Result<Vec<FieldResult<F>>, Throwable>;
/// The nodes that a resolver loads at once, for a type with `@resolver(isBatching: true)`. A batch never has the same ID
/// twice. [`Batch`] has methods to make the results.
pub type BatchNodeContext<T> = Vec<NodeContext<T>>;
/// The result for a [`BatchNodeContext`]: a [`NodeResult`] for each context, with the context as its key.
///
/// An `Err` for a context fails that node only. An outer `Err`, a missing context or one that was not in the batch
/// fails every node of the batch.
pub type BatchNodeResult<T> = Result<NodeResults<T>, Throwable>;
/// The result for each node of a batch, by its context.
pub type NodeResults<T> = IndexMap<NodeContext<T>, NodeResult<T>>;

/// Makes the result of a resolver for a [`BatchFieldContext`] or a [`BatchNodeContext`].
///
/// ```no_run
/// # include!(concat!(env!("CARGO_MANIFEST_DIR"), "/testdata/examples.rs"));
/// #[resolver(object = "id")]
/// async fn post_count(
///     contexts: BatchFieldContext<author::PostCount>,
///     database: &Database,
/// ) -> BatchFieldResult<author::PostCount> {
///     let authors = contexts.object_values().await?;
///     let ids = authors.iter().map(|author| author.id_or_throw()).collect::<Result<Vec<_>>>()?;
///     let counts = database.count_posts(&ids).await?;
///     contexts.resolve_with(ids, |_, id| Ok(counts.get(&id).copied().unwrap_or(0)))
/// }
/// # fn main() {}
/// ```
pub trait Batch {
    /// The context of one item, a [`FieldContext`] or a [`NodeContext`].
    type Context;
    /// The value of one item.
    type Value;
    /// The results of all items.
    type Results;

    /// Calls `resolve` for each context, in order, and collects the results. An `Err` fails that item only.
    fn resolve_each(
        &self,
        resolve: impl FnMut(&Self::Context) -> Result<Self::Value, Throwable>,
    ) -> Result<Self::Results, Throwable>;

    /// Like [`resolve_each`](Self::resolve_each), with one of the `values` for each context, such as its key in a
    /// database. Fails if there are not as many values as contexts.
    fn resolve_with<V>(
        &self,
        values: impl IntoIterator<Item = V>,
        resolve: impl FnMut(&Self::Context, V) -> Result<Self::Value, Throwable>,
    ) -> Result<Self::Results, Throwable>;
}
impl<F: ResolverField> Batch for BatchFieldContext<F> {
    type Context = FieldContext<F>;
    type Value = F::Value;
    type Results = Vec<FieldResult<F>>;

    fn resolve_each(&self, resolve: impl FnMut(&FieldContext<F>) -> FieldResult<F>) -> BatchFieldResult<F> {
        Ok(self.iter().map(resolve).collect())
    }
    fn resolve_with<V>(
        &self,
        values: impl IntoIterator<Item = V>,
        mut resolve: impl FnMut(&FieldContext<F>, V) -> FieldResult<F>,
    ) -> BatchFieldResult<F> {
        Ok(with_values(self, values)?.map(|(context, value)| resolve(context, value)).collect())
    }
}
impl<T: ResolverNode> Batch for BatchNodeContext<T> {
    type Context = NodeContext<T>;
    type Value = T;
    type Results = NodeResults<T>;

    fn resolve_each(&self, mut resolve: impl FnMut(&NodeContext<T>) -> NodeResult<T>) -> BatchNodeResult<T> {
        Ok(self.iter().map(|context| (context.clone(), resolve(context))).collect())
    }
    fn resolve_with<V>(
        &self,
        values: impl IntoIterator<Item = V>,
        mut resolve: impl FnMut(&NodeContext<T>, V) -> NodeResult<T>,
    ) -> BatchNodeResult<T> {
        Ok(with_values(self, values)?.map(|(context, value)| (context.clone(), resolve(context, value))).collect())
    }
}

/// Each context with its value. Fails if there are not as many values as contexts.
fn with_values<C, V>(
    contexts: &[C],
    values: impl IntoIterator<Item = V>,
) -> Result<impl Iterator<Item = (&C, V)>, Throwable> {
    let values: Vec<V> = values.into_iter().collect();
    if values.len() != contexts.len() {
        let message = format!("A batch of {} needs as many values, and there are {}", contexts.len(), values.len());
        return Err(IllegalArgumentException(message).into());
    }
    Ok(contexts.iter().zip(values))
}

/// Reads what the resolver of a [`BatchFieldContext`] requires with `object = "..."`.
pub trait BatchObjectValues<F: HasObjectValue> {
    /// The [`object_value`](FieldContext::object_value) of each context, in the same order. Fails if one of them fails.
    fn object_values(&self) -> impl Future<Output = Result<Vec<F::Parent>, Throwable>> + Send;
}
impl<F: HasObjectValue> BatchObjectValues<F> for BatchFieldContext<F> {
    async fn object_values(&self) -> Result<Vec<F::Parent>, Throwable> {
        let mut values = Vec::with_capacity(self.len());
        for context in self {
            values.push(context.object_value().await?);
        }
        Ok(values)
    }
}

/// Resolves the field `F`, one object at a time. `F` is the marker of a field with `@resolver` in the
/// schema, such as `query::Greet` or `character::DisplayName`.
///
/// `#[resolver]` implements this for a function whose first parameter is a [`FieldContext`]. A resolver for a field
/// that has no `@resolver`, or that batches, does not compile. The service does not start if a field with `@resolver`
/// has no resolver.
///
/// ```no_run
/// # include!(concat!(env!("CARGO_MANIFEST_DIR"), "/testdata/examples.rs"));
/// #[resolver]
/// async fn greet(ctx: FieldContext<query::Greet>) -> FieldResult<query::Greet> {
///     Ok(Some(format!("Hello, {}!", ctx.arguments().name()?)))
/// }
///
/// #[resolver(object = "name")]
/// async fn display_name(ctx: FieldContext<character::DisplayName>) -> FieldResult<character::DisplayName> {
///     ctx.object_value().await?.name_or_throw()
/// }
/// # fn main() {}
/// ```
pub trait FieldResolver<F: UnbatchedField>: Send + Sync + 'static {
    /// What metrics, logs and errors call the resolver: the path of its type. For a function, `#[resolver]` gives the
    /// path of the function.
    fn resolver_name() -> &'static str {
        std::any::type_name::<Self>()
    }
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

/// Gives the events of the subscription field `F`.
///
/// `#[resolver]` implements this for a function whose first parameter is a [`SubscriptionContext`]. It is called once
/// for each client that subscribes, and returns a stream. Each item is the value of the field for one event, and the
/// engine then resolves what the client selected on it, as for a new request.
///
/// ```no_run
/// # include!(concat!(env!("CARGO_MANIFEST_DIR"), "/testdata/examples.rs"));
/// # use futures_util::{stream, Stream, StreamExt};
/// # struct BookNews;
/// # impl BookNews {
/// #     fn changes(&self, id: String) -> impl Stream<Item = String> + Send + use<> {
/// #         stream::iter([id])
/// #     }
/// # }
/// #[resolver]
/// async fn book_changed(
///     ctx: SubscriptionContext<subscription::BookChanged>,
///     news: &BookNews,
/// ) -> SubscriptionResult<subscription::BookChanged> {
///     let changes = news.changes(ctx.arguments().id()?);
///     Ok(changes.map(move |id| ctx.node_ref(&GlobalID::new(id))).boxed())
/// }
/// # fn main() {}
/// ```
pub trait SubscriptionResolver<F: SubscriptionField>: Send + Sync + 'static {
    /// What metrics, logs and errors call the resolver: the path of its type. For a function, `#[resolver]` gives the
    /// path of the function.
    fn resolver_name() -> &'static str {
        std::any::type_name::<Self>()
    }
    /// Starts the subscription of one client. An `Err` or a panic is the answer to the client, and nothing starts.
    ///
    /// The engine asks the stream for the next event when the client took the one before it, and drops the stream when
    /// the client leaves.
    fn subscribe(&self, ctx: SubscriptionContext<F>) -> impl Future<Output = SubscriptionResult<F>> + Send;
}

/// Resolves the field `F` of several objects at once, for a field with `@resolver(isBatching: true)`.
///
/// The engine collects the calls for the same field that start together into one batch, so that the resolver
/// can fetch what it needs with one call. `#[resolver]` implements this for a function whose first parameter is a
/// [`BatchFieldContext`].
///
/// ```no_run
/// # include!(concat!(env!("CARGO_MANIFEST_DIR"), "/testdata/examples.rs"));
/// # struct Catalog;
/// # impl Catalog {
/// #     async fn stock_of(&self, ids: &[GlobalID<Product>]) -> Result<Vec<i32>> {
/// #         Ok(vec![0; ids.len()])
/// #     }
/// # }
/// #[resolver(object = "id")]
/// async fn stock(contexts: BatchFieldContext<product::Stock>, catalog: &Catalog) -> BatchFieldResult<product::Stock> {
///     let products = contexts.object_values().await?;
///     let ids = products.iter().map(|product| product.id_or_throw()).collect::<Result<Vec<_>>>()?;
///     let stock = catalog.stock_of(&ids).await?;
///     contexts.resolve_with(stock, |_, stock| Ok(stock))
/// }
/// # fn main() {}
/// ```
pub trait BatchFieldResolver<F: BatchedField>: Send + Sync + 'static {
    /// What metrics, logs and errors call the resolver: the path of its type. For a function, `#[resolver]` gives the
    /// path of the function.
    fn resolver_name() -> &'static str {
        std::any::type_name::<Self>()
    }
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
/// `node` and `nodes` of the query type. `#[resolver]` implements this for a function whose first parameter is a
/// [`NodeContext`].
///
/// ```no_run
/// # include!(concat!(env!("CARGO_MANIFEST_DIR"), "/testdata/examples.rs"));
/// /// Called for every reference to a user.
/// #[resolver]
/// async fn user_node(ctx: NodeContext<User>, database: &Database) -> NodeResult<User> {
///     let id = ctx.id().internal_id();
///     let user = database.users.lock().unwrap().get(id).cloned();
///     let (firstname, lastname) = user.ok_or_else(|| Throwable::message(format!("User not found: {id}")))?;
///     User::builder(&ctx).id(ctx.id().clone()).firstname(firstname).lastname(lastname).build()
/// }
/// # fn main() {}
/// ```
pub trait NodeResolver<T: UnbatchedNode>: Send + Sync + 'static {
    /// What metrics, logs and errors call the resolver: the path of its type. For a function, `#[resolver]` gives the
    /// path of the function.
    fn resolver_name() -> &'static str {
        std::any::type_name::<Self>()
    }
    /// Loads the node with the ID of the context. An `Err` fails every field that refers to the node.
    ///
    /// The node must be made with a builder, and not with
    /// [`node_ref`](crate::api::resolver_context::ResolverContext::node_ref). It needs the fields that have no
    /// resolver of their own; a selective resolver can leave out those that are not selected.
    fn resolve(&self, ctx: NodeContext<T>) -> impl Future<Output = NodeResult<T>> + Send;
}

/// Resolves several nodes of type `T` at once, for a type with `@resolver(isBatching: true)`. A batch never
/// has the same ID twice. `#[resolver]` implements this for a function whose first parameter is a [`BatchNodeContext`].
///
/// ```no_run
/// # include!(concat!(env!("CARGO_MANIFEST_DIR"), "/testdata/examples.rs"));
/// /// Gets all characters of a request at once.
/// #[resolver]
/// async fn character_node(contexts: BatchNodeContext<Character>, characters: &Characters) -> BatchNodeResult<Character> {
///     contexts.resolve_each(|ctx| {
///         let id = ctx.id().internal_id();
///         let name = characters.get(id).ok_or_else(|| Throwable::message(format!("Character not found: {id}")))?;
///         Character::builder(ctx).id(ctx.id().clone()).name(name.clone()).build()
///     })
/// }
/// # fn main() {}
/// ```
pub trait BatchNodeResolver<T: BatchedNode>: Send + Sync + 'static {
    /// What metrics, logs and errors call the resolver: the path of its type. For a function, `#[resolver]` gives the
    /// path of the function.
    fn resolver_name() -> &'static str {
        std::any::type_name::<Self>()
    }
    /// Gives a result for each context, with the context as its key. The order does not matter.
    ///
    /// An `Err` for a context fails that node only. An outer `Err`, a panic, a missing context or one that was
    /// not in the batch fails every node of the batch. As for [`NodeResolver`], nodes must be made with a builder.
    fn batch_resolve(&self, contexts: BatchNodeContext<T>) -> impl Future<Output = BatchNodeResult<T>> + Send;
}
