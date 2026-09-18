// Draft only. Source core/tenant/runtime/src/main/kotlin/viaduct/tenant/runtime/bootstrap/GuiceCodeInjector.kt
use std::collections::{HashMap, HashSet};
use vd_service_api::code_injector::CodeInjector;

// Kotlin line 7
pub struct GuiceCodeInjector {
    pub injector: Injector,
}

impl GuiceCodeInjector {
    pub fn new(injector: Injector) -> Self {
        Self { injector }
    }

    pub fn get_provider<T>(&self, clazz: Class<T>) -> Provider<T> { self.injector.get_provider(clazz) }
}
