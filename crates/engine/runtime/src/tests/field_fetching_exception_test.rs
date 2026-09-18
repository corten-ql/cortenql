// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/FieldFetchingExceptionTest.kt
use std::collections::{HashMap, HashSet};
use crate::field_fetching_exception::FieldFetchingException;
use vd_shared_errors::exceptions::PassthroughException;

// Kotlin line 12
pub struct FieldFetchingExceptionTest {

}

impl FieldFetchingExceptionTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn prevent_recursive_wrapping(&self) {
        let err = RuntimeException::new();
        let base = todo!("translate CallExpression at Kotlin line 16");
        todo!("translate CallExpression at Kotlin line 20");
    }

    pub fn field_fetching_exception_is_passthrough_exception(&self) {
        let exception = FieldFetchingException::wrap_with_path_and_location(RuntimeException::new(), ResultPath::root_path(), SourceLocation::empty);
        exception.should_be_instance_of();
    }
}
