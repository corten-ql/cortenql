// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/IntrospectionConformanceTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 15
pub struct IntrospectionConformanceTest {
    sdl: String,
    disabled_ctx: Inferred,
    enabled_ctx: Inferred,
    assert_rejected: Inferred,
    assert_accepted: Inferred,
}

impl IntrospectionConformanceTest {
    pub fn new() -> Self {
        Self { sdl: todo!("translate StringTemplateExpression at Kotlin line 17").trim_indent(), disabled_ctx: mk_context(true), enabled_ctx: mk_context(false), assert_rejected: todo!("translate CallExpression at Kotlin line 66"), assert_accepted: todo!("translate CallExpression at Kotlin line 72") }
    }

    fn mk_context(&self, introspection_disabled: bool) -> GraphQLContext { GraphQLContext::new_context()::put(GJIntrospection::introspection_disabled, introspection_disabled)::build() }

    fn check(&self, query: String, ctx: GraphQLContext, check_result: CheckResult) {
        assert!(query, false, ctx, check_result);
    }

    pub fn introspection_enabled_no_flag_set_in_graph_ql_context(&self) {
        Conformer::new(self.sdl)::assert!(IntrospectionQuery::introspection_query, GraphQLContext::get_default(), self.assert_accepted);
    }

    pub fn introspection_enabled_enabled_in_graph_ql_context(&self) {
        Conformer::new(self.sdl)::assert!(IntrospectionQuery::introspection_query, self.enabled_ctx, self.assert_accepted);
    }

    pub fn introspection_disabled_disabled_in_graph_ql_context(&self) {
        Conformer::new(self.sdl)::assert!(IntrospectionQuery::introspection_query, self.disabled_ctx, self.assert_rejected);
    }

    pub fn introspection_disabled_non_introspection_query(&self) {
        Conformer::new(self.sdl)::assert!("{ greeting }".to_owned(), self.disabled_ctx, self.assert_accepted);
    }

    pub fn introspection_disabled_simple___type_selection(&self) {
        Conformer::new(self.sdl)::assert!("{ __type(name:\"Query\") { name } }".to_owned(), self.disabled_ctx, self.assert_rejected);
    }

    pub fn introspection_disabled_aliased___type_selection(&self) {
        Conformer::new(self.sdl)::assert!("{ alias:__type(name:\"Query\") { name } }".to_owned(), self.disabled_ctx, self.assert_rejected);
    }

    pub fn introspection_disabled_simple___schema_selection(&self) {
        Conformer::new(self.sdl)::assert!("{ __schema { __typename }}".to_owned(), self.disabled_ctx, self.assert_rejected);
    }

    pub fn introspection_disabled_aliased___schema_selection(&self) {
        Conformer::new(self.sdl)::assert!("{ alias:__schema { __typename }}".to_owned(), self.disabled_ctx, self.assert_rejected);
    }

    pub fn introspection_disabled_simple___typename_selection_are_allowed(&self) {
        Conformer::new(self.sdl)::assert!("{ __typename }".to_owned(), self.disabled_ctx, self.assert_accepted);
    }

    pub fn introspection_disabled_aliased___typename_selection(&self) {
        Conformer::new(self.sdl)::assert!("{ alias: __typename }".to_owned(), self.disabled_ctx, self.assert_accepted);
    }

    pub fn sanity_no_unknown_introspection_fields(&self) {
        assert_eq!(Introspection::disallowed_introspection_fields + Introspection::allowed_introspection_fields, GJIntrospection::introspection_system_fields);
    }

    pub fn introspection_returns_correct_custom_root_type_names(&self) {
        let custom_root_sdl = todo!("translate StringTemplateExpression at Kotlin line 156").trim_indent();
        let introspection_query = todo!("translate StringTemplateExpression at Kotlin line 167").trim_indent();
        todo!("translate AnnotatedExpression at Kotlin line 177");
    }

    pub fn introspection_returns_null_for_missing_root_types(&self) {
        let query_only_sdl = todo!("translate StringTemplateExpression at Kotlin line 200").trim_indent();
        let introspection_query = todo!("translate StringTemplateExpression at Kotlin line 207").trim_indent();
        Conformer::new(query_only_sdl)::assert!(introspection_query, true, todo!("translate CallExpression at Kotlin line 220"));
    }
}
