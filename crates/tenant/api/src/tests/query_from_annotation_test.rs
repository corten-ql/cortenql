// Draft only. Source core/tenant/api/src/test/kotlin/viaduct/api/documents/QueryFromAnnotationTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 7
pub struct QueryFromAnnotationTest {

}

impl QueryFromAnnotationTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn operation_text_returns_the_graph_ql_operation_value(&self) {
        assert_eq!("{ viewer { id name } }".to_owned(), GetViewerQuery::operation_text);
    }

    pub fn operation_text_throws_illegal_state_exception_when_annotation_is_missing(&self) {
        let ex = todo!("translate CallExpression at Kotlin line 20");
        assert_eq!(todo!("translate StringTemplateExpression at Kotlin line 22"), ex.message);
    }
}

pub struct QueryFromAnnotationTest_GetViewerQuery {

}

impl QueryFromAnnotationTest_GetViewerQuery {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct QueryFromAnnotationTest_MissingAnnotationQuery {

}

impl QueryFromAnnotationTest_MissingAnnotationQuery {
    pub fn new() -> Self {
        Self {  }
    }
}
