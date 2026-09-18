// Draft only. Source core/tenant/runtime/src/testFixtures/kotlin/viaduct/tenant/runtime/execution/connections/ConnectionsContractTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::tests::test_schema::TestSchema;
use crate::tests::kotlin_feature_app_test_contract_base::KotlinFeatureAppTestContractBase;
use vd_tenant_api::offset_cursor::OffsetCursor;
use vd_service_api::global_id_codec_default::GlobalIDCodecDefault;

// Kotlin line 12
pub trait ConnectionsContractTest {
    fn from_list_first_page_returns_requested_count_with_has_next_page_true(&self) {
        execute("{ posts(first: 3) { edges { node { title } } pageInfo { hasNextPage hasPreviousPage } } }".to_owned()).todo!("translate CallExpression at Kotlin line 87");
    }
    fn from_list_after_cursor_advances_the_window_and_sets_has_previous_page_true(&self) {
        let after = OffsetCursor::from_offset(2)::value;
        execute(format!("{ posts(first: 3, after: \"{}\") { edges { node { title } } pageInfo { hasNextPage hasPreviousPage } } }", after)).todo!("translate CallExpression at Kotlin line 108");
    }
    fn from_list_last_page_has_has_next_page_false(&self) {
        let after = OffsetCursor::from_offset(7)::value;
        execute(format!("{ posts(first: 5, after: \"{}\") { edges { node { title } } pageInfo { hasNextPage } } }", after)).todo!("translate CallExpression at Kotlin line 129");
    }
    fn from_list_backward_pagination_with_last_returns_final_items(&self) {
        execute("{ posts(last: 3) { edges { node { title } } pageInfo { hasNextPage hasPreviousPage } } }".to_owned()).todo!("translate CallExpression at Kotlin line 145");
    }
    fn from_list_before_cursor_with_last_returns_items_before_that_position(&self) {
        let before = OffsetCursor::from_offset(7)::value;
        execute(format!("{ posts(last: 3, before: \"{}\") { edges { node { title } } pageInfo { hasNextPage hasPreviousPage } } }", before)).todo!("translate CallExpression at Kotlin line 166");
    }
    fn from_list_edge_cursors_and_page_info_cursors_are_consistent(&self) {
        execute("{ posts(first: 3) { edges { cursor } pageInfo { startCursor endCursor } } }".to_owned()).todo!("translate CallExpression at Kotlin line 186");
    }
    fn from_slice_has_next_page_detected_from_limit_1_fetch(&self) {
        execute("{ pagedPosts(first: 3) { edges { node { title } } pageInfo { hasNextPage hasPreviousPage } } }".to_owned()).todo!("translate CallExpression at Kotlin line 210");
    }
    fn from_slice_last_page_detected_when_fetched_slice_is_smaller_than_limit(&self) {
        let after = OffsetCursor::from_offset(7)::value;
        execute(format!("{ pagedPosts(first: 5, after: \"{}\") { edges { node { title } } pageInfo { hasNextPage hasPreviousPage } } }", after)).todo!("translate CallExpression at Kotlin line 231");
    }
    fn from_slice_backward_pagination_without_before_reuses_total_count_resolved_bounds(&self) {
        execute("{ pagedPosts(last: 3) { edges { node { title } cursor } pageInfo { hasNextPage hasPreviousPage startCursor endCursor } } }".to_owned()).todo!("translate CallExpression at Kotlin line 251");
    }
    fn from_slice_backward_pagination_with_before_keeps_cursor_anchored_bounds(&self) {
        let before = OffsetCursor::from_offset(7)::value;
        execute(format!("{ pagedPosts(last: 3, before: \"{}\") { edges { node { title } cursor } pageInfo { hasNextPage hasPreviousPage startCursor endCursor } } }", before)).todo!("translate CallExpression at Kotlin line 284");
    }
    fn from_edges_custom_score_field_is_present_on_each_edge(&self) {
        execute("{ rankedPosts(last: 3) { edges { score node { title } } } }".to_owned()).todo!("translate CallExpression at Kotlin line 319");
    }
    fn from_edges_explicit_has_next_page_and_has_previous_page_are_respected(&self) {
        let before = OffsetCursor::from_offset(7)::value;
        execute(format!("{ rankedPosts(last: 3, before: \"{}\") { pageInfo { hasNextPage hasPreviousPage } } }", before)).todo!("translate CallExpression at Kotlin line 345");
    }
    fn from_edges_page_info_cursors_are_sourced_from_first_and_last_edge_cursors(&self) {
        execute("{ rankedPosts(last: 3) { pageInfo { startCursor endCursor } } }".to_owned()).todo!("translate CallExpression at Kotlin line 360");
    }
    fn connection_field_beyond_edges_and_page_info_is_populated_via_the_builder(&self) {
        execute("{ posts(first: 2) { totalCount edges { node { title } } } }".to_owned()).todo!("translate CallExpression at Kotlin line 389");
    }
    fn null_build_node_results_are_omitted_from_the_connection(&self) {
        execute("{ sparsePosts(first: 5) { edges { node { title } cursor } } }".to_owned()).todo!("translate CallExpression at Kotlin line 412");
    }
    fn first_only_field_paginates_forward_from_the_head(&self) {
        execute("{ firstOnlyPosts(first: 2) { edges { node { title } } pageInfo { hasNextPage hasPreviousPage } } }".to_owned()).todo!("translate CallExpression at Kotlin line 437");
    }
    fn last_only_field_paginates_backward_from_the_tail(&self) {
        execute("{ lastOnlyPosts(last: 2) { edges { node { title } } pageInfo { hasNextPage hasPreviousPage } } }".to_owned()).todo!("translate CallExpression at Kotlin line 456");
    }
    fn unpaged_connection_uses_ordinary_context_and_preserves_field_conversions(&self) {
        execute(todo!("translate StringTemplateExpression at Kotlin line 475").trim_indent()).todo!("translate CallExpression at Kotlin line 490");
    }
    fn filter_only_connection_uses_ordinary_context(&self) {
        execute("{ filteredPosts(category: \"featured\") { totalCount edges { cursor } } }".to_owned()).todo!("translate CallExpression at Kotlin line 513");
    }
}

pub struct ConnectionsContractTest_Companion {
    pub all_posts: Inferred,
}

impl ConnectionsContractTest_Companion {
    pub fn new() -> Self {
        Self { all_posts: (1 ..= 10).todo!("translate CallExpression at Kotlin line 77") }
    }
}
