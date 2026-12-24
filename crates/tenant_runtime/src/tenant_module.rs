//! [`TenantModule`]: the resolvers of one tenant, and how they become what the engine loads.
use std::collections::HashSet;
use std::sync::Arc;

use cortenql_engine::api::document_parser::parse_document;
use cortenql_engine::api::field_resolver_executor::FieldResolverExecutor;
use cortenql_engine::api::node_resolver_executor::NodeResolverExecutor;
use cortenql_engine::api::resolver_metadata::TenantModuleMetadata;
use cortenql_engine::api::selection_set_variable::SelectionSetVariable;
use cortenql_engine::runtime::tenant_loading::module_resolvers::{CreateExecutor, ModuleResolvers};
use cortenql_errors::throwable::{IllegalArgumentException, Throwable};
use cortenql_graphql::parsed_selections::FragmentDefinitions;
use cortenql_tenant_api::reflect::{Field, GraphQLType};
use cortenql_tenant_api::resolver::{
    BatchFieldResolver, BatchNodeResolver, BatchedField, BatchedNode, FieldResolver, NodeResolver, Requirements,
    ResolverField, ResolverNode, SubscriptionField, SubscriptionResolver, UnbatchedField, UnbatchedNode, Variable,
    VariableSource,
};
use log::info;

use crate::field_executor::{Batched, FieldExecutor, FieldInvoker, Subscribing, Unbatched};
use crate::node_executor::{NodeExecutor, NodeInvoker};

/// What executors share with the rest of their module.
#[derive(Clone)]
struct ModuleInfo {
    fragments: Arc<FragmentDefinitions>,
    metadata: TenantModuleMetadata,
}

/// Creates the executor of a field resolver. Fails if its required selections do not parse.
type CreateField = Arc<dyn Fn(&ModuleInfo) -> Result<Arc<dyn FieldResolverExecutor>, Throwable> + Send + Sync>;
/// Creates the executor of a node resolver.
type CreateNode = Arc<dyn Fn(&ModuleInfo) -> Arc<dyn NodeResolverExecutor> + Send + Sync>;

/// The resolvers of one tenant: a list of resolvers for fields and node types, and the named fragments they
/// share.
///
/// Normally made with [`tenant_module!`](crate::tenant_module!), which finds the resolvers that have
/// `#[resolver]`. A type that implements one of the traits in `cortenql_tenant_api::resolver` can also be added by
/// hand. That is for generic resolvers and for tests.
///
/// A service takes its modules through [`load_modules`].
///
/// ```ignore
/// // With `#[resolver]` on the resolvers:
/// pub fn module(catalog: Arc<Catalog>) -> Result<TenantModule> {
///     tenant_module!("products", Services::default().with(catalog))
/// }
///
/// // By hand:
/// TenantModule::new("starwars").with_node(CharacterResolver { database }).with_field(FilmCount)
/// ```
#[derive(Clone)]
pub struct TenantModule {
    /// The name of the tenant, for logs and the attribution of errors.
    name: String,
    /// The field resolvers, by type and field name.
    fields: Vec<(String, String, CreateField)>,
    /// The node resolvers, by type name.
    nodes: Vec<(String, CreateNode)>,
    /// Documents of fragments, as they were added.
    named_fragments: Vec<String>,
}

