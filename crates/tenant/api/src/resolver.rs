//! The traits that tenants implement to resolve fields and nodes.
use std::future::Future;
use std::sync::Arc;

use apollo_compiler::collections::IndexMap;
use futures_util::future::{BoxFuture, FutureExt};
use vd_shared_errors::throwable::Throwable;

use crate::input::Arguments;
use crate::object::Object;
use crate::reflect::{NodeObject, OutputField, Query};
use crate::resolver_context::{FieldContext, NodeContext, VariablesContext};
use crate::variables::Variables;

/// A field with `@resolver`.
pub trait ResolverField: OutputField {
    /// The query type of the schema.
    type Query: Query;
    type Arguments: Arguments;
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
    const IS_SELECTIVE: bool;
}
/// A type whose resolver gets one ID at a time.
pub trait UnbatchedNode: ResolverNode {}
/// A type with `@resolver(isBatching: true)`.
pub trait BatchedNode: ResolverNode {}
/// A type with `@resolver(isSelective: true)`, whose resolver can look at the selections.
pub trait SelectiveNode: ResolverNode {}

/// Where the value of a variable in required selections comes from. Paths have dots between the
/// names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Variable {
    pub name: String,
    pub source: VariableSource,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VariableSource {
    /// A field within the required selections on the object.
    ObjectField(String),
    /// A field within the required selections on the query type.
    QueryField(String),
    Argument(String),
}
impl Variable {
    pub fn from_object_field(name: impl Into<String>, path: impl Into<String>) -> Self {
        Self { name: name.into(), source: VariableSource::ObjectField(path.into()) }
    }
    pub fn from_query_field(name: impl Into<String>, path: impl Into<String>) -> Self {
        Self { name: name.into(), source: VariableSource::QueryField(path.into()) }
    }
    pub fn from_argument(name: impl Into<String>, path: impl Into<String>) -> Self {
        Self { name: name.into(), source: VariableSource::Argument(path.into()) }
    }
}

/// Computes the variables of required selections from the arguments of the field.
#[derive(Clone)]
pub struct VariablesProvider<A> {
    types: Vec<String>,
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
    pub fn types(&self) -> &[String] {
        &self.types
    }
    pub fn provide(&self, context: VariablesContext<A>) -> BoxFuture<'static, Result<Variables, Throwable>> {
        (self.provide)(context)
    }
}

/// What a resolver needs before it runs.
pub struct Requirements<A> {
    /// Selections on the object, either a list of fields or a document of fragments.
    pub object_fragment: String,
    /// Selections on the query type.
    pub query_fragment: String,
    pub variables: Vec<Variable>,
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
    /// Fields that the resolver reads with
    /// [`object_value`](crate::resolver_context::FieldContext::object_value).
    pub fn object(fragment: impl Into<String>) -> Self {
        Self::default().and_object(fragment)
    }
    /// Fields that the resolver reads with
    /// [`query_value`](crate::resolver_context::FieldContext::query_value).
    pub fn query(fragment: impl Into<String>) -> Self {
        Self::default().and_query(fragment)
    }
    pub fn and_object(mut self, fragment: impl Into<String>) -> Self {
        self.object_fragment = fragment.into();
        self
    }
    pub fn and_query(mut self, fragment: impl Into<String>) -> Self {
        self.query_fragment = fragment.into();
        self
    }
    pub fn with_variable(mut self, variable: Variable) -> Self {
        self.variables.push(variable);
        self
    }
    pub fn with_variables_provider(mut self, provider: VariablesProvider<A>) -> Self {
        self.variables_provider = Some(provider);
        self
    }
}

/// Resolves the field `F`.
///
/// ```ignore
/// struct FilmCount;
/// impl FieldResolver<character::FilmCount> for FilmCount {
///     fn requires(&self) -> Requirements<NoArguments> {
///         Requirements::object("films { id }")
///     }
///     async fn resolve(&self, ctx: FieldContext<character::FilmCount>) -> Result<Option<i32>> {
///         Ok(ctx.object_value().await?.films()?.map(|films| films.len() as i32))
///     }
/// }
/// ```
pub trait FieldResolver<F: UnbatchedField>: Send + Sync + 'static {
    fn requires(&self) -> Requirements<F::Arguments> {
        Requirements::default()
    }
    fn resolve(&self, ctx: FieldContext<F>) -> impl Future<Output = Result<F::Value, Throwable>> + Send;
}

/// Resolves the field `F` of several objects at once.
pub trait BatchFieldResolver<F: BatchedField>: Send + Sync + 'static {
    fn requires(&self) -> Requirements<F::Arguments> {
        Requirements::default()
    }
    /// Gives one result for each context, in the same order.
    #[allow(clippy::type_complexity)]
    fn batch_resolve(
        &self,
        contexts: Vec<FieldContext<F>>,
    ) -> impl Future<Output = Result<Vec<Result<F::Value, Throwable>>, Throwable>> + Send;
}

/// Resolves nodes of type `T` by their ID.
pub trait NodeResolver<T: UnbatchedNode>: Send + Sync + 'static {
    /// The node must be made with a builder, and not with
    /// [`node_ref`](crate::resolver_context::ResolverContext::node_ref).
    fn resolve(&self, ctx: NodeContext<T>) -> impl Future<Output = Result<T, Throwable>> + Send;
}

/// The result for each node of a batch.
pub type NodeResults<T> = IndexMap<NodeContext<T>, Result<T, Throwable>>;

/// Resolves several nodes of type `T` at once. A batch never has the same ID twice.
pub trait BatchNodeResolver<T: BatchedNode>: Send + Sync + 'static {
    /// Gives a result for each context.
    fn batch_resolve(
        &self,
        contexts: Vec<NodeContext<T>>,
    ) -> impl Future<Output = Result<NodeResults<T>, Throwable>> + Send;
}
