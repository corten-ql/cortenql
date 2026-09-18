// Draft only. Source core/tenant/api/src/test/kotlin/viaduct/api/documents/MutationFromAnnotationTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 7
pub struct MutationFromAnnotationTest {

}

impl MutationFromAnnotationTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn operation_text_returns_the_graph_ql_operation_value(&self) {
        assert_eq!(format!("mutation { sendMessage(input: \{}) { success } }", input), SendMessageMutation::operation_text);
    }

    pub fn operation_text_throws_illegal_state_exception_when_annotation_is_missing(&self) {
        let ex = todo!("translate CallExpression at Kotlin line 23");
        assert_eq!(todo!("translate StringTemplateExpression at Kotlin line 25"), ex.message);
    }
}

pub struct MutationFromAnnotationTest_SendMessageMutation {

}

impl MutationFromAnnotationTest_SendMessageMutation {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct MutationFromAnnotationTest_MissingAnnotationMutation {

}

impl MutationFromAnnotationTest_MissingAnnotationMutation {
    pub fn new() -> Self {
        Self {  }
    }
}
