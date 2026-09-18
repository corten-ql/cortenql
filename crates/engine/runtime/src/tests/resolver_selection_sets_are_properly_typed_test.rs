// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/tenantloading/ResolverSelectionSetsAreProperlyTypedTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::coordinate::Coordinate;
use vd_engine_api::tests::mocks::MockFieldUnbatchedResolverExecutor;
use vd_engine_api::tests::mocks::MockSchema;
use vd_engine_api::tests::mocks::create_rss;

// Kotlin line 12
pub struct ResolverSelectionSetsAreProperlyTypedTest {

}

impl ResolverSelectionSetsAreProperlyTypedTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn valid_no_selection_sets(&self) {
        assert_valid("User".to_owned(), "name".to_owned(), None, None);
    }

    pub fn valid_object_selection_set_with_correct_type(&self) {
        let object_rss = create_rss("User".to_owned(), "id name".to_owned());
        assert_valid("User".to_owned(), "name".to_owned(), object_rss, None);
    }

    pub fn valid_query_selection_set_with_correct_type(&self) {
        let query_rss = create_rss("Query".to_owned(), "currentUser".to_owned());
        assert_valid("User".to_owned(), "name".to_owned(), None, query_rss);
    }

    pub fn valid_both_selection_sets_with_correct_types(&self) {
        let object_rss = create_rss("User".to_owned(), "id".to_owned());
        let query_rss = create_rss("Query".to_owned(), "currentUser".to_owned());
        assert_valid("User".to_owned(), "name".to_owned(), object_rss, query_rss);
    }

    pub fn mutation_query_selections_are_rejected(&self) {
        assert_invalid("Mutation".to_owned(), "updateUser".to_owned(), None, create_rss("Query".to_owned(), "currentUser".to_owned()), "Mutation.updateUser".to_owned(), "must not declare object or query selections".to_owned());
    }

    pub fn namespaced_mutation_query_selections_are_rejected(&self) {
        assert_invalid("MutationNamespace".to_owned(), "updateUser".to_owned(), None, create_rss("Query".to_owned(), "currentUser".to_owned()), "MutationNamespace.updateUser".to_owned(), "must not declare object or query selections".to_owned());
    }

    pub fn mutation_object_selections_are_rejected(&self) {
        assert_invalid("Mutation".to_owned(), "updateUser".to_owned(), create_rss("Mutation".to_owned(), "updateUser { id }".to_owned()), None, "Mutation.updateUser".to_owned(), "must not declare object or query selections".to_owned());
        assert_invalid("MutationNamespace".to_owned(), "updateUser".to_owned(), create_rss("MutationNamespace".to_owned(), "updateUser { id }".to_owned()), None, "MutationNamespace.updateUser".to_owned(), "must not declare object or query selections".to_owned());
    }

    pub fn mutation_without_query_selections_passes(&self) {
        assert_valid("Mutation".to_owned(), "updateUser".to_owned(), None, None);
        assert_valid("MutationNamespace".to_owned(), "updateUser".to_owned(), None, None);
    }

    pub fn invalid_object_selection_set_with_wrong_type(&self) {
        let object_rss = create_rss("Query".to_owned(), "currentUser".to_owned());
        assert_invalid("User".to_owned(), "name".to_owned(), object_rss, None, "Query".to_owned());
    }

    pub fn invalid_query_selection_set_with_wrong_type(&self) {
        let query_rss = create_rss("User".to_owned(), "id name".to_owned());
        assert_invalid("User".to_owned(), "name".to_owned(), None, query_rss, "User".to_owned());
    }

    pub fn invalid_both_selection_sets_with_wrong_types(&self) {
        let object_rss = create_rss("Query".to_owned(), "currentUser".to_owned());
        let query_rss = create_rss("User".to_owned(), "id".to_owned());
        assert_invalid("User".to_owned(), "name".to_owned(), object_rss, query_rss, "Query".to_owned(), "User".to_owned());
    }

    fn assert_valid(&self, type_name: String, field_name: String, object_selection_set: Option<RequiredSelectionSet>, query_selection_set: Option<RequiredSelectionSet>) {
        todo!("translate CallExpression at Kotlin line 87");
    }

    fn assert_invalid(&self, type_name: String, field_name: String, object_selection_set: Option<RequiredSelectionSet>, query_selection_set: Option<RequiredSelectionSet>, expected_invalid_type_names: String) {
        let exception = todo!("translate CallExpression at Kotlin line 103");
        todo!("translate ForExpression at Kotlin line 107");
    }

    fn validate_resolver_selection_sets(&self, type_name: String, field_name: String, object_selection_set: Option<RequiredSelectionSet>, query_selection_set: Option<RequiredSelectionSet>) {
        let schema = MockSchema::mk(todo!("translate StringTemplateExpression at Kotlin line 126").trim_indent());
        let resolver = MockFieldUnbatchedResolverExecutor::new(object_selection_set, query_selection_set, type_name + ".".to_owned() + field_name);
        let ctx = FieldResolverExecutorValidationCtx::new(Coordinate::new(type_name, field_name), resolver);
        let validator = ResolverSelectionSetsAreProperlyTyped::new(schema);
        validator.validate(ctx);
    }
}
