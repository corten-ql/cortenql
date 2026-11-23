use std::collections::BTreeMap;
use std::sync::Arc;

use apollo_compiler::collections::IndexMap;
use log::info;
use vd_engine_api::document_parser::parse_document;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::executor_factory::ExecutorFactory;
use vd_engine_api::field_resolver_executor::FieldResolverExecutor;
use vd_engine_api::module_config_source::ModuleConfigSource;
use vd_engine_api::node_resolver_executor::NodeResolverExecutor;
use vd_engine_api::resolver_metadata::TenantModuleMetadata;
use vd_engine_runtime::tenant_loading::module_config_bootstrapper::CodeRegistry;
use vd_service_api::input_stream_source::InputStreamSource;
use vd_shared_bootstrap::execution_registry::{
    ExecutionRegistryConfigFile, FieldEntryConfig, InjectionStrategy, NodeEntryConfig, ProviderVariablesAPIData,
    SelectionsBlockConfig, VariableProviderEntryConfig,
};
use vd_shared_errors::throwable::{IllegalArgumentException, Throwable};
use vd_shared_graphql::parsed_selections::FragmentDefinitions;
use vd_tenant_api::resolver::{
    BatchFieldResolver, BatchNodeResolver, BatchedField, BatchedNode, FieldResolver, NodeResolver, Requirements,
    ResolverField, ResolverNode, UnbatchedField, UnbatchedNode, Variable, VariableSource, VariablesProvider,
};
use vd_tenant_api::reflect::{Field, GraphQLType};

use crate::field_executor::{Batched, FieldExecutor, FieldInvoker, Unbatched};
use crate::node_executor::{NodeExecutor, NodeInvoker};

/// Named in the configs of the modules.
const API_NAME: &str = "rust";

/// What executors share with the rest of their module.
#[derive(Clone)]
struct ModuleInfo {
    fragments: Arc<FragmentDefinitions>,
    metadata: TenantModuleMetadata,
}

type CreateField =
    Arc<dyn Fn(&FieldEntryConfig, &ModuleInfo) -> Result<Arc<dyn FieldResolverExecutor>, Throwable> + Send + Sync>;
type CreateNode = Arc<dyn Fn(&ModuleInfo) -> Arc<dyn NodeResolverExecutor> + Send + Sync>;

/// The resolvers of one tenant.
///
/// Normally made with [`tenant_module!`](crate::tenant_module!), which finds the resolvers that have
/// `#[resolver]`. They can also be registered one by one, for example in tests. Dependencies of a
/// resolver are its fields, so no injector is needed.
///
/// ```ignore
/// TenantModule::new("starwars").with_node(CharacterResolver { database }).with_field(FilmCount)
/// ```
#[derive(Clone)]
pub struct TenantModule {
    name: String,
    fields: Vec<(FieldEntryConfig, CreateField)>,
    nodes: Vec<(NodeEntryConfig, CreateNode)>,
    named_fragments: Vec<String>,
}

impl TenantModule {
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into(), fields: vec![], nodes: vec![], named_fragments: vec![] }
    }
    pub fn with_field<F: UnbatchedField, R: FieldResolver<F>>(self, resolver: R) -> Self {
        let requirements = resolver.requires();
        self.add_field::<F, _>(requirements, Unbatched(Arc::new(resolver)))
    }
    pub fn with_batch_field<F: BatchedField, R: BatchFieldResolver<F>>(self, resolver: R) -> Self {
        let requirements = resolver.requires();
        self.add_field::<F, _>(requirements, Batched(Arc::new(resolver)))
    }
    pub fn with_node<T: UnbatchedNode, R: NodeResolver<T>>(self, resolver: R) -> Self {
        self.add_node::<T, _>(Unbatched(Arc::new(resolver)))
    }
    pub fn with_batch_node<T: BatchedNode, R: BatchNodeResolver<T>>(self, resolver: R) -> Self {
        self.add_node::<T, _>(Batched(Arc::new(resolver)))
    }
    /// Fragments that all operations and required selections of the module can use.
    pub fn with_named_fragments(mut self, document: impl Into<String>) -> Self {
        self.named_fragments.push(document.into());
        self
    }

    fn add_field<F: ResolverField, I: FieldInvoker<F> + Clone>(
        mut self,
        requirements: Requirements<F::Arguments>,
        invoker: I,
    ) -> Self {
        let Requirements { object_fragment, query_fragment, variables, variables_provider } = requirements;
        let mut config = FieldEntryConfig {
            type_name: <F::Parent as GraphQLType>::NAME.into(),
            field_name: <F as Field>::NAME.into(),
            is_batching: I::IS_BATCHING,
            is_selective: F::IS_SELECTIVE,
            attribution: I::resolver_name().into(),
            object_selections: selections_block(object_fragment),
            query_selections: selections_block(query_fragment),
            tenant_api_data: Default::default(),
        };
        // It does not matter in which block a variable is.
        if let Some(block) = config.object_selections.as_mut().or(config.query_selections.as_mut()) {
            block.variables_providers = variables.into_iter().map(variable_config).collect();
        }
        self.fields.push((config, create_field::<F, I>(invoker, variables_provider)));
        self
    }
    fn add_node<T: ResolverNode, I: NodeInvoker<T> + Clone>(mut self, invoker: I) -> Self {
        let config = NodeEntryConfig {
            type_name: T::NAME.into(),
            is_batching: I::IS_BATCHING,
            is_selective: T::IS_SELECTIVE,
            attribution: I::resolver_name().into(),
            tenant_api_data: Default::default(),
        };
        let create = move |module: &ModuleInfo| -> Arc<dyn NodeResolverExecutor> {
            Arc::new(NodeExecutor::<T, I>::new(invoker.clone(), module.fragments.clone(), module.metadata.clone()))
        };
        self.nodes.push((config, Arc::new(create)));
        self
    }

    fn executor_factory_name(&self) -> String {
        format!("{API_NAME}:{}", self.name)
    }
    fn config_source(&self) -> Result<ModuleConfigSource, Throwable> {
        let config = ExecutionRegistryConfigFile {
            tenant_name: Some(self.name.clone()),
            api_name: Some(API_NAME.into()),
            nodes: self.nodes.iter().map(|(config, _)| config.clone()).collect(),
            fields: self.fields.iter().map(|(config, _)| config.clone()).collect(),
            named_fragments: self.named_fragments.clone(),
            injection_strategy: InjectionStrategy::NONE,
            ..ExecutionRegistryConfigFile::new(self.executor_factory_name())
        };
        ModuleConfigSource::from(InputStreamSource::from_string(config.to_json(), &self.name))
    }
    fn executor_factory(&self) -> Result<ModuleExecutorFactory, Throwable> {
        let mut fragments = FragmentDefinitions::default();
        for document in &self.named_fragments {
            fragments.extend(&FragmentDefinitions::of_document(&parse_document(document)?));
        }
        let mut factory = ModuleExecutorFactory {
            fields: IndexMap::default(),
            nodes: IndexMap::default(),
            module: ModuleInfo {
                fragments: Arc::new(fragments),
                metadata: TenantModuleMetadata { name: Some(self.name.clone()) },
            },
        };
        let duplicate = |what: String| {
            IllegalArgumentException(format!("Module '{}' has more than one resolver for {what}", self.name))
        };
        for (config, create) in &self.fields {
            let key = (config.type_name.clone(), config.field_name.clone());
            if factory.fields.insert(key, create.clone()).is_some() {
                return Err(duplicate(format!("{}.{}", config.type_name, config.field_name)).into());
            }
        }
        for (config, create) in &self.nodes {
            if factory.nodes.insert(config.type_name.clone(), create.clone()).is_some() {
                return Err(duplicate(config.type_name.clone()).into());
            }
        }
        Ok(factory)
    }
}

