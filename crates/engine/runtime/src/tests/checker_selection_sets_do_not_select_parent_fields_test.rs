// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/tenantloading/CheckerSelectionSetsDoNotSelectParentFieldsTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::required_selection_set::RequiredSelectionSet;
use vd_engine_api::tests::mocks::MockCheckerExecutor;
use vd_engine_api::tests::mocks::MockSchema;
use vd_engine_api::tests::mocks::MockVariablesResolver;
use vd_engine_api::tests::mocks::create_rss;
use vd_engine_api::selections_parser::SelectionsParser;

// Kotlin line 16
pub struct CheckerSelectionSetsDoNotSelectParentFieldsTest {
    schema: Inferred,
}

impl CheckerSelectionSetsDoNotSelectParentFieldsTest {
    pub fn new() -> Self {
        Self { schema: MockSchema::mk(todo!("translate StringTemplateExpression at Kotlin line 18").trim_indent()) }
    }

    pub fn rejects_parent_fields_anywhere_in_a_checker_selection_set(&self, rss_type_name: String, selections: String, expected_coordinate: String) {
        let exception = todo!("translate CallExpression at Kotlin line 41");
        assert!(todo!("translate PostfixExpression at Kotlin line 44").contains(expected_coordinate), exception.message);
    }

    pub fn rejects_parent_fields_in_a_variables_resolver_selection_set_and_skips_unknown_fields(&self) {
        let variables_resolver = todo!("translate CallExpression at Kotlin line 49");
        let rss = RequiredSelectionSet::new(SelectionsParser::parse("User".to_owned(), "id".to_owned()), vec![variables_resolver], true);
        let exception = todo!("translate CallExpression at Kotlin line 51");
        assert!(todo!("translate PostfixExpression at Kotlin line 52").contains("withVariables: [User.parent]".to_owned()), exception.message);
    }

    pub fn accepts_checker_selection_sets_without_parent_fields(&self) {
        todo!("translate CallExpression at Kotlin line 57");
    }

    fn validate(&self, required_selection_sets: HashMap<String, Option<RequiredSelectionSet>>) -> Inferred { CheckerSelectionSetsDoNotSelectParentFields::new(self.schema)::validate(CheckerExecutorValidationCtx::new("User".to_owned(), MockCheckerExecutor::new(required_selection_sets))) }
}
