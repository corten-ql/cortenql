//! What resolvers get.
use std::fmt;
use std::hash::{Hash, Hasher};
use std::ops::Deref;
use std::sync::Arc;

use viaduct_engine::api::caller::Caller;
use viaduct_engine::api::document_parser::parse_document;
use viaduct_engine::api::engine_execution_context::EngineExecutionContext;
use viaduct_engine::api::engine_selection_set::EngineSelectionSet;
use viaduct_engine::api::field_resolver_executor::{FieldSelector, SyncValueGetter};
use viaduct_engine::api::node_resolver_executor::NodeSelector;
use viaduct_engine::api::options::ResolveSelectionSetOptions;
use viaduct_engine::api::resolver_metadata::ResolverType;
use viaduct_engine::api::JsonMap;
use viaduct_errors::exceptions::{handle_framework_errors, handle_framework_errors_suspend};
use viaduct_errors::throwable::Throwable;
use viaduct_graphql::parsed_selections::FragmentDefinitions;
use viaduct_graphql::selections_parser_utils::parse_operation_selections;

use crate::context::Context;
use crate::global_id::GlobalID;
use crate::input::Arguments;
use crate::object::{to_object, EngineObjectRef, Object};
use crate::output_value::usage_error;
use crate::reflect::{CompositeField, GraphQLType, Mutation, NodeObject, Query, RootObjectField};
use crate::resolver::{HasObjectValue, MutationField, ResolverField, SelectiveField, SelectiveNode};
use crate::selection_set::SelectionSet;
use crate::variables::Variables;

/// What all resolvers can do. Dereferences to the [`Context`] that builders need.
#[derive(Clone)]
pub struct ResolverContext(Arc<ResolverInner>);

struct ResolverInner {
    context: Context,
    engine: Arc<dyn EngineExecutionContext>,
    /// The named fragments of the module, which operations can use.
    fragments: Arc<FragmentDefinitions>,
}

impl Deref for ResolverContext {
    type Target = Context;
    fn deref(&self) -> &Context {
        &self.0.context
    }
}

impl ResolverContext {
    pub fn new(engine: Arc<dyn EngineExecutionContext>, fragments: Arc<FragmentDefinitions>) -> Self {
        let context = Context::from_engine(&*engine);
        Self(Arc::new(ResolverInner { context, engine, fragments }))
    }

    /// Runs a query within the same request. `operation` is a document with one query and any
    /// fragments, such as `query { viewer { name } }`.
    pub async fn query<Q: Query>(&self, operation: &str, variables: Variables) -> Result<Q, Throwable> {
        self.execute("query", operation, variables, ResolveSelectionSetOptions::default()).await
    }

    async fn execute<T: Object>(
        &self,
        name: &str,
        operation: &str,
        variables: Variables,
        options: ResolveSelectionSetOptions,
    ) -> Result<T, Throwable> {
        let selections =
            handle_framework_errors("selectionsForOperation", || self.selections(T::NAME, operation, variables))?;
        handle_framework_errors_suspend(name, async {
            let data = self.0.engine.resolve_selection_set(&selections, options).await?;
            to_object(self, EngineObjectRef::Data(data))
        })
        .await
    }

    fn selections(
        &self,
        type_name: &str,
        operation: &str,
        variables: Variables,
    ) -> Result<Arc<dyn EngineSelectionSet>, Throwable> {
        let selections = parse_operation_selections(type_name, operation, &self.0.fragments, parse_document)?;
        let usages = selections.find_defer_usages();
        if !usages.is_empty() {
            let usages: Vec<_> = usages.iter().map(|usage| usage.to_string()).collect();
            return Err(usage_error(format!(
                "@defer is not allowed in ctx.query or ctx.mutation operations. \
                 These operations must resolve synchronously. Found: {}",
                usages.join(", ")
            )));
        }
        self.0.engine.engine_selection_set_factory().from_parsed(selections, variables.into_data(self)?)
    }

    /// A node that the engine resolves when it is returned from a field resolver. Only its ID can be
    /// read.
    pub fn node_ref<T: NodeObject>(&self, id: &GlobalID<T>) -> Result<T, Throwable> {
        handle_framework_errors(&format!("nodeRef({})", id.type_name()), || {
            let object_type = self.object_type(id.type_name())?;
            let node = self.0.engine.create_node_reference(&self.serialize_global_id(id), &object_type);
            to_object(self, EngineObjectRef::Node(node))
        })
    }

    /// The value of a field of the query type, which the engine resolves if it is needed. For example
    /// `ctx.root_field_ref(query::Viewer, NoArguments)`. Nothing of it can be read.
    pub fn root_field_ref<F: RootObjectField>(&self, _field: F, arguments: F::Arguments) -> Result<F::Type, Throwable> {
        let type_name = <F::Type as GraphQLType>::NAME;
        handle_framework_errors(&format!("rootFieldRef({type_name})"), || {
            let object_type = self.object_type(type_name)?;
            let path = F::PATH.iter().map(|name| name.to_string()).collect();
            let field = self.0.engine.create_root_field_reference(path, &object_type, arguments.to_data());
            to_object(self, EngineObjectRef::RootField(field))
        })
    }
}

/// What the resolver of the field `F` gets.
pub struct FieldContext<F: ResolverField>(Arc<FieldInner<F>>);

struct FieldInner<F: ResolverField> {
    resolver: ResolverContext,
    arguments: F::Arguments,
    selections: Option<Arc<dyn EngineSelectionSet>>,
    object_value: SyncValueGetter,
    query_value: SyncValueGetter,
}