fn create_field<F: ResolverField, I: FieldInvoker<F> + Clone>(
    invoker: I,
    variables_provider: Option<VariablesProvider<F::Arguments>>,
) -> CreateField {
    Arc::new(move |config, module| {
        Ok(Arc::new(FieldExecutor::<F, I>::new(
            invoker.clone(),
            config,
            variables_provider.clone(),
            module.fragments.clone(),
            module.metadata.clone(),
        )?))
    })
}

fn selections_block(fragment: String) -> Option<SelectionsBlockConfig> {
    let has_selections = !fragment.trim().is_empty();
    has_selections.then(|| SelectionsBlockConfig { selections: fragment, variables_providers: vec![] })
}

fn variable_config(variable: Variable) -> VariableProviderEntryConfig {
    let (type_, path) = match variable.source {
        VariableSource::Argument(path) => ("fromArgument", path),
        VariableSource::ObjectField(path) => ("fromObjectField", path),
        VariableSource::QueryField(path) => ("fromQueryField", path),
    };
    VariableProviderEntryConfig {
        // The engine finds the type of the variable itself.
        provided_variables: BTreeMap::from([(variable.name, String::new())]),
        provider_variables_api_data: ProviderVariablesAPIData { type_: type_.into(), path },
    }
}

/// Gives what the builder of the service needs: the configs of the modules, and the code that they
/// refer to.
pub fn load_modules(
    modules: impl IntoIterator<Item = TenantModule>,
) -> Result<(Vec<ModuleConfigSource>, CodeRegistry), Throwable> {
    let mut sources = vec![];
    let mut code = CodeRegistry::default();
    for module in modules {
        sources.push(module.config_source()?);
        let factory = Arc::new(module.executor_factory()?);
        code = code.with_executor_factory(module.executor_factory_name(), move |_, _| Ok(factory.clone()));
    }
    Ok((sources, code))
}

struct ModuleExecutorFactory {
    fields: IndexMap<(String, String), CreateField>,
    nodes: IndexMap<String, CreateNode>,
    module: ModuleInfo,
}
impl ExecutorFactory for ModuleExecutorFactory {
    fn create_field_resolver_executor(
        &self,
        config: &FieldEntryConfig,
        _: &EngineSchema,
    ) -> Result<Arc<dyn FieldResolverExecutor>, Throwable> {
        let key = (config.type_name.clone(), config.field_name.clone());
        let create = self.fields.get(&key).ok_or_else(|| not_registered(&format!("{}.{}", key.0, key.1)))?;
        info!("- Adding field resolver for '{}.{}'", key.0, key.1);
        create(config, &self.module)
    }
    fn create_node_resolver_executor(
        &self,
        config: &NodeEntryConfig,
        _: &EngineSchema,
    ) -> Result<Arc<dyn NodeResolverExecutor>, Throwable> {
        let create = self.nodes.get(&config.type_name).ok_or_else(|| not_registered(&config.type_name))?;
        info!("- Adding node resolver for '{}'", config.type_name);
        Ok(create(&self.module))
    }
}

fn not_registered(what: &str) -> Throwable {
    IllegalArgumentException(format!("No resolver is registered for {what}")).into()
}
