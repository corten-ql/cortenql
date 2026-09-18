// Draft only. Source core/tenant/api/src/test/kotlin/viaduct/api/internal/ExceptionsForTesting.kt
use std::collections::{HashMap, HashSet};
use vd_shared_errors::exceptions::FrameworkException;
use vd_shared_errors::exceptions::TenantException;

// Kotlin line 6
pub struct ExceptionsForTesting {

}

impl ExceptionsForTesting {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn throw_framework_exception(&self, m: String) -> ! { todo!("map exception to Result at Kotlin line 9") }

    pub fn throw_tenant_exception(&self, m: String) -> ! { todo!("map exception to Result at Kotlin line 11") }
}

pub struct ExceptionsForTesting_TestTenantException {
    pub m: String,
}

impl ExceptionsForTesting_TestTenantException {
    pub fn new(m: String) -> Self {
        Self { m }
    }
}
