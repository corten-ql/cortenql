// Draft only. Source core/tenant/api/src/test/kotlin/viaduct/api/ExceptionsTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_errors::exceptions::DataFailureException;
use vd_shared_errors::exceptions::FrameworkException;
use vd_shared_errors::exceptions::TenantResolverException;
use vd_shared_errors::exceptions::TenantUsageException;
use vd_shared_errors::exceptions::handle_accessor_errors;
use vd_shared_errors::exceptions::handle_framework_errors;
use vd_shared_errors::exceptions::handle_framework_errors_suspend;
use vd_shared_errors::exceptions::null_on_data_failure;

// Kotlin line 20
pub struct ExceptionsTest {

}

impl ExceptionsTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn test_handle_framework_errors_with_tenant_exception(&self) {
        let exception = TenantUsageException::new("Tenant error".to_owned());
        let thrown = todo!("translate CallExpression at Kotlin line 26");
        assert_eq!(exception, thrown);
    }

    pub fn test_handle_framework_errors_passes_through_framework_exception_unchanged(&self) {
        let exception = FrameworkException::new("Framework error".to_owned());
        let thrown = todo!("translate CallExpression at Kotlin line 37");
        assert_eq!(exception, thrown);
    }

    pub fn test_handle_framework_errors_with_other_exception(&self) {
        let exception = RuntimeException::new("Runtime error".to_owned());
        let thrown = todo!("translate CallExpression at Kotlin line 48");
        assert_eq!("Test message (java.lang.RuntimeException: Runtime error)".to_owned(), thrown.message);
        assert_eq!(exception, thrown.cause);
    }

    pub fn test_handle_framework_errors_wraps_cancellation_like_other_synchronous_failures(&self) {
        let exception = CancellationException::new("cancelled".to_owned());
        let thrown = todo!("translate CallExpression at Kotlin line 60");
        assert_eq!(exception, thrown.cause);
    }

    pub fn test_handle_accessor_errors_preserves_cancellation(&self) {
        let exception = CancellationException::new("cancelled".to_owned());
        let thrown = todo!("translate CallExpression at Kotlin line 71");
        assert_eq!(exception, thrown);
    }

    pub fn test_null_on_data_failure_catches_resolver_failures(&self) {
        assert_null(todo!("translate CallExpression at Kotlin line 82"));
    }

    pub fn test_null_on_data_failure_catches_a_wrapped_data_failure(&self) {
        assert_null(todo!("translate CallExpression at Kotlin line 91"));
    }

    pub fn test_null_on_data_failure_preserves_cancellation_through_passthrough_wrappers(&self) {
        let exception = CancellationException::new("cancelled".to_owned());
        let thrown = todo!("translate CallExpression at Kotlin line 103");
        assert_eq!(exception, thrown);
    }

    pub fn test_handle_framework_errors_suspend_with_tenant_exception(&self) {
        let exception = TenantUsageException::new("Tenant error".to_owned());
        let thrown = todo!("translate CallExpression at Kotlin line 114");
        assert_eq!(exception, thrown);
    }

    pub fn test_handle_framework_errors_suspend_passes_through_framework_exception_unchanged(&self) {
        let exception = FrameworkException::new("Framework error".to_owned());
        let thrown = todo!("translate CallExpression at Kotlin line 127");
        assert_eq!(exception, thrown);
    }

    pub fn test_handle_framework_errors_suspend_with_other_exception(&self) {
        let exception = RuntimeException::new("Runtime error".to_owned());
        let thrown = todo!("translate CallExpression at Kotlin line 140");
        assert_eq!("Test message (java.lang.RuntimeException: Runtime error)".to_owned(), thrown.message);
        assert_eq!(exception, thrown.cause);
    }
}

pub struct ExceptionsTest_TestDataFailureException {

}

impl ExceptionsTest_TestDataFailureException {
    pub fn new() -> Self {
        Self {  }
    }
}
