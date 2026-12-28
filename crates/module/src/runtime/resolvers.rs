//! [`Resolvers`]: the resolvers of one module, and how they become what the engine loads.
use std::collections::HashSet;
use std::sync::Arc;

use crate::api::reflect::{Field, GraphQLType};
use crate::api::resolver::{
    BatchFieldResolver, BatchNodeResolver, BatchedField, BatchedNode, FieldResolver, NodeResolver, Requirements,
    ResolverField, ResolverNode, SubscriptionField, SubscriptionResolver, UnbatchedField, UnbatchedNode, Variable,
    VariableSource,
};
use cortenql_engine::api::document_parser::parse_document;
use cortenql_engine::api::field_resolver_executor::FieldResolverExecutor;
use cortenql_engine::api::node_resolver_executor::NodeResolverExecutor;
use cortenql_engine::api::resolver_metadata::ModuleMetadata;
use cortenql_engine::api::selection_set_variable::SelectionSetVariable;
use cortenql_engine::runtime::module_loading::module_resolvers::{CreateExecutor, ModuleResolvers};
use cortenql_errors::throwable::{IllegalArgumentException, Throwable};
use cortenql_graphql::parsed_selections::FragmentDefinitions;
use cortenql_graphql::selections_parser::ENTRY_POINT_FRAGMENT_NAME;
use log::info;

use crate::runtime::field_executor::{Batched, FieldExecutor, FieldInvoker, Subscribing, Unbatched};
use crate::runtime::node_executor::{NodeExecutor, NodeInvoker};

/// What executors share with the rest of their module.
#[derive(Clone)]
struct ModuleInfo {
    fragments: Arc<FragmentDefinitions>,
    metadata: ModuleMetadata,
}

/// Creates the executor of a field resolver. Fails if its required selections do not parse.
type CreateField = Arc<dyn Fn(&ModuleInfo) -> Result<Arc<dyn FieldResolverExecutor>, Throwable> + Send + Sync>;
/// Creates the executor of a node resolver.
type CreateNode = Arc<dyn Fn(&ModuleInfo) -> Arc<dyn NodeResolverExecutor> + Send + Sync>;

/// The resolvers of one module: a list of resolvers for fields and node types, and the named fragments they
/// share.
///
/// Normally made with [`resolvers!`](crate::resolvers!), which finds the resolvers that have
/// `#[resolver]`. A type that implements one of the traits in `crate::api::resolver` can also be added by
/// hand. That is for generic resolvers and for tests.
///
/// A service takes its modules through [`load_modules`].
///
/// ```no_run
/// # include!(concat!(env!("CARGO_MANIFEST_DIR"), "/testdata/examples.rs"));
/// # use cortenql_module::api::resolver::FieldResolver;
/// // With `#[resolver]` on the resolvers:
/// fn users(database: Arc<Database>) -> Result<Resolvers> {
///     resolvers!("users", Services::default().with(database))
/// }
///
/// // By hand:
/// struct Greet;
/// impl FieldResolver<query::Greet> for Greet {
///     async fn resolve(&self, ctx: FieldContext<query::Greet>) -> FieldResult<query::Greet> {
///         Ok(Some(format!("Hello, {}!", ctx.arguments().name()?)))
///     }
/// }
///
/// fn greetings() -> Resolvers {
///     Resolvers::new("greetings").with_field(Greet)
/// }
/// # fn main() {}
/// ```
#[derive(Clone)]
pub struct Resolvers {
    /// The name of the module, for logs and the attribution of errors.
    name: String,
    /// The field resolvers, by type and field name.
    fields: Vec<(String, String, CreateField)>,
    /// The node resolvers, by type name.
    nodes: Vec<(String, CreateNode)>,
    /// Documents of fragments, as they were added.
    named_fragments: Vec<String>,
}

impl Resolvers {
    /// A module without resolvers. `name` identifies the module in logs and in the attribution of errors.
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into(), fields: vec![], nodes: vec![], named_fragments: vec![] }
    }
    /// The name that the module was created with. It identifies the module in errors and in metrics.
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
    /// Can be called several times. `resolvers!` calls it for each constant with `#[fragment]`. The document is parsed by [`resolvers`](Self::resolvers).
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
            let executor = FieldExecutor::<F, I>::new(
                invoker.clone(),
                object_fragment.as_deref(),
                query_fragment.as_deref(),
                variables.clone(),
                variables_provider.clone(),
                module.fragments.clone(),
                module.metadata.clone(),
            );
            let executor = executor.map_err(|error| {
                let resolver = I::resolver_name();
                let message = format!("What the resolver {resolver} of {type_name}.{field_name} requires is not valid");
                IllegalArgumentException(format!("{message}: {}", &*error))
            })?;
            Ok(Arc::new(executor))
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
    /// Fails with an `IllegalArgumentException` if the named fragments do not parse, if something among them is not a
    /// fragment or is called `Main`, or if the module has two fragments with one name or two resolvers for one field or node type. The
    /// executors are only created when the service is built. Fragments and required selections that do not fit the schema
    /// are found then.
    pub fn resolvers(self) -> Result<ModuleResolvers, Throwable> {
        let (mut fragments, mut names) = (FragmentDefinitions::default(), HashSet::new());
        for document in &self.named_fragments {
            let error = |message: String| IllegalArgumentException(format!("Module '{}' has {message}", self.name));
            let document = parse_document(document)
                .map_err(|failure| error(format!("a named fragment with a mistake: {failure}")))?;
            for definition in &document.definitions {
                let Some(fragment) = definition.as_fragment_definition() else {
                    return Err(error(format!("something else among its named fragments: {definition}")).into());
                };
                if fragment.name == ENTRY_POINT_FRAGMENT_NAME {
                    let message =
                        "a fragment named 'Main', which is the name of the selections that use it. Give it another \
                                   name";
                    return Err(error(message.to_owned()).into());
                }
                // The second one would replace the first without a word.
                if !names.insert(fragment.name.clone()) {
                    return Err(error(format!("more than one fragment named '{}'", fragment.name)).into());
                }
            }
            fragments.extend(&FragmentDefinitions::of_document(&document));
        }
        let module = Arc::new(ModuleInfo {
            fragments: Arc::new(fragments),
            metadata: ModuleMetadata { name: Some(self.name.clone()) },
        });
        let duplicate = |what: String| {
            IllegalArgumentException(format!("Module '{}' has more than one resolver for {what}", self.name))
        };
        let mut resolvers = ModuleResolvers::new(&self.name).with_fragments(module.fragments.clone());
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
/// [`Resolvers::resolvers`].
///
/// ```no_run
/// # include!(concat!(env!("CARGO_MANIFEST_DIR"), "/testdata/examples.rs"));
/// # async fn example(schema: SchemaConfiguration, resolvers: Resolvers) -> Result<CortenQL> {
/// let builder = CortenQL::builder().with_schema_configuration(schema);
/// builder.with_modules(load_modules([resolvers])?).build().await
/// # }
/// # fn main() {}
/// ```
pub fn load_modules(modules: impl IntoIterator<Item = Resolvers>) -> Result<Vec<ModuleResolvers>, Throwable> {
    modules.into_iter().map(Resolvers::resolvers).collect()
}
