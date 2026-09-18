// Draft only. Source core/engine/api/src/testFixtures/kotlin/viaduct/engine/runtime/execution/BasicFeatureExecutionContract.kt
use std::collections::{HashMap, HashSet};
use crate::tests::engine_test_module::EngineTestModule;
use crate::tests::mocks::create_engine_object_data;
use crate::tests::feature_test::fetch_as;

// Kotlin line 12
pub trait BasicFeatureExecutionContract {
    fn resolver_schema_sdl(&self) -> Inferred { todo!("translate StringTemplateExpression at Kotlin line 15").trim_indent() }
    fn query_selection_schema_sdl(&self) -> Inferred { todo!("translate StringTemplateExpression at Kotlin line 24").trim_indent() }
    fn create_resolver_test_module(&self) -> Inferred { todo!("translate CallExpression at Kotlin line 36") }
    fn create_query_selection_test_module(&self) -> Inferred { todo!("translate CallExpression at Kotlin line 45") }
    fn introspection_schema_and_type_meta_fields_preserve_response_aliases(&self) {
        let module = create_resolver_test_module();
        assert_query(module, todo!("translate StringTemplateExpression at Kotlin line 61"), todo!("translate StringTemplateExpression at Kotlin line 62"));
    }
    fn json_scalars_preserve_heterogeneous_nested_values(&self) {
        let value = map_of(todo!("translate BinaryExpression at Kotlin line 68"));
        let module = todo!("translate CallExpression at Kotlin line 69");
        let result = execute_query(module, "{ alias: json }".to_owned());
        assert_eq!(vec![], result.errors);
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 74")), result.get_data());
    }
    fn non_null_list_items_bubble_to_the_nearest_nullable_boundary_with_indexed_error_paths(&self) {
        let module = todo!("translate CallExpression at Kotlin line 79");
        let result = execute_query(module, "{ nullableItems { value } requiredItems { value } sibling }".to_owned());
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 102"), todo!("translate BinaryExpression at Kotlin line 102"), todo!("translate BinaryExpression at Kotlin line 102")), result.get_data());
        assert_eq!(set_of(vec!["nullableItems".to_owned(), 1, "value".to_owned()], vec!["requiredItems".to_owned(), 1, "value".to_owned()]), result.errors.todo!("translate CallExpression at Kotlin line 105").to_set());
        assert_eq!(2, result.errors.len());
    }
    fn shared_fragment_diamonds_preserve_the_response_after_an_excluded_spread(&self) {
        let depth = 12;
        let fragments = (0 .. depth).todo!("translate CallExpression at Kotlin line 112") + format!("\nfragment Part{} on Query { alias: hello withArgs(name: \"Alice\") }", depth);
        assert_query(create_resolver_test_module(), format!("query { ...Part0 @skip(if: true) ...Part0 }\n{}", fragments), todo!("translate StringTemplateExpression at Kotlin line 119"));
    }
    fn shared_fragment_diamonds_preserve_repeated_variable_guards(&self) {
        create_resolver_test_module().todo!("translate CallExpression at Kotlin line 125");
    }
    fn simple_resolver_test(&self) {
        assert_query(create_resolver_test_module(), todo!("translate StringTemplateExpression at Kotlin line 149"), todo!("translate StringTemplateExpression at Kotlin line 150"));
    }
    fn simple_query_selections_test(&self) {
        assert_query(create_query_selection_test_module(), todo!("translate StringTemplateExpression at Kotlin line 158"), todo!("translate StringTemplateExpression at Kotlin line 159"));
    }
    fn resolver_with_checker_test(&self) {
        let mut checker_executed = false;
        let schema_sdl = todo!("translate StringTemplateExpression at Kotlin line 167").trim_indent();
        let module = todo!("translate CallExpression at Kotlin line 173");
        assert_query(module, "{ secureField }".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 184"));
        assert!(checker_executed);
    }
    fn resolver_with_checker_test_copy(&self) {
        let mut checker_executed = false;
        let schema_sdl = todo!("translate StringTemplateExpression at Kotlin line 192").trim_indent();
        let module = todo!("translate CallExpression at Kotlin line 198");
        assert_query(module, "{ secureField }".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 208"));
        assert!(checker_executed);
    }
    fn node_resolver_test(&self) {
        let schema_sdl = todo!("translate StringTemplateExpression at Kotlin line 215").trim_indent();
        let module = todo!("translate CallExpression at Kotlin line 229");
        assert_query(module, "{ node(id: 123) { id ... on TestNode { name } } }".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 252"), true);
    }
    fn test_from_kdoc(&self) {
        let module = todo!("translate CallExpression at Kotlin line 259");
        assert_query(module, "{ answer greeting }".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 301"));
    }
    fn test_invalid_object_fragment(&self) {
        let error = todo!("translate CallExpression at Kotlin line 306");
        assert!(error.message.or_empty().contains("bar".to_owned()), error.message.or_empty());
    }
    fn test_invalid_query_fragment(&self) {
        let error = todo!("translate CallExpression at Kotlin line 322");
        assert!(error.message.or_empty().contains("bar".to_owned()), error.message.or_empty());
    }
}
