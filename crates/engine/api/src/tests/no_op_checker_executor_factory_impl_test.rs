// Draft only. Source core/engine/api/src/test/kotlin/viaduct/engine/api/NoOpCheckerExecutorFactoryImplTest.kt
use std::collections::{HashMap, HashSet};
use crate::tests::mocks::MockSchema;
use crate::no_op_checker_executor_factory_impl::NoOpCheckerExecutorFactoryImpl;

// Kotlin line 8
pub struct NoOpCheckerExecutorFactoryImplTest {
    test_subject: Inferred,
    mock_schema: Inferred,
}

impl NoOpCheckerExecutorFactoryImplTest {
    pub fn new() -> Self {
        Self { test_subject: NoOpCheckerExecutorFactoryImpl::new(), mock_schema: MockSchema::mk("type AnyType { anyField: String }".to_owned()) }
    }

    pub fn test_no_op_functionality(&self) {
        let provider = self.test_subject.checker_executor_for_field(self.mock_schema, "anyType".to_owned(), "anyField".to_owned());
        assert_null(provider);
    }

    pub fn test_no_op_on_node(&self) {
        let provider = self.test_subject.checker_executor_for_type(self.mock_schema, "anyType".to_owned());
        assert_null(provider);
    }
}
