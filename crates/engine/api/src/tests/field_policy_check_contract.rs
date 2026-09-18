// Draft only. Source core/engine/api/src/testFixtures/kotlin/viaduct/engine/runtime/execution/FieldPolicyCheckContract.kt
use std::collections::{HashMap, HashSet};
use crate::tests::engine_test_module::EngineTestModule;
use crate::tests::mocks::MockSchema;
use crate::tests::mocks::create_engine_object_data;
use crate::tests::resolver_test_dsl::from_dsl;
use vd_shared_errors::exceptions::TenantException;
use vd_shared_errors::exceptions::handle_accessor_errors;
use vd_shared_errors::exceptions::null_on_data_failure;

// Kotlin line 22
pub trait FieldPolicyCheckContract {
    fn schema_sdl(&self) -> Inferred { todo!("translate StringTemplateExpression at Kotlin line 24").trim_indent() }
    fn type_returns_if_policy_check_passes_on_referenced_node(&self) {
        let person_type = MockSchema::mk(self.schema_sdl)::schema::get_object_type("CanAccessPerson".to_owned());
        let mut checker_called = false;
        let module = todo!("translate CallExpression at Kotlin line 50");
        assert_query(module, todo!("translate StringTemplateExpression at Kotlin line 67"), todo!("translate StringTemplateExpression at Kotlin line 68"));
        assert!(checker_called);
    }
    fn throws_if_type_is_not_accessible_on_referenced_node(&self) {
        let person_type = MockSchema::mk(self.schema_sdl)::schema::get_object_type("CanNotAccessPerson".to_owned());
        let module = todo!("translate CallExpression at Kotlin line 76");
        let result = execute_query(module, todo!("translate StringTemplateExpression at Kotlin line 91"));
        assert_null(result.get_data());
        assert_eq!(1, result.errors.len());
        assert_eq!(vec!["canNotAccessTypeByReference".to_owned()], result.errors.single().path);
        assert!(result.errors.single().message.contains("This field is not accessible".to_owned()));
    }
    fn field_should_fail_even_if_node_passes(&self) {
        let type_check_passed = CompletableDeferred::new();
        let person_type = MockSchema::mk(self.schema_sdl)::schema::get_object_type("CanNotAccessPerson".to_owned());
        let module = todo!("translate CallExpression at Kotlin line 102");
        todo!("translate CallExpression at Kotlin line 119");
    }
    fn field_returns_if_policy_check_passes(&self) {
        let mut checker_called = false;
        let module = todo!("translate CallExpression at Kotlin line 131");
        let result = execute_query(module, "query { canAccessField }".to_owned());
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 138")), result.to_specification()["data".to_owned()]);
        assert!(result.errors.is_empty());
        assert!(checker_called);
    }
    fn field_does_not_return_if_policy_check_fails(&self) {
        let module = todo!("translate CallExpression at Kotlin line 145");
        let result = execute_query(module, "query { canNotAccessField }".to_owned());
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 152")), result.to_specification()["data".to_owned()]);
        assert_eq!(1, result.errors.len());
        assert_eq!(vec!["canNotAccessField".to_owned()], result.errors.single().path);
        assert!(result.errors.single().message.contains("This field is not accessible".to_owned()));
    }
    fn soft_checked_field_reads_preserve_sibling_response_fields(&self, allowed: bool) {
        let denial = PolicyDetailDeniedException::new();
        let module = EngineTestModule::todo!("translate CallExpression at Kotlin line 162");
        let result = execute_query(module, "{ policy { title detail summary } }".to_owned());
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 192")), result.to_specification()["data".to_owned()]);
        if allowed {
            assert!(result.errors.is_empty());
        } else {
            assert_eq!(1, result.errors.len());
            assert_eq!(vec!["policy".to_owned(), "detail".to_owned()], result.errors.single().path);
            assert!(result.errors.single().message.contains("detail denied".to_owned()));
        };
    }
    fn hard_checked_field_reads_preserve_denial_attribution_and_sibling_results(&self) {
        let module = EngineTestModule::todo!("translate CallExpression at Kotlin line 211");
        let result = execute_query(module, "{ policy { title denied: detail hard: summary } }".to_owned());
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 236")), result.get_data());
        assert_eq!(set_of(vec!["policy".to_owned(), "denied".to_owned()], vec!["policy".to_owned(), "hard".to_owned()]), result.errors.todo!("translate CallExpression at Kotlin line 237").to_set());
        assert_eq!(2, result.errors.len());
        todo!("translate ForExpression at Kotlin line 239");
    }
}

// Kotlin line 248
pub struct PolicyDetailDeniedException {

}

impl PolicyDetailDeniedException {
    pub fn new() -> Self {
        Self {  }
    }
}