impl TenantModule {
    /// A module without resolvers. `name` identifies the tenant in logs and in the attribution of errors.
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into(), fields: vec![], nodes: vec![], named_fragments: vec![] }
    }
    /// The name that the module was created with. It identifies the tenant in errors and in metrics.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Adds the resolver of the field `F`. Calls its `requires()` now.
    pub fn with_field<F: UnbatchedField, R: FieldResolver<F>>(self, resolver: R) -> Self {
        let requirements = resolver.requires();
        self.add_field::<F, _>(requirements, Unbatched(Arc::new(resolver)))
    }
    /// Adds the resolver of the field `F`, which has `@resolver(isBatching: true)`. Calls its `requires()` now.
    pub fn with_batch_field<F: BatchedField, R: BatchFieldResolver<F>>(self, resolver: R) -> Self {
        let requirements = resolver.requires();
        self.add_field::<F, _>(requirements, Batched(Arc::new(resolver)))
    }
    /// Adds the resolver of the subscription field `F`.
    pub fn with_subscription<F: SubscriptionField, R: SubscriptionResolver<F>>(self, resolver: R) -> Self {
        self.add_field::<F, _>(Requirements::default(), Subscribing(Arc::new(resolver)))
    }
    /// Adds the resolver of the node type `T`.
    pub fn with_node<T: UnbatchedNode, R: NodeResolver<T>>(self, resolver: R) -> Self {
        self.add_node::<T, _>(Unbatched(Arc::new(resolver)))
    }
    /// Adds the resolver of the node type `T`, which has `@resolver(isBatching: true)`.
    pub fn with_batch_node<T: BatchedNode, R: BatchNodeResolver<T>>(self, resolver: R) -> Self {
        self.add_node::<T, _>(Batched(Arc::new(resolver)))
    }
    /// Adds a document of fragments that all operations and required selections of the module can use by name.
    /// Can be called several times. `tenant_module!` calls it for each constant with `#[fragment]`. The document is parsed by [`resolvers`](Self::resolvers).
    pub fn with_named_fragments(mut self, document: impl Into<String>) -> Self {
        self.named_fragments.push(document.into());
        self
    }

    /// Keeps how to create the executor of a field resolver. Blank fragments count as missing, and without any
    /// selections the variables are dropped.
    fn add_field<F: ResolverField, I: FieldInvoker<F> + Clone>(
        mut self,
        requirements: Requirements<F::Arguments>,
        invoker: I,
    ) -> Self {
        let Requirements { object_fragment, query_fragment, variables, variables_provider } = requirements;
        let (type_name, field_name) = (<F::Parent as GraphQLType>::NAME, <F as Field>::NAME);
        let object_fragment = non_blank(object_fragment);
        let query_fragment = non_blank(query_fragment);
        // Without any selections there is nothing that could use variables.
        let has_selections = object_fragment.is_some() || query_fragment.is_some();
        let variables: Vec<_> = variables.into_iter().filter(|_| has_selections).map(selection_set_variable).collect();
        let create = move |module: &ModuleInfo| -> Result<Arc<dyn FieldResolverExecutor>, Throwable> {
            info!("- Adding field resolver for '{type_name}.{field_name}'");
            Ok(Arc::new(FieldExecutor::<F, I>::new(
                invoker.clone(),
                object_fragment.as_deref(),
                query_fragment.as_deref(),
                variables.clone(),
                variables_provider.clone(),
                module.fragments.clone(),
                module.metadata.clone(),
            )?))
        };
        self.fields.push((type_name.into(), field_name.into(), Arc::new(create)));
        self
    }
    /// Keeps how to create the executor of a node resolver.
    fn add_node<T: ResolverNode, I: NodeInvoker<T> + Clone>(mut self, invoker: I) -> Self {
        let create = move |module: &ModuleInfo| -> Arc<dyn NodeResolverExecutor> {
            info!("- Adding node resolver for '{}'", T::NAME);
            Arc::new(NodeExecutor::<T, I>::new(invoker.clone(), module.fragments.clone(), module.metadata.clone()))
        };
        self.nodes.push((T::NAME.into(), Arc::new(create)));
        self
    }

    /// The resolvers as the engine takes them.
    ///
    /// Fails if the named fragments do not parse, or with an `IllegalArgumentException` if the module has more
    /// than one resolver for a field or a node type, or two documents with a fragment of the same name. The executors are only created when the service is built,
    /// and invalid required selections are found then.
    pub fn resolvers(self) -> Result<ModuleResolvers, Throwable> {
        let mut fragments = FragmentDefinitions::default();
        for document in &self.named_fragments {
            let added = FragmentDefinitions::of_document(&parse_document(document)?);
            // The second one would replace the first without a word.
            if let Some(name) = added.names().find(|name| fragments.get(name).is_some()) {
                let message = format!("Module '{}' has more than one fragment named '{name}'", self.name);
                return Err(IllegalArgumentException(message).into());
            }
            fragments.extend(&added);
        }
        let module = Arc::new(ModuleInfo {
            fragments: Arc::new(fragments),
            metadata: TenantModuleMetadata { name: Some(self.name.clone()) },
        });
        let duplicate = |what: String| {
            IllegalArgumentException(format!("Module '{}' has more than one resolver for {what}", self.name))
        };
        let mut resolvers = ModuleResolvers::new(&self.name);
        let mut seen = HashSet::new();
        for (type_name, field_name, create) in self.fields {
            if !seen.insert(format!("{type_name}.{field_name}")) {
                return Err(duplicate(format!("{type_name}.{field_name}")).into());
            }
            let module = module.clone();
            let create: CreateExecutor<dyn FieldResolverExecutor> = Arc::new(move || create(&module));
            resolvers = resolvers.with_field(type_name, field_name, create);
        }
        for (type_name, create) in self.nodes {
            if !seen.insert(type_name.clone()) {
                return Err(duplicate(type_name).into());
            }
            let module = module.clone();
            resolvers = resolvers.with_node(type_name, Arc::new(move || Ok(create(&module))));
        }
        Ok(resolvers)
    }
}

/// The fragment, or `None` if it has only whitespace.
fn non_blank(fragment: String) -> Option<String> {
    (!fragment.trim().is_empty()).then_some(fragment)
}

/// The variable in the form of the engine.
fn selection_set_variable(variable: Variable) -> SelectionSetVariable {
    match variable.source {
        VariableSource::Argument(path) => SelectionSetVariable::from_argument(variable.name, path),
        VariableSource::ObjectField(path) => SelectionSetVariable::from_object_field(variable.name, path),
        VariableSource::QueryField(path) => SelectionSetVariable::from_query_field(variable.name, path),
    }
}

/// The resolvers of these modules, for `Builder::with_modules` of the service. Fails with the first error of
/// [`TenantModule::resolvers`].
///
/// ```ignore
/// let builder = CortenQL::builder().with_schema_configuration(schema);
/// builder.with_modules(load_modules([resolvers::module()?])?).build().await
/// ```
pub fn load_modules(modules: impl IntoIterator<Item = TenantModule>) -> Result<Vec<ModuleResolvers>, Throwable> {
    modules.into_iter().map(TenantModule::resolvers).collect()
}
