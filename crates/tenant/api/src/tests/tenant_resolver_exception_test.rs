// Draft only. Source core/tenant/api/src/test/kotlin/viaduct/api/TenantResolverExceptionTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_errors::exceptions::FrameworkException;
use vd_shared_errors::exceptions::TenantResolverException;
use vd_shared_errors::exceptions::TenantUsageException;
use vd_shared_errors::exceptions::handle_framework_errors;
use vd_shared_errors::exceptions::handle_framework_errors_suspend;
use vd_shared_errors::exceptions::handle_tenant_errors;
use vd_shared_errors::exceptions::handle_tenant_errors_result_suspend;
use vd_shared_errors::exceptions::handle_tenant_errors_suspend;
use vd_shared_errors::exceptions::result_of_suspend;

// Kotlin line 28
pub struct TenantResolverExceptionTest {

}

impl TenantResolverExceptionTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn get_resolvers_call_chain(&self) {
        let exception = TenantResolverException::new(TenantResolverException::new(TenantResolverException::new(RuntimeException::new(), "ResolverC".to_owned()), "ResolverB".to_owned()), "ResolverA".to_owned());
        let call_chain = exception.resolvers_call_chain;
        assert_eq!("ResolverA > ResolverB > ResolverC".to_owned(), call_chain);
    }

    pub fn test_wrap_framework_exception(&self) { todo!("translate CallExpression at Kotlin line 48") }

    pub fn test_wrap_unhandled_exception(&self) { todo!("translate CallExpression at Kotlin line 58") }

    pub fn test_wrap_tenant_usage_exception(&self) { todo!("translate CallExpression at Kotlin line 68") }

    pub fn test_handle_tenant_errors_result_suspend_success(&self) { todo!("translate CallExpression at Kotlin line 81") }

    pub fn test_result_of_suspend_preserves_unhandled_exception(&self) { todo!("translate CallExpression at Kotlin line 90") }

    pub fn test_result_of_suspend_applies_exception_mapper(&self) { todo!("translate CallExpression at Kotlin line 102") }

    pub fn test_handle_tenant_errors_result_suspend_preserves_attributed_failures(&self) { todo!("translate CallExpression at Kotlin line 117") }

    pub fn test_handle_tenant_errors_result_suspend_wraps_unhandled_exception(&self) { todo!("translate CallExpression at Kotlin line 135") }

    pub fn tenant_handlers_attribute_tenant_errors_with_the_original_cause(&self) { todo!("translate CallExpression at Kotlin line 149") }

    pub fn error_handlers_propagate_jvm_failures_and_interruption(&self) { todo!("translate CallExpression at Kotlin line 161") }

    pub fn suspend_tenant_handlers_propagate_caller_cancellation_instead_of_attributing_it(&self) { todo!("translate CallExpression at Kotlin line 173") }
}
