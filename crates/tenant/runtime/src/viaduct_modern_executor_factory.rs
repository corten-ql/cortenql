// Draft only. Source core/tenant/runtime/src/main/kotlin/viaduct/tenant/runtime/bootstrap/ViaductModernExecutorFactory.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::node_resolver_base::NodeResolverBase;
use vd_tenant_api::resolver_base::ResolverBase;
use vd_tenant_api::base_resolvers::BaseBatchedFieldResolver;
use vd_tenant_api::base_resolvers::BaseBatchedNodeResolver;
use vd_tenant_api::base_resolvers::BaseUnbatchedFieldResolver;
use vd_tenant_api::base_resolvers::BaseUnbatchedNodeResolver;
use vd_tenant_api::default_grt_conv_factory::DefaultGRTConvFactory;
use vd_tenant_api::reflection_loader::GRT_PACKAGE_PREFIX;
use vd_tenant_api::type_::Type;
use vd_tenant_api::node_object::NodeObject;
use vd_shared_bootstrap::execution_registry::ExecutionRegistryConfigFile;
use vd_shared_bootstrap::execution_registry::FieldEntryConfig;
use vd_shared_bootstrap::execution_registry::NodeEntryConfig;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::execution_attribution::ExecutionAttribution;
use vd_engine_api::selection_set_variable::FromArgumentVariable;
use vd_engine_api::selection_set_variable::FromObjectFieldVariable;
use vd_engine_api::selection_set_variable::FromQueryFieldVariable;
use vd_engine_api::required_selection_set::RequiredSelectionSet;
use vd_engine_api::selection_set_variable::SelectionSetVariable;
use vd_engine_api::tenant_module_metadata::TenantModuleMetadata;
use vd_engine_api::required_selection_set_support::RequiredSelectionSetSupport;
use vd_engine_api::cached_document_parser::CachedDocumentParser;
use vd_engine_api::selections_parser::SelectionsParser;
use vd_engine_api::executor_factory::ExecutorFactory;
use vd_engine_api::field_resolver_executor::FieldResolverExecutor;
use vd_engine_api::node_resolver_executor::NodeResolverExecutor;
use vd_engine_api::variable_definitions::VariableFromArgumentDefinitions;
use vd_engine_api::variable_definitions::VariableFromFieldDefinitions;
use vd_service_api::code_injector::CodeInjector;
use crate::resolver_execution_context_factory::FieldExecutionContextFactory;
use crate::resolver_execution_context_factory::NodeExecutionContextFactory;
use crate::field_batch_resolver_executor_impl::FieldBatchResolverExecutorImpl;
use crate::field_unbatched_resolver_executor_impl::FieldUnbatchedResolverExecutorImpl;
use crate::node_batch_resolver_executor_impl::NodeBatchResolverExecutorImpl;
use crate::node_unbatched_resolver_executor_impl::NodeUnbatchedResolverExecutorImpl;
use crate::variables_provider_executor::VariablesProviderExecutor;
use crate::reflection_loader_impl::ReflectionLoaderImpl;
use crate::variables_provider_info::VariablesProviderInfo;
use vd_shared_utils::logger_property::logger;

// Kotlin line 45
pub struct ViaductModernExecutorFactory {
    code_injector: CodeInjector,
    grt_package_prefix: String,
    registry: ExecutionRegistryConfigFile,
    grt_conv_factory: Inferred,
    reflection_loader: Inferred,
    required_selection_set_factory: Inferred,
    named_fragments: HashMap<String, FragmentDefinition>,
}

impl ViaductModernExecutorFactory {
    pub fn new(code_injector: CodeInjector, grt_package_prefix: String, registry: ExecutionRegistryConfigFile) -> Self {
        Self { code_injector, grt_package_prefix, registry, grt_conv_factory: DefaultGRTConvFactory, reflection_loader: todo!("translate CallExpression at Kotlin line 54"), required_selection_set_factory: RequiredSelectionSetFactory, named_fragments: todo!("derive property at Kotlin line 75") }
    }

    fn tenant_metadata_for(&self, resolver_class: Class<KotlinAny>, tenant_api_data: HashMap<String, Option<KotlinAny>>) -> Option<TenantModuleMetadata> {
        let metadata = tenant_api_data["tenantMetadata".to_owned()];
        todo!("translate CallExpression at Kotlin line 66");
        if metadata.is_empty() { return None };
        let name = metadata["name".to_owned()];
        todo!("translate CallExpression at Kotlin line 71");
        return TenantModuleMetadata::new(name);
    }

