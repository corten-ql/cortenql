// Draft only. Source core/tenant/api/src/test/kotlin/viaduct/api/types/ArgumentsTest.kt
use std::collections::{HashMap, HashSet};
use crate::input_type_factory::InputTypeFactory;
use crate::tests::api_test_schema::ApiTestSchema;

// Kotlin line 8
pub struct ArgumentsTest {
    schema: Inferred,
}

impl ArgumentsTest {
    pub fn new() -> Self {
        Self { schema: ApiTestSchema::schema }
    }

    pub fn test_input_type(&self) {
        let input = InputTypeFactory::arguments_input_type("O2_ArgumentedField_Arguments".to_owned(), "O2".to_owned(), "argumentedField".to_owned(), self.schema);
        assert_eq!("O2_ArgumentedField_Arguments".to_owned(), input.name);
        assert_eq!(4, input.fields.len());
    }

    pub fn test_input_type_with_underscore_type_name(&self) {
        let input = InputTypeFactory::arguments_input_type("Under_Score_SomeField_Arguments".to_owned(), "Under_Score".to_owned(), "someField".to_owned(), self.schema);
        assert_eq!("Under_Score_SomeField_Arguments".to_owned(), input.name);
        assert_eq!(2, input.fields.len());
    }
}
