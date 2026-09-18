// Draft only. Source core/tenant/api/src/test/kotlin/viaduct/api/types/InputTest.kt
use std::collections::{HashMap, HashSet};
use crate::input_type_factory::InputTypeFactory;
use crate::tests::api_test_schema::ApiTestSchema;

// Kotlin line 9
pub struct InputTest {

}

impl InputTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn test_input_type(&self) {
        let input_type = InputTypeFactory::input_object_input_type("Input1".to_owned(), ApiTestSchema::schema);
        assert!(todo!("translate IsExpression at Kotlin line 13"));
    }
}
