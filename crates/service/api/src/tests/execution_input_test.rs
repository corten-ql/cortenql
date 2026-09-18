// Draft only. Source core/service/api/src/test/kotlin/viaduct/service/api/ExecutionInputTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 8
pub struct ExecutionInputTest {

}

impl ExecutionInputTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn test_execution_input(&self) {
        let execution_input = ExecutionInput::create("query".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 11")));
        assert_not_null(execution_input.variables);
    }

    pub fn create_generates_required_ids_when_not_provided(&self) {
        let input = ExecutionInput::create("query { me }".to_owned());
        assert_eq!("query { me }".to_owned(), input.operation_text);
        assert_not_null(input.operation_id);
        assert_not_null(input.execution_id);
    }

    pub fn builder_requires_operation_text(&self) {
        todo!("translate CallExpression at Kotlin line 26");
    }

    pub fn builder_with_all_parameters(&self) {
        let input = ExecutionInput::builder()::operation_text("query GetUser { user { name } }".to_owned())::operation_name("GetUser".to_owned())::variables(map_of(todo!("translate BinaryExpression at Kotlin line 39")))::build();
        assert_eq!("GetUser".to_owned(), input.operation_name);
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 43")), input.variables);
    }

    pub fn create_with_all_fields(&self) {
        let variables = map_of(todo!("translate BinaryExpression at Kotlin line 48"), todo!("translate BinaryExpression at Kotlin line 48"));
        let context = "test-context".to_owned();
        let input = ExecutionInput::create(format!("query GetUsers(\{}: ID!, \{}: Int) { users(userId: \{}, limit: \{}) { name } }", user_id, limit, user_id, limit), "GetUsers".to_owned(), variables, context);
        assert_eq!(format!("query GetUsers(\{}: ID!, \{}: Int) { users(userId: \{}, limit: \{}) { name } }", user_id, limit, user_id, limit), input.operation_text);
        assert_eq!("GetUsers".to_owned(), input.operation_name);
        assert_eq!(variables, input.variables);
        assert_eq!(context, input.request_context);
        assert_not_null(input.operation_id);
        assert_not_null(input.execution_id);
    }
}
