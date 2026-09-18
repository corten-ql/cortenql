// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/TenantNameResolverTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 7
pub struct TenantNameResolverTest {
    tenant_name_resolver: TenantNameResolver,
    type_name: String,
    field_name: String,
}

impl TenantNameResolverTest {
    pub fn new() -> Self {
        Self { tenant_name_resolver: todo!("derive property at Kotlin line 8"), type_name: todo!("derive property at Kotlin line 9"), field_name: todo!("derive property at Kotlin line 10") }
    }

    pub fn set_up(&self) {
        self.tenant_name_resolver = TenantNameResolver::new();
        self.type_name = "TestType".to_owned();
        self.field_name = "TestField".to_owned();
    }

    pub fn test_resolve_method_returns_null(&self) {
        let result = self.tenant_name_resolver.resolve(self.type_name, self.field_name);
        assert_null(result);
    }
}
