// Draft only. Source core/tenant/runtime/src/test/kotlin/viaduct/tenant/runtime/execution/ViaductTenantNameResolverExceptionsTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_errors::exceptions::TenantResolverException;

// Kotlin line 7
pub struct ViaductTenantNameResolverExceptionsTest {

}

impl ViaductTenantNameResolverExceptionsTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn test_resolvers_call_chain(&self) {
        let exception = TenantResolverException::new(RuntimeException::new("foo".to_owned()), "Pet.name".to_owned());
        assert_eq!("Pet.name".to_owned(), exception.resolvers_call_chain);
        let outer_exception = TenantResolverException::new(exception, "Person.pet".to_owned());
        assert_eq!("Person.pet > Pet.name".to_owned(), outer_exception.resolvers_call_chain);
    }
}
