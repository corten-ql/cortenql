// Draft only. Source core/tenant/runtime/src/test/kotlin/viaduct/tenant/runtime/execution/noderesolver/FileBasedNodeResolverContractTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_bootstrap::execution_registry::ExecutionRegistryConfigFile;
use vd_shared_bootstrap::execution_registry::FieldEntryConfig;
use vd_shared_bootstrap::execution_registry::KOTLIN_API_NAME;
use vd_shared_bootstrap::execution_registry::NodeEntryConfig;
use vd_engine_api::module_config_source::ModuleConfigSource;
use vd_service_api::input_stream_source::InputStreamSource;
use vd_service_api::tenant_module_injector_factory::SharedTenantModuleInjectorFactory;
use vd_service_api::tenant_module_injector_factory::TenantModuleInjectorFactory;
use crate::guice_code_injector::GuiceCodeInjector;

// Kotlin line 16
pub struct FileBasedNodeResolverContractTest {
    pub validate_resolver_completeness: bool,
    injector: Inferred,
}

impl FileBasedNodeResolverContractTest {
    pub fn new() -> Self {
        Self { validate_resolver_completeness: false, injector: Guice::create_injector(todo!("translate ObjectLiteralExpression at Kotlin line 20")) }
    }

    pub fn tenant_module_injector_factory(&self) -> TenantModuleInjectorFactory { SharedTenantModuleInjectorFactory::new(GuiceCodeInjector::new(self.injector)) }

    pub fn grt_package_prefix(&self) -> String { GRT_PACKAGE }

    pub fn module_config_sources(&self) -> Vec<ModuleConfigSource> {
        let base = "viaduct.tenant.runtime.execution.noderesolver.KotlinNodeResolverContractTest".to_owned();
        let resolver_bases = "viaduct.tenant.runtime.execution.noderesolver.resolverbases".to_owned();
        let registry = ExecutionRegistryConfigFile::new("1".to_owned(), "viaduct/tenant/runtime/execution/noderesolver".to_owned(), KOTLIN_API_NAME, "viaduct.tenant.runtime.bootstrap.ViaductModernExecutorFactory".to_owned(), vec![NodeEntryConfig::new("NodeObj".to_owned(), false, false, "NodeObj".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 52"), todo!("translate BinaryExpression at Kotlin line 53"), todo!("translate BinaryExpression at Kotlin line 54")))], vec![FieldEntryConfig::new("Query".to_owned(), "nodeObj".to_owned(), false, false, "Query.nodeObj".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 66"), todo!("translate BinaryExpression at Kotlin line 67"), todo!("translate BinaryExpression at Kotlin line 68"), todo!("translate BinaryExpression at Kotlin line 69"), todo!("translate BinaryExpression at Kotlin line 70"), todo!("translate BinaryExpression at Kotlin line 71"))), FieldEntryConfig::new("Query".to_owned(), "nodeReference".to_owned(), false, false, "Query.nodeReference".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 81"), todo!("translate BinaryExpression at Kotlin line 82"), todo!("translate BinaryExpression at Kotlin line 83"), todo!("translate BinaryExpression at Kotlin line 84"), todo!("translate BinaryExpression at Kotlin line 85"), todo!("translate BinaryExpression at Kotlin line 86"))), FieldEntryConfig::new("Query".to_owned(), "objectWithNodeField".to_owned(), false, false, "Query.objectWithNodeField".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 96"), todo!("translate BinaryExpression at Kotlin line 97"), todo!("translate BinaryExpression at Kotlin line 98"), todo!("translate BinaryExpression at Kotlin line 99"), todo!("translate BinaryExpression at Kotlin line 100"))), FieldEntryConfig::new("Query".to_owned(), "nodeRefWithIllegalAccess".to_owned(), false, false, "Query.nodeRefWithIllegalAccess".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 110"), todo!("translate BinaryExpression at Kotlin line 111"), todo!("translate BinaryExpression at Kotlin line 112"), todo!("translate BinaryExpression at Kotlin line 113"), todo!("translate BinaryExpression at Kotlin line 114")))]);
        return vec![ModuleConfigSource::from(InputStreamSource::from_string(ExecutionRegistryConfigFile::to_json(registry), "noderesolver.json".to_owned()))];
    }
}

pub struct FileBasedNodeResolverContractTest_Companion {
    grt_package: String,
    resolver_base: String,
}

impl FileBasedNodeResolverContractTest_Companion {
    pub fn new() -> Self {
        Self { grt_package: "viaduct.tenant.runtime.execution.noderesolver".to_owned(), resolver_base: "viaduct.tenant.runtime.execution.noderesolver.KotlinNodeResolverContractTest".to_owned() }
    }

    fn resolver_class(&self, name: String) -> Class<KotlinAny> { todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 134") }
}
