// Draft only. Source core/tenant/api/src/test/kotlin/viaduct/api/documents/GraphQLOperationAnnotationTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 7
pub struct GraphQLOperationAnnotationTest {

}

impl GraphQLOperationAnnotationTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn graph_ql_operation_targets_class_only(&self) {
        let target = todo!("translate ClassLiteralExpression at Kotlin line 10").annotations.filter_is_instance().first_or_null();
        assert_not_null(target);
        assert_eq!(vec![AnnotationTarget::class], todo!("translate PostfixExpression at Kotlin line 12").allowed_targets.to_list());
    }

    pub fn graph_ql_operation_has_runtime_retention(&self) {
        let retention = todo!("translate ClassLiteralExpression at Kotlin line 17").annotations.filter_is_instance().first_or_null();
        assert_not_null(retention);
        assert_eq!(AnnotationRetention::runtime, todo!("translate PostfixExpression at Kotlin line 19").value);
    }
}
