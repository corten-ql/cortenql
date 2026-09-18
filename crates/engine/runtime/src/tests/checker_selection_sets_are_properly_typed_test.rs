// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/tenantloading/CheckerSelectionSetsAreProperlyTypedTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::required_selection_set::RequiredSelectionSet;
use vd_engine_api::tests::mocks::MockCheckerExecutor;
use vd_engine_api::tests::mocks::MockSchema;
use vd_engine_api::tests::mocks::create_rss;

// Kotlin line 12
pub struct CheckerSelectionSetsAreProperlyTypedTest {

}

impl CheckerSelectionSetsAreProperlyTypedTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn valid_no_selection_sets(&self) {
        assert_valid("User".to_owned(), HashMap::new());
    }

    pub fn valid_single_selection_set_with_correct_type(&self) {
        let rss = mk_checker_rss("User".to_owned(), "id name".to_owned());
        assert_valid("User".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 21")));
    }

    pub fn valid_multiple_selection_sets_with_correct_type(&self) {
        let rss1 = mk_checker_rss("User".to_owned(), "id".to_owned());
        let rss2 = mk_checker_rss("User".to_owned(), "name email".to_owned());
        assert_valid("User".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 28"), todo!("translate BinaryExpression at Kotlin line 28")));
    }

    pub fn valid_selection_sets_with_null_values(&self) {
        let rss = mk_checker_rss("User".to_owned(), "id".to_owned());
        assert_valid("User".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 34"), todo!("translate BinaryExpression at Kotlin line 34")));
    }

    pub fn valid_single_selection_set_on_rooot_query(&self) {
        let rss = mk_checker_rss("Query".to_owned(), "currentUser".to_owned());
        assert_valid("User".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 40")));
    }

    pub fn valid_multiple_selection_sets_with_object_type_and_root_query(&self) {
        let valid_rss = mk_checker_rss("User".to_owned(), "id".to_owned());
        let invalid_rss = mk_checker_rss("Query".to_owned(), "currentUser".to_owned());
        assert_valid("User".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 47"), todo!("translate BinaryExpression at Kotlin line 47")));
    }

    pub fn invalid_single_selection_set_with_wrong_type(&self) {
        let rss = mk_checker_rss("Post".to_owned(), "title".to_owned());
        assert_invalid("User".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 53")), "Post".to_owned());
    }

    pub fn invalid_all_selection_sets_with_wrong_types(&self) {
        let rss1 = mk_checker_rss("Comment".to_owned(), "body".to_owned());
        let rss2 = mk_checker_rss("Post".to_owned(), "title".to_owned());
        assert_invalid("User".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 60"), todo!("translate BinaryExpression at Kotlin line 60")), "Comment".to_owned(), "Post".to_owned());
    }

    pub fn invalid_mixed_valid_and_invalid_selection_sets(&self) {
        let valid_rss1 = mk_checker_rss("User".to_owned(), "id".to_owned());
        let valid_rss2 = mk_checker_rss("Query".to_owned(), "currentUser".to_owned());
        let invalid_rss = mk_checker_rss("Post".to_owned(), "title".to_owned());
        assert_invalid("User".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 70"), todo!("translate BinaryExpression at Kotlin line 70"), todo!("translate BinaryExpression at Kotlin line 70")), "Post".to_owned());
    }

    pub fn invalid_multiple_different_wrong_types(&self) {
        let rss1 = mk_checker_rss("Query".to_owned(), "currentUser".to_owned());
        let rss2 = mk_checker_rss("Post".to_owned(), "title".to_owned());
        let rss3 = mk_checker_rss("Comment".to_owned(), "body".to_owned());
        assert_invalid("User".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 82"), todo!("translate BinaryExpression at Kotlin line 82"), todo!("translate BinaryExpression at Kotlin line 82")), "Post".to_owned(), "Comment".to_owned());
    }

    fn assert_valid(&self, type_name: String, required_selection_sets: HashMap<String, Option<RequiredSelectionSet>>) {
        todo!("translate CallExpression at Kotlin line 95");
    }

    fn assert_invalid(&self, type_name: String, required_selection_sets: HashMap<String, Option<RequiredSelectionSet>>, expected_invalid_type_names: String) {
        let exception = todo!("translate CallExpression at Kotlin line 109");
        todo!("translate ForExpression at Kotlin line 113");
    }

    fn validate_checker_selection_sets(&self, type_name: String, required_selection_sets: HashMap<String, Option<RequiredSelectionSet>>) {
        let schema = MockSchema::mk(todo!("translate StringTemplateExpression at Kotlin line 130").trim_indent());
        let checker = MockCheckerExecutor::new(required_selection_sets);
        let ctx = CheckerExecutorValidationCtx::new(type_name, checker);
        let validator = CheckerSelectionSetsAreProperlyTyped::new(schema);
        validator.validate(ctx);
    }

    fn mk_checker_rss(&self, type_name: String, selection_string: String) -> RequiredSelectionSet { create_rss(type_name, selection_string, true) }
}