    pub fn create_field_resolver_executor(&self, config_data: FieldEntryConfig, schema: EngineSchema) -> FieldResolverExecutor {
        let api_data = config_data.tenant_api_data.to_field_api_data();
        let resolver_class = load_class(api_data.resolver_class, todo!("translate StringTemplateExpression at Kotlin line 87"));
        let provider = self.code_injector.get_provider(resolver_class);
        let attribution = ExecutionAttribution::from_resolver(api_data.resolver_class);
        let context_factory = FieldExecutionContextFactory::of(resolver_class, self.reflection_loader, config_data.type_name, config_data.field_name, api_data.has_arguments, api_data.query_type_name, api_data.return_type_name, self.grt_conv_factory, self.named_fragments);
        let selection_variables = RequiredSelectionSetSupport::build_selection_set_variables(config_data.object_selections, config_data.query_selections);
        let has_selection_configuration = config_data.object_selections != None || config_data.query_selections != None;
        let variables_provider_info = if has_selection_configuration {
            resolver_class.kotlin.variables_provider(self.code_injector);
        } else {
            None;
        };
        todo!("translate DestructuringDeclaration at Kotlin line 116");
        let argument_variables = VariableFromArgumentDefinitions::new(selection_variables.filter_is_instance().todo!("translate CallExpression at Kotlin line 125"));
        let object_field_variables = VariableFromFieldDefinitions::new(selection_variables.filter_is_instance().todo!("translate CallExpression at Kotlin line 128"));
        let query_field_variables = VariableFromFieldDefinitions::new(selection_variables.filter_is_instance().todo!("translate CallExpression at Kotlin line 131"));
        let variables_from_function_provider = todo!("translate SafeQualifiedExpression at Kotlin line 133");
        let resolver_id = todo!("translate StringTemplateExpression at Kotlin line 134");
        let tenant_metadata = tenant_metadata_for(resolver_class, config_data.tenant_api_data);
        return if config_data.is_batching {
            require_base_resolver(resolver_class, todo!("translate ClassLiteralExpression at Kotlin line 138").java, "Batch field resolver".to_owned());
            log.info("- Adding batch field resolver for '{}.{}'".to_owned(), config_data.type_name, config_data.field_name);
            FieldBatchResolverExecutorImpl::new(object_selection_set, query_selection_set, config_data.is_selective, todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 144"), resolver_id, context_factory, api_data.resolver_class, argument_variables, object_field_variables, query_field_variables, variables_from_function_provider, tenant_metadata);
        } else {
            require_base_resolver(resolver_class, todo!("translate ClassLiteralExpression at Kotlin line 155").java, "Field resolver".to_owned());
            log.info("- Adding field resolver for '{}.{}'".to_owned(), config_data.type_name, config_data.field_name);
            FieldUnbatchedResolverExecutorImpl::new(object_selection_set, query_selection_set, config_data.is_selective, todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 161"), resolver_id, context_factory, api_data.resolver_class, argument_variables, object_field_variables, query_field_variables, variables_from_function_provider, tenant_metadata);
        };
    }

    pub fn create_node_resolver_executor(&self, config_data: NodeEntryConfig, schema: EngineSchema) -> NodeResolverExecutor {
        let api_data = config_data.tenant_api_data.to_node_api_data();
        let resolver_class = load_class(api_data.resolver_class, todo!("translate StringTemplateExpression at Kotlin line 180"));
        let provider = self.code_injector.get_provider(resolver_class);
        let reflective_type = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 184");
        let context_factory = NodeExecutionContextFactory::new(self.reflection_loader, reflective_type, self.grt_conv_factory, self.named_fragments);
        let tenant_metadata = tenant_metadata_for(resolver_class, config_data.tenant_api_data);
        return if config_data.is_batching {
            require_base_resolver(resolver_class, todo!("translate ClassLiteralExpression at Kotlin line 195").java, "Batch node resolver".to_owned());
            log.info("- Adding batch node resolver for '{}'".to_owned(), config_data.type_name);
            NodeBatchResolverExecutorImpl::new(todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 198"), config_data.type_name, context_factory, api_data.resolver_class, config_data.is_selective, tenant_metadata);
        } else {
            require_base_resolver(resolver_class, todo!("translate ClassLiteralExpression at Kotlin line 206").java, "Node resolver".to_owned());
            log.info("- Adding node resolver for '{}'".to_owned(), config_data.type_name);
            NodeUnbatchedResolverExecutorImpl::new(todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 209"), config_data.type_name, context_factory, api_data.resolver_class, config_data.is_selective, tenant_metadata);
        };
    }

    fn build_selection_sets(&self, entry: FieldEntryConfig, variables_provider_info: Option<VariablesProviderInfo>, variables: Vec<SelectionSetVariable>, attribution: ExecutionAttribution, context_factory: FieldExecutionContextFactory, query_type_name: String) -> (Option<RequiredSelectionSet>, Option<RequiredSelectionSet>) {
        let object_selections = todo!("translate SafeQualifiedExpression at Kotlin line 227");
        let query_selections = todo!("translate SafeQualifiedExpression at Kotlin line 230");
        if object_selections == None && query_selections == None { return Pair::new(None, None) };
        return self.required_selection_set_factory.create_required_selection_sets(variables_provider_info, object_selections, query_selections, context_factory, variables, attribution);
    }

    fn load_class<T>(&self, fqn: String, context: String) -> Class<T> {
        todo!("translate TryExpression at Kotlin line 251");
    }

    fn require_base_resolver(&self, resolver_class: Class<KotlinAny>, base_resolver_class: Class<KotlinAny>, resolver_description: String) {
        todo!("translate CallExpression at Kotlin line 263");
    }
}

pub struct ViaductModernExecutorFactory_Companion {
    log: Inferred,
}

impl ViaductModernExecutorFactory_Companion {
    pub fn new() -> Self {
        Self { log: todo!("derive property at Kotlin line 270") }
    }
}
