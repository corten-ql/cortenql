//! [`Resolvers`]: the resolvers and the access checks of one module, and how they become what the engine loads.
use std::collections::HashSet;
use std::fmt::Display;
use std::future::Future;
use std::sync::Arc;

use crate::api::access_check::{FieldCheckContext, OwnField, OwnType, TypeCheckContext};
use crate::api::reflect::{Field, GraphQLType};
use crate::api::resolver::{
    BatchFieldContext, BatchFieldResult, BatchNodeContext, BatchNodeResult, BatchedField, BatchedNode, FieldResult,
    NodeResult, Requirements, ResolverField, ResolverNode, SubscriptionField, SubscriptionResult, UnbatchedField,
    UnbatchedNode, Variable, VariableSource,
};
use crate::api::resolver_context::{FieldContext, NodeContext, SubscriptionContext};
use apollo_compiler::ast::Document;
use apollo_compiler::Name;
use cortenql_engine::api::checker_executor::CheckerExecutorFactory;
use cortenql_engine::api::document_parser::parse_document;
use cortenql_engine::api::field_resolver_executor::FieldResolverExecutor;
use cortenql_engine::api::node_resolver_executor::NodeResolverExecutor;
use cortenql_engine::api::resolver_metadata::ModuleMetadata;
use cortenql_engine::api::selection_set_variable::SelectionSetVariable;
use cortenql_engine::runtime::module_loading::module_resolvers::{CreateExecutor, ModuleResolvers};
use cortenql_errors::error::{Error, InvalidArgumentError};
use cortenql_graphql::parsed_selections::FragmentDefinitions;
use cortenql_graphql::selections_parser::ENTRY_POINT_FRAGMENT_NAME;
use futures_util::future::{ready, FutureExt};
use log::info;

use crate::runtime::field_executor::{Batched, FieldExecutor, FieldInvoker, Subscribing, Unbatched};
use crate::runtime::module_access_check::{AddedAccessCheck, CheckFunction};
use crate::runtime::node_executor::{NodeExecutor, NodeInvoker};

/// What executors share with the rest of their module.
#[derive(Clone)]
struct ModuleInfo {
    fragments: Arc<FragmentDefinitions>,
    metadata: ModuleMetadata,
}

/// Creates the executor of a field resolver. Fails if its required selections do not parse.
type CreateField = Arc<dyn Fn(&ModuleInfo) -> Result<Arc<dyn FieldResolverExecutor>, Error> + Send + Sync>;
/// Creates the executor of a node resolver.
type CreateNode = Arc<dyn Fn(&ModuleInfo) -> Arc<dyn NodeResolverExecutor> + Send + Sync>;

/// The resolvers of one module: a list of resolvers for fields and node types, the access checks of the module, and
/// the named fragments they share.
///
/// Made with [`resolvers!`](crate::resolvers!), which finds the functions that have `#[resolver]` or `#[access_check]`.
///
/// A service takes its modules through [`load_modules`].
///
/// ```no_run
/// # include!(concat!(env!("CARGO_MANIFEST_DIR"), "/testdata/examples.rs"));
/// fn users(database: Arc<Database>) -> Result<Resolvers> {
///     resolvers!("users", Services::default().with(database))
/// }
/// # fn main() {}
/// ```
#[derive(Clone)]
pub struct Resolvers {
    /// The name of the module, for logs and the attribution of errors.
    name: String,
    fields: Vec<AddedField>,
    nodes: Vec<AddedNode>,
    access_checks: Vec<AddedAccessCheck>,
    /// Documents of fragments, as they were added.
    named_fragments: Vec<String>,
}
/// The resolver of a field.
#[derive(Clone)]
struct AddedField {
    type_name: &'static str,
    field_name: &'static str,
    create: CreateField,
}
/// The resolver of a node type.
#[derive(Clone)]
struct AddedNode {
    type_name: &'static str,
    create: CreateNode,
}

