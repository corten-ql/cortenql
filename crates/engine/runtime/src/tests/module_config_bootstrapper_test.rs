// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/tenantloading/ModuleConfigBootstrapperTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_bootstrap::execution_registry::ExecutionRegistryConfigFile;
use vd_shared_bootstrap::execution_registry::FieldEntryConfig;
use vd_shared_bootstrap::execution_registry::InjectionStrategy;
use vd_shared_bootstrap::execution_registry::NodeEntryConfig;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::module_config_source::ModuleConfigSource;
use vd_engine_api::executor_factory::ExecutorFactory;
use vd_engine_api::field_resolver_executor::FieldResolverExecutor;
use vd_engine_api::node_resolver_executor::NodeResolverExecutor;
use vd_service_api::code_injector::CodeInjector;
use vd_service_api::input_stream_source::InputStreamSource;
use vd_service_api::tenant_module_injector_factory::TenantModuleInjectorFactory;

// Kotlin line 22
pub struct ModuleConfigBootstrapperTest {

}

impl ModuleConfigBootstrapperTest {
    pub fn new() -> Self {
        Self {  }
    }

    fn source(&self, tenant_name: String, name: String, api_name: String, bootstrap_class: Option<Class<KotlinAny>>, injection_strategy: InjectionStrategy, executor_factory: Class<ExecutorFactory>) -> ModuleConfigSource { ModuleConfigSource::from(InputStreamSource::from_string(todo!("translate StringTemplateExpression at Kotlin line 33").trim_indent(), name)) }

    pub fn rebuilding_registries_reuses_the_captured_config_without_reopening_its_source(&self) { todo!("translate CallExpression at Kotlin line 51") }

    pub fn a_tenant_with_multiple_sources_is_bootstrapped_exactly_once(&self) { todo!("translate CallExpression at Kotlin line 74") }

    pub fn distinct_tenants_are_each_bootstrapped_once(&self) { todo!("translate CallExpression at Kotlin line 92") }

    pub fn the_tenant_bootstrap_class_is_carried_through_from_the_source_that_declares_it(&self) { todo!("translate CallExpression at Kotlin line 107") }

    pub fn two_sources_claiming_the_same_config_key_throw(&self) {
        let recording = RecordingTenantModuleInjectorFactory::new();
        let ex = todo!("translate CallExpression at Kotlin line 130");
        assert_eq!(true, todo!("translate PostfixExpression at Kotlin line 140").contains("<alpha, kotlin>".to_owned()), ex.message);
    }

    pub fn conflicting_bootstrap_classes_for_one_tenant_throw(&self) {
        let recording = RecordingTenantModuleInjectorFactory::new();
        todo!("translate CallExpression at Kotlin line 147");
    }

    pub fn mixed_manifests_for_one_tenant_receive_their_own_injector_after_service_bootstrap_completes(&self) { todo!("translate CallExpression at Kotlin line 170") }

    pub fn default_injected_manifests_load_without_a_service_factory(&self) { todo!("translate CallExpression at Kotlin line 205") }

    pub fn default_injected_manifests_skip_tenant_bootstrap_and_complete_the_configured_service_lifecycle_once(&self) { todo!("translate CallExpression at Kotlin line 213") }

    fn default_injected_source(&self, tenant_name: String) -> ModuleConfigSource { source(tenant_name, "supplemental".to_owned(), "dev.test.supplemental:dev.test.supplemental.gradle.plugin".to_owned(), InjectionStrategy::none, todo!("translate ClassLiteralExpression at Kotlin line 237").java) }
}

// Kotlin line 241
pub struct OtherTestBootstrapClass {

}

impl OtherTestBootstrapClass {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 243
pub struct TestExecutorFactory {
    pub injector: CodeInjector,
    pub registry: ExecutionRegistryConfigFile,
}

impl TestExecutorFactory {
    pub fn new(injector: CodeInjector, registry: ExecutionRegistryConfigFile) -> Self {
        Self { injector, registry }
    }

    pub fn create_field_resolver_executor(&self, config_data: FieldEntryConfig, schema: EngineSchema) -> FieldResolverExecutor { todo!("map exception to Result at Kotlin line 250") }

    pub fn create_node_resolver_executor(&self, config_data: NodeEntryConfig, schema: EngineSchema) -> NodeResolverExecutor { todo!("map exception to Result at Kotlin line 255") }
}

// Kotlin line 258
pub struct TestServiceCodeInjector {
    pub ready: bool,
}

impl TestServiceCodeInjector {
    pub fn new() -> Self {
        Self { ready: false }
    }
}

// Kotlin line 262
pub struct ServiceInjectionTestExecutorFactory {
    pub injector: CodeInjector,
    pub registry: ExecutionRegistryConfigFile,
}

impl ServiceInjectionTestExecutorFactory {
    pub fn new(injector: CodeInjector, registry: ExecutionRegistryConfigFile) -> Self {
        Self { injector, registry }
    }
}

// Kotlin line 269
pub struct DefaultInjectionTestExecutorFactory {
    pub injector: CodeInjector,
    pub registry: ExecutionRegistryConfigFile,
}

impl DefaultInjectionTestExecutorFactory {
    pub fn new(injector: CodeInjector, registry: ExecutionRegistryConfigFile) -> Self {
        Self { injector, registry }
    }
}

// Kotlin line 276
pub struct RecordingTenantModuleInjectorFactory {
    pub calls: Inferred,
}

impl RecordingTenantModuleInjectorFactory {
    pub fn new() -> Self {
        Self { calls: vec![] }
    }

    pub async fn bootstrap(&self, tenant_name: String, tenant_bootstrap_class: Option<Class<KotlinAny>>) -> CodeInjector {
        self.calls.add(todo!("translate BinaryExpression at Kotlin line 283"));
        return CodeInjector::naive;
    }
}

// Kotlin line 288
pub struct TestBootstrapClass {

}

impl TestBootstrapClass {
    pub fn new() -> Self {
        Self {  }
    }
}
