// Draft only. Source core/engine/api/src/test/kotlin/viaduct/engine/api/UnsetFieldExceptionTest.kt
use std::collections::{HashMap, HashSet};
use crate::tests::mocks::MockSchema;
use vd_shared_errors::unset_field_exception::UnsetFieldException;

// Kotlin line 8
pub struct UnsetFieldExceptionTest {
    obj: Inferred,
}

impl UnsetFieldExceptionTest {
    pub fn new() -> Self {
        Self { obj: MockSchema::mk("extend type Query { x: Int }".to_owned())::schema::query_type }
    }

    pub fn message_field(&self) {
        assert!(todo!("translate SafeQualifiedExpression at Kotlin line 14") == true);
    }

    pub fn message_selection(&self) {
        assert!(todo!("translate SafeQualifiedExpression at Kotlin line 21") == true);
    }

    pub fn message_details(&self) {
        assert!(todo!("translate SafeQualifiedExpression at Kotlin line 28") == true);
    }
}
