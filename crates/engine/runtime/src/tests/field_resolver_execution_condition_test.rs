// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/FieldResolverExecutionConditionTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::tests::engine_test_module::EngineTestModule;
use vd_engine_api::tests::mocks::create_engine_object_data;
use vd_engine_api::tests::mocks::create_rss;
use crate::object_engine_result_impl::ObjectEngineResultImpl;
use crate::tests::context_mocks::ContextMocks;

// Kotlin line 26
pub struct FieldResolverExecutionConditionTest {

}

impl FieldResolverExecutionConditionTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn field_resolver_throws_when_child_plan_origin_does_not_match_runtime_field(&self) {
        let runtime_type = GraphQLObjectType::new_object()::name("HiveTable".to_owned())::todo!("translate CallExpression at Kotlin line 49")::build();
        let schema = GraphQLSchema::new_schema()::query(runtime_type)::build();
// REVIEW excluded engine selector:         let engine_execution_context = ContextMocks::new(viaduct.engine.api.EngineSchema::new(schema), FlagManager::default)::engine_execution_context;
        let field = GJField::new_field("id".to_owned())::build();
        let child_rss = create_rss("HiveTable".to_owned(), "id".to_owned());
        let child_selection_set = QueryPlan::selection_set::empty(runtime_type);
        let child_fragments = QueryPlan::fragments::empty;
        let child_plan = QueryPlan::new(child_selection_set, child_fragments, vec![], vec![], QueryPlanIndex::empty(), None, ALWAYS_EXECUTE, vec![], child_rss.id);
        let collected_field = mk_collected_field("id".to_owned(), None, MergedField::new_merged_field()::add_field(field)::build(), vec![FieldChildPlan::new(child_plan, todo!("translate BinaryExpression at Kotlin line 75"))], FieldTypeChildPlans::empty, schema);
        let parameters = mockk();
        let execution_step_info = mockk();
        todo!("translate BinaryExpression at Kotlin line 81");
        todo!("translate BinaryExpression at Kotlin line 82");
        todo!("translate BinaryExpression at Kotlin line 83");
        todo!("translate BinaryExpression at Kotlin line 84");
        let exception = todo!("translate CallExpression at Kotlin line 86");
        assert!(todo!("translate PostfixExpression at Kotlin line 93").contains("OtherNode".to_owned()));
        assert!(todo!("translate PostfixExpression at Kotlin line 94").contains("HiveTable.id".to_owned()));
    }

    pub fn field_resolver_launches_child_query_plan_when_execution_condition_returns_true(&self) {
        let child_resolver_call_count = AtomicInteger::new(0);
        let bootstrapper = todo!("translate CallExpression at Kotlin line 102");
        bootstrapper.todo!("translate CallExpression at Kotlin line 128");
    }
}

pub struct FieldResolverExecutionConditionTest_Companion {
    schema_sdl: String,
}

impl FieldResolverExecutionConditionTest_Companion {
    pub fn new() -> Self {
        Self { schema_sdl: todo!("translate StringTemplateExpression at Kotlin line 34").trim_indent() }
    }
}
