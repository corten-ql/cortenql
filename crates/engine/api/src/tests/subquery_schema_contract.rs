// Draft only. Source core/engine/api/src/testFixtures/kotlin/viaduct/engine/runtime/execution/SubquerySchemaContract.kt
use std::collections::{HashMap, HashSet};
use crate::tests::engine_test_module::EngineTestModule;
use crate::tests::mocks::create_engine_object_data;
use crate::tests::mocks::create_schema_with_wiring;
use crate::tests::feature_test::fetch_as;

// Kotlin line 10
pub trait SubquerySchemaContract {
    fn assert_scoped_query(&self, query: String, expected_json: String) {
        let full_schema_sdl = todo!("translate StringTemplateExpression at Kotlin line 43").trim_indent();
        let scoped_schema_sdl = todo!("translate StringTemplateExpression at Kotlin line 55").trim_indent();
        let full_schema = create_schema_with_wiring(full_schema_sdl);
        let scoped_schema = create_schema_with_wiring(scoped_schema_sdl);
        let module = todo!("translate CallExpression at Kotlin line 69");
        assert_query(module, scoped_schema, query, expected_json);
    }
    fn assert_scoped_mutation(&self, query: String, expected_json: String) -> i32 {
        let full_schema_sdl = todo!("translate StringTemplateExpression at Kotlin line 107").trim_indent();
        let scoped_schema_sdl = todo!("translate StringTemplateExpression at Kotlin line 122").trim_indent();
        let full_schema = create_schema_with_wiring(full_schema_sdl);
        let scoped_schema = create_schema_with_wiring(scoped_schema_sdl);
        let mut internal_counter = 0;
        let module = todo!("translate CallExpression at Kotlin line 141");
        assert_query(module, scoped_schema, query, expected_json);
        return internal_counter;
    }
    fn assert_unscoped_query(&self, query: String, expected_json: String) {
        let module = todo!("translate CallExpression at Kotlin line 186");
        assert_query(module, query, expected_json);
    }
    fn subquery_uses_full_schema_even_when_outer_query_uses_scoped_schema(&self) {
        assert_scoped_query("{ container { derivedFromInternal } }".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 242"));
    }
    fn mutation_subquery_uses_full_schema_even_when_outer_query_uses_scoped_schema(&self) {
        let internal_mutation_calls = assert_scoped_mutation("{ container { triggerInternalMutation } }".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 255"));
        assert_eq!(1, internal_mutation_calls, "Internal mutation should have been called".to_owned());
    }
    fn subquery_works_normally_when_full_schema_equals_scoped_schema(&self) {
        assert_unscoped_query("{ container { derivedFromQuery } }".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 268"));
    }
}
