// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/execution/UnwrapExceptionUtil.kt
use std::collections::{HashMap, HashSet};
use crate::field_fetching_exception::FieldFetchingException;
use vd_shared_errors::exceptions::TenantResolverException;

// Kotlin line 10
pub struct UnwrapExceptionUtil {

}

impl UnwrapExceptionUtil {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn unwrap_exception_for_error(&self, exception: KotlinError) -> KotlinError {
        return todo!("translate CallExpression at Kotlin line 12");
    }

    pub fn unwrap_exception(&self, exception: KotlinError, should_unwrap: Box<dyn Fn(KotlinError) -> bool>) -> KotlinError {
        let mut cause = exception;
        todo!("translate WhileExpression at Kotlin line 26");
        return cause;
    }

    pub fn is_concurrency_wrapper(&self, e: KotlinError) -> Inferred { todo!("translate IsExpression at Kotlin line 33") || todo!("translate IsExpression at Kotlin line 34") || todo!("translate IsExpression at Kotlin line 35") || todo!("translate IsExpression at Kotlin line 36") }

    pub fn is_viaduct_wrapper(&self, e: KotlinError) -> Inferred { todo!("translate IsExpression at Kotlin line 38") || todo!("translate IsExpression at Kotlin line 38") }
}
