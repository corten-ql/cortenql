// Draft only. Source core/service/api/src/main/kotlin/viaduct/service/api/spi/TenantModuleInjectorFactory.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::stable_api::StableApi;

// Kotlin line 9
pub trait TenantModuleInjectorFactory {
    async fn bootstrap(&self, tenant_name: String, tenant_bootstrap_class: Option<Class<KotlinAny>>) -> CodeInjector;
    async fn on_bootstrap_complete(&self) {

    }
}

// Kotlin line 50
pub struct JavaTenantModuleInjectorFactory {
    executor: Executor,
}

impl JavaTenantModuleInjectorFactory {
    pub fn new(executor: Executor) -> Self {
        Self { executor }
    }

    pub async fn bootstrap(&self, tenant_name: String, tenant_bootstrap_class: Option<Class<KotlinAny>>) -> CodeInjector { todo!("translate CallExpression at Kotlin line 68") }

    pub async fn on_bootstrap_complete(&self) {
        todo!("translate CallExpression at Kotlin line 73");
    }

    pub fn bootstrap_blocking(&self, tenant_name: String, tenant_bootstrap_class: Option<Class<KotlinAny>>) -> CodeInjector { todo!("missing body at Kotlin line 78") }

    pub fn on_bootstrap_complete_blocking(&self) -> Inferred { Unit }
}

// Kotlin line 93
pub struct SharedTenantModuleInjectorFactory {
    code_injector: CodeInjector,
}

impl SharedTenantModuleInjectorFactory {
    pub fn new(code_injector: CodeInjector) -> Self {
        Self { code_injector }
    }

    pub async fn bootstrap(&self, tenant_name: String, tenant_bootstrap_class: Option<Class<KotlinAny>>) -> CodeInjector { self.code_injector }
}

// Kotlin line 110
pub struct NaiveTenantModuleInjectorFactory {

}

impl NaiveTenantModuleInjectorFactory {
    pub fn new() -> Self {
        Self {  }
    }
}
