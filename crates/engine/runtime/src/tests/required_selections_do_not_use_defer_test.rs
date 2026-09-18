// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/tenantloading/RequiredSelectionsDoNotUseDeferTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::tests::mock_required_selection_set_registry::MockRequiredSelectionSetRegistry;

// Kotlin line 9
pub struct RequiredSelectionsDoNotUseDeferTest {
    validator: Inferred,
}

impl RequiredSelectionsDoNotUseDeferTest {
    pub fn new() -> Self {
        Self { validator: RequiredSelectionsDoNotUseDefer::new() }
    }

    pub fn rejects_defer_in_resolver_required_selection_sets(&self) {
        let registry = MockRequiredSelectionSetRegistry::builder()::field_resolver_entry_for_type("Query".to_owned(), todo!("translate BinaryExpression at Kotlin line 15"), "... on Query @defer { __typename }".to_owned())::build();
        let error = todo!("translate CallExpression at Kotlin line 18");
        assert!(todo!("translate PostfixExpression at Kotlin line 22").contains("User.name".to_owned()), error.message);
        assert!(todo!("translate PostfixExpression at Kotlin line 23").contains("@defer is not allowed in required selection sets.".to_owned()), error.message);
        assert!(todo!("translate PostfixExpression at Kotlin line 24").contains("@defer in fragment 'Main' at".to_owned()), error.message);
    }

    pub fn rejects_defer_in_field_checker_required_selection_sets(&self) {
        let registry = MockRequiredSelectionSetRegistry::builder()::field_resolver_entry(todo!("translate BinaryExpression at Kotlin line 30"), "__typename".to_owned())::field_checker_entry(todo!("translate BinaryExpression at Kotlin line 31"), "... on User @defer { __typename }".to_owned())::build();
        let error = todo!("translate CallExpression at Kotlin line 34");
        assert!(todo!("translate PostfixExpression at Kotlin line 38").contains("User.name".to_owned()), error.message);
    }

    pub fn rejects_defer_in_type_checker_required_selection_sets(&self) {
        let registry = MockRequiredSelectionSetRegistry::builder()::type_checker_entry("User".to_owned(), "... on User @defer { __typename }".to_owned())::build();
        let error = todo!("translate CallExpression at Kotlin line 47");
        assert!(todo!("translate PostfixExpression at Kotlin line 51").contains("Required selections for User must resolve synchronously".to_owned()), error.message);
    }

    pub fn accepts_required_selection_sets_without_defer(&self) {
        let registry = MockRequiredSelectionSetRegistry::builder()::field_resolver_entry(todo!("translate BinaryExpression at Kotlin line 57"), "__typename".to_owned())::field_checker_entry(todo!("translate BinaryExpression at Kotlin line 58"), "__typename".to_owned())::type_checker_entry("User".to_owned(), "__typename".to_owned())::build();
        todo!("translate CallExpression at Kotlin line 62");
    }
}