impl<F: ResolverField> Clone for FieldContext<F> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}
impl<F: ResolverField> Deref for FieldContext<F> {
    type Target = ResolverContext;
    fn deref(&self) -> &ResolverContext {
        &self.0.resolver
    }
}

impl<F: ResolverField> FieldContext<F> {
    /// Called by the tenant runtime.
    pub fn new(resolver: ResolverContext, selector: &FieldSelector) -> Result<Self, Throwable> {
        let arguments = F::Arguments::from_data(&resolver, &selector.arguments)?;
        Ok(Self(Arc::new(FieldInner {
            arguments,
            resolver,
            selections: selector.selections.clone(),
            object_value: selector.sync_object_value_getter.clone(),
            query_value: selector.sync_query_value_getter.clone(),
        })))
    }
    pub fn arguments(&self) -> &F::Arguments {
        &self.0.arguments
    }
    /// The resolver that needs the value of this field, if it is not the client. Do not use this for
    /// authorization, since the engine can give the same value to other callers.
    pub fn caller(&self) -> Option<&Caller> {
        self.0.resolver.0.engine.field_scope().caller.as_ref()
    }
}

impl<F: HasObjectValue> FieldContext<F> {
    /// The object that has the field, with the fields that the resolver requires. Waits for them.
    pub async fn object_value(&self) -> Result<F::Parent, Throwable> {
        self.value("getObjectValue", &self.0.object_value).await
    }
    /// The query type, with the fields that the resolver requires. Waits for them.
    pub async fn query_value(&self) -> Result<F::Query, Throwable> {
        self.value("getQueryValue", &self.0.query_value).await
    }
    async fn value<T: Object>(&self, name: &str, getter: &SyncValueGetter) -> Result<T, Throwable> {
        handle_framework_errors_suspend(name, async { to_object(self, EngineObjectRef::Data(getter().await?)) }).await
    }
}

impl<F: MutationField> FieldContext<F> {
    /// Runs a mutation within the same request. `operation` is a document with one mutation.
    pub async fn mutation<M: Mutation>(&self, operation: &str, variables: Variables) -> Result<M, Throwable> {
        self.execute("mutation", operation, variables, ResolveSelectionSetOptions::mutation()).await
    }
}

impl<F: SelectiveField + CompositeField> FieldContext<F> {
    /// What is selected on the field. If the service enables `MatSettings`, the resolver runs again for
    /// other selections. Otherwise it runs once, for all selections on the same object.
    pub fn selections(&self) -> SelectionSet<F::Type> {
        SelectionSet::of(self.0.selections.iter().cloned().collect())
    }
    /// The part of the selections that this resolver must provide. Leaves out fields and nodes that
    /// have their own resolver.
    pub fn owned_selections(&self) -> Result<SelectionSet<F::Type>, Throwable> {
        owned(self, self.0.selections.as_ref(), ResolverType::Field)
    }
}

fn owned<T>(
    context: &ResolverContext,
    selections: Option<&Arc<dyn EngineSelectionSet>>,
    resolver_type: ResolverType,
) -> Result<SelectionSet<T>, Throwable> {
    let project = |selections| context.0.engine.project_owned_selections(selections, resolver_type);
    Ok(SelectionSet::of(selections.map(project).transpose()?.into_iter().collect()))
}

/// What the resolver of the node type `T` gets. Equal only to its own clones, so that it can be a
/// key for the results of a batch.
pub struct NodeContext<T>(Arc<NodeInner<T>>);

struct NodeInner<T> {
    resolver: ResolverContext,
    id: GlobalID<T>,
    selections: Arc<dyn EngineSelectionSet>,
}

impl<T> Clone for NodeContext<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}
impl<T> Deref for NodeContext<T> {
    type Target = ResolverContext;
    fn deref(&self) -> &ResolverContext {
        &self.0.resolver
    }
}
impl<T> PartialEq for NodeContext<T> {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}
impl<T> Eq for NodeContext<T> {}
impl<T> Hash for NodeContext<T> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        Arc::as_ptr(&self.0).hash(state);
    }
}
impl<T> fmt::Debug for NodeContext<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "NodeContext({:?})", self.0.id)
    }
}

impl<T: NodeObject> NodeContext<T> {
    /// Called by the tenant runtime.
    pub fn new(resolver: ResolverContext, selector: &NodeSelector) -> Result<Self, Throwable> {
        let id = resolver.deserialize_global_id(&selector.id)?;
        Ok(Self(Arc::new(NodeInner { resolver, id, selections: selector.selections.clone() })))
    }
    pub fn id(&self) -> &GlobalID<T> {
        &self.0.id
    }
}
/// For types with `@resolver(isSelective: true)`.
impl<T: SelectiveNode> NodeContext<T> {
    /// What is selected on the node. Its resolver runs again for other selections.
    pub fn selections(&self) -> SelectionSet<T> {
        SelectionSet::of(vec![self.0.selections.clone()])
    }
    /// The part of the selections that this resolver must provide. Leaves out fields and nodes that
    /// have their own resolver.
    pub fn owned_selections(&self) -> Result<SelectionSet<T>, Throwable> {
        owned(self, Some(&self.0.selections), ResolverType::Node)
    }
}

/// What a variables provider gets.
pub struct VariablesContext<A> {
    context: Context,
    arguments: A,
}
impl<A: Arguments> VariablesContext<A> {
    /// Called by the tenant runtime.
    pub fn new(context: Context, arguments: &JsonMap) -> Result<Self, Throwable> {
        let arguments = A::from_data(&context, arguments)?;
        Ok(Self { context, arguments })
    }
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