impl Resolvers {
    /// A module without resolvers. `name` identifies the module in logs and in the attribution of errors.
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into(), fields: vec![], nodes: vec![], access_checks: vec![], named_fragments: vec![] }
    }
    /// The name that the module was created with. It identifies the module in errors and in metrics.
    pub fn name(&self) -> &str {
        &self.name
    }

    // `#[resolver]` calls the next five, which is why they are public. `name` is the path of the function.

    /// Adds the resolver of the field `F`.
    #[doc(hidden)]
    pub fn __field<F: UnbatchedField, R, O>(
        self,
        name: &'static str,
        requirements: Requirements<F::Arguments>,
        function: R,
    ) -> Self
    where
        R: Fn(FieldContext<F>) -> O + Send + Sync + 'static,
        O: Future<Output = FieldResult<F>> + Send + 'static,
    {
        self.add_field::<F, _>(requirements, Unbatched { name, function: Arc::new(function) })
    }
    /// Adds the resolver of the field `F`, which has `@resolver(isBatching: true)`.
    #[doc(hidden)]
    pub fn __batch_field<F: BatchedField, R, O>(
        self,
        name: &'static str,
        requirements: Requirements<F::Arguments>,
        function: R,
    ) -> Self
    where
        R: Fn(BatchFieldContext<F>) -> O + Send + Sync + 'static,
        O: Future<Output = BatchFieldResult<F>> + Send + 'static,
    {
        self.add_field::<F, _>(requirements, Batched { name, function: Arc::new(function) })
    }
    /// Adds the resolver of the subscription field `F`.
    #[doc(hidden)]
    pub fn __subscription<F: SubscriptionField, R, O>(self, name: &'static str, function: R) -> Self
    where
        R: Fn(SubscriptionContext<F>) -> O + Send + Sync + 'static,
        O: Future<Output = SubscriptionResult<F>> + Send + 'static,
    {
        self.add_field::<F, _>(Requirements::default(), Subscribing { name, function: Arc::new(function) })
    }
    /// Adds the resolver of the node type `T`.
    #[doc(hidden)]
    pub fn __node<T: UnbatchedNode, R, O>(self, name: &'static str, function: R) -> Self
    where
        R: Fn(NodeContext<T>) -> O + Send + Sync + 'static,
        O: Future<Output = NodeResult<T>> + Send + 'static,
    {
        self.add_node::<T, _>(Unbatched { name, function: Arc::new(function) })
    }
    /// Adds the resolver of the node type `T`, which has `@resolver(isBatching: true)`.
    #[doc(hidden)]
    pub fn __batch_node<T: BatchedNode, R, O>(self, name: &'static str, function: R) -> Self
    where
        R: Fn(BatchNodeContext<T>) -> O + Send + Sync + 'static,
        O: Future<Output = BatchNodeResult<T>> + Send + 'static,
    {
        self.add_node::<T, _>(Batched { name, function: Arc::new(function) })
    }

    // `#[access_check]` calls the next two. `object` is what the check requires, or blank.

    /// Adds an access check of the field `F`.
    #[doc(hidden)]
    pub fn __field_check<F: OwnField, C, O>(self, name: &'static str, object: &'static str, function: C) -> Self
    where
        C: Fn(FieldCheckContext<F>) -> O + Send + Sync + 'static,
        O: Future<Output = Result<(), Error>> + Send + 'static,
    {
        let function: CheckFunction =
            Arc::new(move |checked, arguments| match FieldCheckContext::new(checked, arguments) {
                Ok(context) => function(context).boxed(),
                Err(error) => ready(Err(error)).boxed(),
            });
        self.add_access_check(AddedAccessCheck {
            name,
            type_name: <F::Parent as GraphQLType>::NAME,
            field_name: Some(<F as Field>::NAME),
            object,
            function,
        })
    }
    /// Adds an access check of the type `T`.
    #[doc(hidden)]
    pub fn __type_check<T: OwnType, C, O>(self, name: &'static str, object: &'static str, function: C) -> Self
    where
        C: Fn(TypeCheckContext<T>) -> O + Send + Sync + 'static,
        O: Future<Output = Result<(), Error>> + Send + 'static,
    {
        let function: CheckFunction = Arc::new(move |checked, _| function(TypeCheckContext::new(checked)).boxed());
        self.add_access_check(AddedAccessCheck { name, type_name: T::NAME, field_name: None, object, function })
    }
    fn add_access_check(mut self, check: AddedAccessCheck) -> Self {
        self.access_checks.push(check);
        self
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
        let create = move |module: &ModuleInfo| -> Result<Arc<dyn FieldResolverExecutor>, Error> {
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
                let resolver = invoker.resolver_name();
                let message = format!("What the resolver {resolver} of {type_name}.{field_name} requires is not valid");
                InvalidArgumentError(format!("{message}: {}", error))
            })?;
            Ok(Arc::new(executor))
        };
        self.fields.push(AddedField { type_name, field_name, create: Arc::new(create) });
        self
    }
    /// Keeps how to create the executor of a node resolver.
    fn add_node<T: ResolverNode, I: NodeInvoker<T> + Clone>(mut self, invoker: I) -> Self {
        let create = move |module: &ModuleInfo| -> Arc<dyn NodeResolverExecutor> {
            info!("- Adding node resolver for '{}'", T::NAME);
            Arc::new(NodeExecutor::<T, I>::new(invoker.clone(), module.fragments.clone(), module.metadata.clone()))
        };
        self.nodes.push(AddedNode { type_name: T::NAME, create: Arc::new(create) });
        self
    }

    /// The resolvers as the engine takes them.
    ///
    /// Fails with an `InvalidArgumentError` if what an access check requires does not parse, if the named fragments do not,
    /// if something among them is not a fragment or is called `Main`, or if the module has two fragments with one name
    /// or two resolvers for one field or node type. The executors are only created when the service is built. Fragments
    /// and required selections that do not fit the schema are found then.
    pub fn resolvers(self) -> Result<ModuleResolvers, Error> {
        let fragments = Arc::new(self.parse_named_fragments()?);
        self.check_resolved_once()?;

        let mut access_checks: Vec<Arc<dyn CheckerExecutorFactory>> = vec![];
        for check in &self.access_checks {
            info!("- Adding access check {}", check.name);
            access_checks.push(Arc::new(check.load(&fragments)?));
        }

        let metadata = ModuleMetadata { name: Some(self.name.clone()) };
        let module = Arc::new(ModuleInfo { fragments: fragments.clone(), metadata });
        let mut resolvers = ModuleResolvers::new(&self.name).with_fragments(fragments);
        resolvers.access_checks = access_checks;
        for AddedField { type_name, field_name, create } in self.fields {
            let module = module.clone();
            let create: CreateExecutor<dyn FieldResolverExecutor> = Arc::new(move || create(&module));
            resolvers = resolvers.with_field(type_name, field_name, create);
        }
        for AddedNode { type_name, create } in self.nodes {
            let module = module.clone();
            resolvers = resolvers.with_node(type_name, Arc::new(move || Ok(create(&module))));
        }
        Ok(resolvers)
    }

    /// The fragments of all documents that were added. Fails if a document has a mistake.
    fn parse_named_fragments(&self) -> Result<FragmentDefinitions, Error> {
        let mut fragments = FragmentDefinitions::default();
        let mut names = HashSet::new();
        for text in &self.named_fragments {
            let document = parse_document(text)
                .map_err(|failure| self.mistake(format!("a named fragment with a mistake: {failure}")))?;
            self.check_fragments(&document, &mut names)?;
            fragments.extend(&FragmentDefinitions::of_document(&document));
        }
        Ok(fragments)
    }

    /// Fails if the document has something that is not a fragment, a fragment called `Main`, or a name that is already
    /// in `names`. Adds the names of the document to `names`.
    fn check_fragments(&self, document: &Document, names: &mut HashSet<Name>) -> Result<(), Error> {
        for definition in &document.definitions {
            let Some(fragment) = definition.as_fragment_definition() else {
                return Err(self.mistake(format!("something else among its named fragments: {definition}")));
            };
            if fragment.name == ENTRY_POINT_FRAGMENT_NAME {
                let message = "a fragment named 'Main', which is the name of the selections that use it. Give it \
                               another name";
                return Err(self.mistake(message));
            }
            // The second one would replace the first without a word.
            if !names.insert(fragment.name.clone()) {
                return Err(self.mistake(format!("more than one fragment named '{}'", fragment.name)));
            }
        }
        Ok(())
    }

    /// Fails if two resolvers are for the same field or for the same node type.
    fn check_resolved_once(&self) -> Result<(), Error> {
        let mut fields = HashSet::new();
        for AddedField { type_name, field_name, .. } in &self.fields {
            if !fields.insert((type_name, field_name)) {
                return Err(self.mistake(format!("more than one resolver for {type_name}.{field_name}")));
            }
        }
        let mut nodes = HashSet::new();
        for AddedNode { type_name, .. } in &self.nodes {
            if !nodes.insert(type_name) {
                return Err(self.mistake(format!("more than one resolver for {type_name}")));
            }
        }
        Ok(())
    }

    /// The error that says what is wrong with this module.
    fn mistake(&self, what: impl Display) -> Error {
        InvalidArgumentError(format!("Module '{}' has {what}", self.name)).into()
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
pub fn load_modules(modules: impl IntoIterator<Item = Resolvers>) -> Result<Vec<ModuleResolvers>, Error> {
    modules.into_iter().map(Resolvers::resolvers).collect()
}
