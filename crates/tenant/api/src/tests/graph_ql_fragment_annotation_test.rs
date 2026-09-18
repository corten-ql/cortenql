// Draft only. Source core/tenant/api/src/test/kotlin/viaduct/api/documents/GraphQLFragmentAnnotationTest.kt
use std::collections::{HashMap, HashSet};
use crate::composite_output::CompositeOutput;
use vd_shared_apiannotations::experimental_api::ExperimentalApi;

// Kotlin line 9
pub struct GraphQLFragmentAnnotationTest {

}

impl GraphQLFragmentAnnotationTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn graph_ql_fragment_targets_class_only(&self) {
        let target = todo!("translate ClassLiteralExpression at Kotlin line 16").annotations.filter_is_instance().first_or_null();
        assert_not_null(target);
        assert_eq!(vec![AnnotationTarget::class], todo!("translate PostfixExpression at Kotlin line 18").allowed_targets.to_list());
    }

    pub fn graph_ql_fragment_has_runtime_retention(&self) {
        let retention = todo!("translate ClassLiteralExpression at Kotlin line 23").annotations.filter_is_instance().first_or_null();
        assert_not_null(retention);
        assert_eq!(AnnotationRetention::runtime, todo!("translate PostfixExpression at Kotlin line 25").value);
    }

    pub fn graph_ql_fragment_value_is_accessible_on_annotated_object(&self) {
        assert_eq!("fragment TestFragment on TestType { id }".to_owned(), TestFragmentObject::fragment_text);
    }
}

pub struct GraphQLFragmentAnnotationTest_TestFragmentObject {

}

impl GraphQLFragmentAnnotationTest_TestFragmentObject {
    pub fn new() -> Self {
        Self {  }
    }
}
