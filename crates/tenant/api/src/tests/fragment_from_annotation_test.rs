// Draft only. Source core/tenant/api/src/test/kotlin/viaduct/api/documents/FragmentFromAnnotationTest.kt
use std::collections::{HashMap, HashSet};
use crate::composite_output::CompositeOutput;
use vd_shared_apiannotations::experimental_api::ExperimentalApi;

// Kotlin line 9
pub struct FragmentFromAnnotationTest {

}

impl FragmentFromAnnotationTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn fragment_text_returns_the_graph_ql_fragment_value(&self) {
        assert_eq!("fragment UserFields on User { id name email }".to_owned(), UserFieldsFragment::fragment_text);
    }

    pub fn fragment_text_throws_illegal_state_exception_when_annotation_is_missing(&self) {
        let ex = todo!("translate CallExpression at Kotlin line 23");
        assert_eq!(todo!("translate StringTemplateExpression at Kotlin line 25"), ex.message);
    }
}

pub struct FragmentFromAnnotationTest_UserFieldsFragment {

}

impl FragmentFromAnnotationTest_UserFieldsFragment {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct FragmentFromAnnotationTest_MissingAnnotationFragment {

}

impl FragmentFromAnnotationTest_MissingAnnotationFragment {
    pub fn new() -> Self {
        Self {  }
    }
}
