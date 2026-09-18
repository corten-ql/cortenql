// Draft only. Source core/engine/api/src/main/kotlin/viaduct/engine/api/instrumentation/ViaductTenantNameContext.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 6
pub struct ViaductTenantNameContext {
    pub tenant_name: Option<String>,
}

impl ViaductTenantNameContext {
    pub fn new(tenant_name: Option<String>) -> Self {
        Self { tenant_name }
    }
}

pub struct ViaductTenantNameContext_Companion {
    current_context: ThreadLocal<ViaductTenantNameContext>,
}

impl ViaductTenantNameContext_Companion {
    pub fn new() -> Self {
        Self { current_context: ThreadLocal::todo!("translate CallExpression at Kotlin line 20") }
    }

    pub fn get_current(&self) -> Option<ViaductTenantNameContext> {
        return self.current_context.get();
    }

    pub fn as_coroutine_context(&self, new_value: ViaductTenantNameContext) -> Element {
        return self.current_context.as_context_element(new_value);
    }
}
