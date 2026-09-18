// Draft only. Source core/tenant/api/src/test/kotlin/viaduct/api/internal/ConnectionBuilderTest.kt
use std::collections::{HashMap, HashSet};
use crate::connection_field_execution_context::ConnectionFieldExecutionContext;
use crate::execution_context::ExecutionContext;
use crate::base_field_execution_context::ResolverOwnedSelectionsContext;
use crate::root_field_call::RootFieldCall;
use crate::base_field_execution_context::SelectiveFieldExecutionContext;
use crate::query_from_annotation::QueryFromAnnotation;
use crate::global_id::GlobalID;
use crate::tests::execution_context_mocks::MockInternalContext;
use crate::type_::Type;
use crate::selection_set::SelectionSet;
use crate::backward_connection_arguments::BackwardConnectionArguments;
use crate::connection::Connection;
use crate::connection_arguments::ConnectionArguments;
use crate::edge::Edge;
use crate::forward_connection_arguments::ForwardConnectionArguments;
use crate::multidirectional_connection_arguments::MultidirectionalConnectionArguments;
use crate::node_object::NodeObject;
use crate::object::Object;
use crate::offset_cursor::OffsetCursor;
use crate::offset_limit::OffsetLimit;
use crate::query::Query;
use vd_shared_apiannotations::experimental_api::ExperimentalApi;
use vd_shared_apiannotations::internal_api::InternalApi;
use vd_engine_api::engine_object::EngineObject;
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::resolved_engine_object_data::ResolvedEngineObjectData;
use vd_engine_api::tests::mocks::MockSchema;

// Kotlin line 43
pub struct ConnectionBuilderTest {
    test_schema: Inferred,
    internal_context: Inferred,
    edge_graph_ql_type: GraphQLObjectType,
    node_graph_ql_type: GraphQLObjectType,
}

impl ConnectionBuilderTest {
    pub fn new() -> Self {
        Self { test_schema: MockSchema::mk(todo!("translate StringTemplateExpression at Kotlin line 54").trim_indent()), internal_context: MockInternalContext::create(self.test_schema), edge_graph_ql_type: todo!("derive property at Kotlin line 83"), node_graph_ql_type: todo!("derive property at Kotlin line 86") }
    }

    fn create_context(&self, args: ConnectionArguments) -> MockConnectionFieldExecutionContext {
        return MockConnectionFieldExecutionContext::new(self.internal_context, args);
    }

    fn create_builder(&self, args: ConnectionArguments) -> TestConnectionBuilder {
        let connection_type = self.test_schema.schema.get_object_type("TestConnection".to_owned());
        return TestConnectionBuilder::new(create_context(args), connection_type);
    }

    fn create_ordinary_builder(&self) -> TestConnectionBuilder {
        let connection_type = self.test_schema.schema.get_object_type("TestConnection".to_owned());
        return TestConnectionBuilder::new(MockExecutionContext::new(self.internal_context), connection_type);
    }

    fn create_edge(&self, cursor: String, node_id: String, node_name: String) -> TestEdge {
        let node_data = ResolvedEngineObjectData::Builder::new(self.node_graph_ql_type)::put("id".to_owned(), node_id)::put("name".to_owned(), node_name)::build();
        let edge_data = ResolvedEngineObjectData::Builder::new(self.edge_graph_ql_type)::put("cursor".to_owned(), cursor)::put("node".to_owned(), node_data)::build();
        return TestEdge::new(self.internal_context, edge_data);
    }

    fn create_node_grt(&self, node: SimpleTestNode) -> TestNodeGRT {
        let node_data = ResolvedEngineObjectData::Builder::new(self.node_graph_ql_type)::put("id".to_owned(), node.id)::put("name".to_owned(), node.name)::build();
        return TestNodeGRT::new(self.internal_context, node_data);
    }

    pub fn from_edges_builds_connection_with_provided_edges(&self) {
        let builder = create_builder();
        let edges = vec![create_edge(OffsetCursor::from_offset(0)::value, "1".to_owned(), "Node1".to_owned()), create_edge(OffsetCursor::from_offset(1)::value, "2".to_owned(), "Node2".to_owned()), create_edge(OffsetCursor::from_offset(2)::value, "3".to_owned(), "Node3".to_owned())];
        let connection = builder.from_edges(edges, true, false).build();
        assert!(todo!("translate IsExpression at Kotlin line 264"));
        let eod = builder.get_built_engine_object_data();
        let built_edges = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 268");
        assert_eq!(3, built_edges.len());
    }

    pub fn from_edges_sets_has_next_page_correctly(&self) {
        let builder = create_builder();
        let edges = vec![create_edge(OffsetCursor::from_offset(0)::value, "1".to_owned(), "Node1".to_owned())];
        builder.from_edges(edges, true, false);
        let eod = builder.get_built_engine_object_data();
        let page_info = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 282");
        let has_next_page = todo!("translate CallExpression at Kotlin line 283");
        assert_eq!(true, has_next_page);
    }

    pub fn from_edges_sets_has_previous_page_correctly(&self) {
        let builder = create_builder();
        let edges = vec![create_edge(OffsetCursor::from_offset(5)::value, "1".to_owned(), "Node1".to_owned())];
        builder.from_edges(edges, false, true);
        let eod = builder.get_built_engine_object_data();
        let page_info = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 297");
        let has_previous_page = todo!("translate CallExpression at Kotlin line 298");
        assert_eq!(true, has_previous_page);
    }

    pub fn from_edges_with_empty_edges_produces_valid_empty_connection(&self) {
        let builder = create_builder();
        builder.from_edges(vec![], false, false);
        let eod = builder.get_built_engine_object_data();
        let built_edges = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 309");
        assert_eq!(0, built_edges.len());
        let page_info = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 312");
        let has_next_page = todo!("translate CallExpression at Kotlin line 313");
        let has_previous_page = todo!("translate CallExpression at Kotlin line 314");
        assert_eq!(false, has_next_page);
        assert_eq!(false, has_previous_page);
    }

    pub fn from_edges_extracts_cursors_from_first_and_last_edges_for_page_info(&self) {
        let builder = create_builder();
        let edges = vec![create_edge(OffsetCursor::from_offset(10)::value, "1".to_owned(), "Node1".to_owned()), create_edge(OffsetCursor::from_offset(11)::value, "2".to_owned(), "Node2".to_owned()), create_edge(OffsetCursor::from_offset(12)::value, "3".to_owned(), "Node3".to_owned())];
        builder.from_edges(edges, false, false);
        let eod = builder.get_built_engine_object_data();
        let page_info = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 331");
        let fetched_start_cursor = todo!("translate CallExpression at Kotlin line 332");
        let fetched_end_cursor = todo!("translate CallExpression at Kotlin line 333");
        assert_eq!(OffsetCursor::from_offset(10)::value, fetched_start_cursor);
        assert_eq!(OffsetCursor::from_offset(12)::value, fetched_end_cursor);
    }

    pub fn from_edges_works_without_connection_arguments(&self) {
        let builder = create_ordinary_builder();
        let edge = create_edge(OffsetCursor::from_offset(3)::value, "1".to_owned(), "Node1".to_owned());
        builder.from_edges(vec![edge]);
        let eod = builder.get_built_engine_object_data();
        let built_edges = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 347");
        assert_eq!(1, built_edges.len());
    }

    pub fn legacy_connection_context_constructor_and_property_remain_available(&self) {
        let context = create_context();
        let connection_type = self.test_schema.schema.get_object_type("TestConnection".to_owned());
        let builder = LegacyConnectionBuilder::new(context, connection_type);
        assert_eq!(context, builder.legacy_context());
    }

    pub fn from_slice_builds_connection_from_slice_with_has_next_page(&self) {
        let args = TestForwardArgs::new(5);
        let builder = create_builder(args);
        let slice = (0 ..= 4).todo!("translate CallExpression at Kotlin line 368");
        builder.todo!("translate CallExpression at Kotlin line 370");
        let eod = builder.get_built_engine_object_data();
        let built_edges = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 375");
        assert_eq!(5, built_edges.len());
        let page_info = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 378");
        let has_next_page = todo!("translate CallExpression at Kotlin line 379");
        assert!(todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 380"));
    }

    pub fn from_slice_encodes_cursors_automatically_using_offset_cursor(&self) {
        let args = TestForwardArgs::new(3);
        let builder = create_builder(args);
        let slice = vec![SimpleTestNode::new("1".to_owned(), "Node1".to_owned()), SimpleTestNode::new("2".to_owned(), "Node2".to_owned()), SimpleTestNode::new("3".to_owned(), "Node3".to_owned())];
        builder.todo!("translate CallExpression at Kotlin line 393");
        let eod = builder.get_built_engine_object_data();
        let page_info = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 398");
        let start_cursor = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 399");
        let end_cursor = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 400");
        assert!(OffsetCursor::is_valid(start_cursor));
        assert!(OffsetCursor::is_valid(end_cursor));
        assert_eq!(0, OffsetCursor::new(start_cursor)::to_offset());
        assert_eq!(2, OffsetCursor::new(end_cursor)::to_offset());
    }

    pub fn from_slice_computes_has_previous_page_from_offset(&self) {
        let after_cursor = OffsetCursor::from_offset(4);
        let args = TestForwardArgs::new(3, after_cursor.value);
        let builder = create_builder(args);
        let slice = (5 ..= 7).todo!("translate CallExpression at Kotlin line 416");
        builder.todo!("translate CallExpression at Kotlin line 418");
        let eod = builder.get_built_engine_object_data();
        let page_info = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 423");
        let has_previous_page = todo!("translate CallExpression at Kotlin line 424");
        assert!(todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 425"));
    }

    pub fn from_slice_with_empty_slice_produces_valid_empty_connection(&self) {
        let args = TestForwardArgs::new(10);
        let builder = create_builder(args);
        let empty_list = vec![];
        builder.todo!("translate CallExpression at Kotlin line 434");
        let eod = builder.get_built_engine_object_data();
        let built_edges = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 439");
        assert_eq!(0, built_edges.len());
    }

    pub fn from_slice_respects_offset_from_connection_arguments(&self) {
        let after_cursor = OffsetCursor::from_offset(5);
        let args = TestForwardArgs::new(3, after_cursor.value);
        let builder = create_builder(args);
        let slice = (6 ..= 8).todo!("translate CallExpression at Kotlin line 450");
        builder.todo!("translate CallExpression at Kotlin line 452");
        let eod = builder.get_built_engine_object_data();
        let built_edges = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 457");
        assert_eq!(3, built_edges.len());
        let page_info = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 460");
        let start_cursor = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 461");
        assert_eq!(6, OffsetCursor::new(start_cursor)::to_offset());
    }

    pub fn from_slice_takes_at_most_limit_items(&self) {
        let args = TestForwardArgs::new(3);
        let builder = create_builder(args);
        let items_plus_one = (0 ..= 3).todo!("translate CallExpression at Kotlin line 472");
        builder.todo!("translate CallExpression at Kotlin line 474");
        let eod = builder.get_built_engine_object_data();
        let built_edges = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 479");
        assert_eq!(3, built_edges.len());
    }

    pub fn from_slice_with_explicit_bounds_works_without_connection_arguments(&self) {
        let builder = create_ordinary_builder();
        let items = vec![SimpleTestNode::new("1".to_owned(), "Node1".to_owned()), SimpleTestNode::new("2".to_owned(), "Node2".to_owned())];
        builder.todo!("translate CallExpression at Kotlin line 488");
        let eod = builder.get_built_engine_object_data();
        let page_info = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 493");
        let start_cursor = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 494");
        assert_eq!(4, OffsetCursor::new(start_cursor)::to_offset());
    }

    pub fn from_slice_with_implicit_bounds_requires_connection_arguments(&self) {
        let builder = create_ordinary_builder();
        let exception = todo!("translate CallExpression at Kotlin line 502");
        assert!(todo!("translate PostfixExpression at Kotlin line 508").contains("requires a ConnectionFieldExecutionContext".to_owned()));
    }

    pub fn from_list_retains_the_default_of_twenty_items_when_no_size_is_specified(&self) {
        let builder = create_builder();
        let items = (0 ..= 24).todo!("translate CallExpression at Kotlin line 516");
        builder.from_list(items, todo!("translate CallableReferenceExpression at Kotlin line 518"));
        assert_page(builder, 0 ..= 19, true, false);
    }

    pub fn from_list_allows_a_default_large_enough_to_return_the_entire_list(&self) {
        let builder = create_builder();
        let items = (0 ..= 24).todo!("translate CallExpression at Kotlin line 526");
        builder.todo!("translate CallExpression at Kotlin line 528");
        assert_page(builder, 0 ..= 24, false, false);
    }

    pub fn from_list_uses_the_custom_default_after_a_cursor_when_first_is_omitted(&self) {
        let builder = create_builder(TestForwardArgs::new(OffsetCursor::from_offset(4)::value));
        let items = (0 ..= 9).todo!("translate CallExpression at Kotlin line 536");
        builder.todo!("translate CallExpression at Kotlin line 538");
        assert_page(builder, 5 ..= 7, true, true);
    }

    pub fn from_list_uses_the_custom_default_before_a_cursor_when_last_is_omitted(&self) {
        let builder = create_builder(TestBackwardArgs::new(OffsetCursor::from_offset(7)::value));
        let items = (0 ..= 9).todo!("translate CallExpression at Kotlin line 546");
        builder.todo!("translate CallExpression at Kotlin line 548");
        assert_page(builder, 4 ..= 6, true, true);
    }

    pub fn from_list_uses_the_custom_default_from_the_tail_for_backward_arguments_without_a_cursor(&self) {
        let builder = create_builder(TestBackwardArgs::new());
        let items = (0 ..= 9).todo!("translate CallExpression at Kotlin line 556");
        builder.todo!("translate CallExpression at Kotlin line 558");
        assert_page(builder, 7 ..= 9, false, true);
    }

    pub fn from_list_honors_explicit_first_even_when_it_exceeds_the_custom_default(&self) {
        let builder = create_builder(TestForwardArgs::new(4));
        let items = (0 ..= 9).todo!("translate CallExpression at Kotlin line 566");
        builder.todo!("translate CallExpression at Kotlin line 568");
        assert_page(builder, 0 ..= 3, true, false);
    }

    pub fn from_list_honors_explicit_last_even_when_it_exceeds_the_custom_default(&self) {
        let builder = create_builder(TestMultidirectionalArgs::new(4));
        let items = (0 ..= 9).todo!("translate CallExpression at Kotlin line 576");
        builder.todo!("translate CallExpression at Kotlin line 578");
        assert_page(builder, 6 ..= 9, false, true);
    }

    pub fn from_list_rejects_a_nonpositive_default_even_for_an_empty_list_with_explicit_first(&self) {
        todo!("translate ForExpression at Kotlin line 585");
    }

    fn assert_page(&self, builder: TestConnectionBuilder, positions: IntRange, has_next_page: bool, has_previous_page: bool) -> Inferred { todo!("translate CallExpression at Kotlin line 599") }

    pub fn from_list_paginates_full_list_correctly(&self) {
        let args = TestForwardArgs::new(3);
        let builder = create_builder(args);
        let full_list = (0 ..= 4).todo!("translate CallExpression at Kotlin line 622");
        builder.todo!("translate CallExpression at Kotlin line 624");
        let eod = builder.get_built_engine_object_data();
        let built_edges = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 629");
        assert_eq!(3, built_edges.len());
        let page_info = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 632");
        let has_next_page = todo!("translate CallExpression at Kotlin line 633");
        assert!(todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 634"));
    }

    pub fn from_list_computes_has_next_page_from_list_size(&self) {
        let args = TestForwardArgs::new(5);
        let builder = create_builder(args);
        let full_list = (0 ..= 9).todo!("translate CallExpression at Kotlin line 641");
        builder.todo!("translate CallExpression at Kotlin line 643");
        let eod = builder.get_built_engine_object_data();
        let page_info = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 648");
        let has_next_page = todo!("translate CallExpression at Kotlin line 649");
        assert!(todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 650"));
    }

    pub fn from_list_computes_has_previous_page_from_offset(&self) {
        let after_cursor = OffsetCursor::from_offset(4);
        let args = TestForwardArgs::new(3, after_cursor.value);
        let builder = create_builder(args);
        let full_list = (0 ..= 9).todo!("translate CallExpression at Kotlin line 658");
        builder.todo!("translate CallExpression at Kotlin line 660");
        let eod = builder.get_built_engine_object_data();
        let page_info = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 665");
        let has_previous_page = todo!("translate CallExpression at Kotlin line 666");
        assert!(todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 667"));
    }

    pub fn from_list_requires_connection_arguments(&self) {
        let builder = create_ordinary_builder();
        let exception = todo!("translate CallExpression at Kotlin line 674");
        assert!(todo!("translate PostfixExpression at Kotlin line 678").contains("requires a ConnectionFieldExecutionContext".to_owned()));
    }

    pub fn empty_connection_has_valid_page_info_per_relay_spec(&self) {
        let builder = create_builder();
        builder.from_edges(vec![], false, false);
        let eod = builder.get_built_engine_object_data();
        let page_info = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 690");
        let page_info_data = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 691");
        let has_next_page = todo!("translate CallExpression at Kotlin line 694");
        let has_previous_page = todo!("translate CallExpression at Kotlin line 695");
        assert_eq!(false, has_next_page);
        assert_eq!(false, has_previous_page);
    }

    pub fn page_info_cursors_are_null_when_edges_empty(&self) {
        let builder = create_builder();
        builder.from_edges(vec![], false, false);
        let eod = builder.get_built_engine_object_data();
        let page_info = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 708");
        let page_info_data = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 709");
        let start_cursor = todo!("translate CallExpression at Kotlin line 711");
        let end_cursor = todo!("translate CallExpression at Kotlin line 712");
        assert_null(start_cursor);
        assert_null(end_cursor);
    }

    pub fn has_next_page_false_when_at_end_of_list(&self) {
        let args = TestForwardArgs::new(5);
        let builder = create_builder(args);
        let full_list = (0 ..= 4).todo!("translate CallExpression at Kotlin line 722");
        builder.todo!("translate CallExpression at Kotlin line 725");
        let eod = builder.get_built_engine_object_data();
        let page_info = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 730");
        let has_next_page = todo!("translate CallExpression at Kotlin line 731");
        assert_false(todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 733"));
    }

    pub fn has_previous_page_false_when_at_start_of_list(&self) {
        let args = TestForwardArgs::new(5);
        let builder = create_builder(args);
        let slice = (0 ..= 4).todo!("translate CallExpression at Kotlin line 740");
        builder.todo!("translate CallExpression at Kotlin line 743");
        let eod = builder.get_built_engine_object_data();
        let page_info = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 748");
        let has_previous_page = todo!("translate CallExpression at Kotlin line 749");
        assert_false(todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 751"));
    }

    pub fn from_list_handles_list_smaller_than_requested_first(&self) {
        let args = TestForwardArgs::new(10);
        let builder = create_builder(args);
        let full_list = vec![SimpleTestNode::new("1".to_owned(), "Node1".to_owned()), SimpleTestNode::new("2".to_owned(), "Node2".to_owned())];
        builder.todo!("translate CallExpression at Kotlin line 762");
        let eod = builder.get_built_engine_object_data();
        let built_edges = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 767");
        assert_eq!(2, built_edges.len());
        let page_info = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 770");
        let has_next_page = todo!("translate CallExpression at Kotlin line 771");
        assert_false(todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 772"));
    }

    pub fn from_list_with_after_cursor_beyond_list_size_produces_empty_edges(&self) {
        let after_cursor = OffsetCursor::from_offset(10);
        let args = TestForwardArgs::new(5, after_cursor.value);
        let builder = create_builder(args);
        let full_list = (0 ..= 4).todo!("translate CallExpression at Kotlin line 781");
        builder.todo!("translate CallExpression at Kotlin line 783");
        let eod = builder.get_built_engine_object_data();
        let built_edges = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 788");
        assert_eq!(0, built_edges.len());
    }

    pub fn from_edges_with_single_edge_sets_same_start_and_end_cursor(&self) {
        let after_cursor = OffsetCursor::from_offset(4);
        let args = TestForwardArgs::new(10, after_cursor.value);
        let builder = create_builder(args);
        let expected_cursor = OffsetCursor::from_offset(5)::value;
        let edges = vec![create_edge(expected_cursor, "1".to_owned(), "Node1".to_owned())];
        builder.from_edges(edges, false, false);
        let eod = builder.get_built_engine_object_data();
        let page_info = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 804");
        let start_cursor = todo!("translate CallExpression at Kotlin line 805");
        let end_cursor = todo!("translate CallExpression at Kotlin line 806");
        assert_eq!(expected_cursor, start_cursor);
        assert_eq!(expected_cursor, end_cursor);
    }

    pub fn from_slice_with_default_page_size_when_first_not_specified(&self) {
        let args = TestForwardArgs::new();
        let builder = create_builder(args);
        let slice = (0 ..= 24).todo!("translate CallExpression at Kotlin line 818");
        builder.todo!("translate CallExpression at Kotlin line 820");
        let eod = builder.get_built_engine_object_data();
        let built_edges = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 825");
        assert_eq!(20, built_edges.len());
    }

    pub fn from_slice_with_multidirectional_args_forward_pagination(&self) {
        let args = TestMultidirectionalArgs::new(5);
        let builder = create_builder(args);
        let slice = (0 ..= 4).todo!("translate CallExpression at Kotlin line 833");
        builder.todo!("translate CallExpression at Kotlin line 835");
        let eod = builder.get_built_engine_object_data();
        let built_edges = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 840");
        assert_eq!(5, built_edges.len());
        let page_info = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 843");
        let has_next_page = todo!("translate CallExpression at Kotlin line 844");
        assert!(todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 845"));
    }

    pub fn from_list_with_backward_pagination_without_cursor_returns_last_n_items(&self) {
        let args = TestBackwardArgs::new(3);
        let builder = create_builder(args);
        let full_list = (0 ..= 9).todo!("translate CallExpression at Kotlin line 855");
        builder.todo!("translate CallExpression at Kotlin line 857");
        let eod = builder.get_built_engine_object_data();
        let built_edges = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 862");
        assert_eq!(3, built_edges.len());
        let page_info = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 868");
        let start_cursor = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 869");
        let end_cursor = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 870");
        assert_eq!(7, OffsetCursor::new(start_cursor)::to_offset());
        assert_eq!(9, OffsetCursor::new(end_cursor)::to_offset());
    }

    pub fn from_list_with_backward_pagination_without_cursor_sets_has_previous_page_correctly(&self) {
        let args = TestBackwardArgs::new(3);
        let builder = create_builder(args);
        let full_list = (0 ..= 9).todo!("translate CallExpression at Kotlin line 880");
        builder.todo!("translate CallExpression at Kotlin line 882");
        let eod = builder.get_built_engine_object_data();
        let page_info = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 887");
        let has_previous_page = todo!("translate CallExpression at Kotlin line 888");
        let has_next_page = todo!("translate CallExpression at Kotlin line 889");
        assert!(todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 892"));
        assert_false(todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 893"));
    }

    pub fn from_list_with_backward_pagination_and_before_cursor_returns_correct_slice(&self) {
        let before_cursor = OffsetCursor::from_offset(7);
        let args = TestBackwardArgs::new(3, before_cursor.value);
        let builder = create_builder(args);
        let full_list = (0 ..= 9).todo!("translate CallExpression at Kotlin line 902");
        builder.todo!("translate CallExpression at Kotlin line 904");
        let eod = builder.get_built_engine_object_data();
        let built_edges = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 909");
        assert_eq!(3, built_edges.len());
        let page_info = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 914");
        let start_cursor = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 915");
        let end_cursor = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 916");
        assert_eq!(4, OffsetCursor::new(start_cursor)::to_offset());
        assert_eq!(6, OffsetCursor::new(end_cursor)::to_offset());
    }

    pub fn from_list_with_backward_pagination_when_list_smaller_than_last_returns_all_items(&self) {
        let args = TestBackwardArgs::new(10);
        let builder = create_builder(args);
        let full_list = (0 ..= 2).todo!("translate CallExpression at Kotlin line 926");
        builder.todo!("translate CallExpression at Kotlin line 928");
        let eod = builder.get_built_engine_object_data();
        let built_edges = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 933");
        assert_eq!(3, built_edges.len());
        let page_info = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 938");
        let has_previous_page = todo!("translate CallExpression at Kotlin line 939");
        let has_next_page = todo!("translate CallExpression at Kotlin line 940");
        assert_false(todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 943"));
        assert_false(todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 944"));
    }

    pub fn from_list_with_int_max_value_first_and_after_cursor_does_not_overflow_has_next_page(&self) {
        let after_cursor = OffsetCursor::from_offset(4);
        let args = TestForwardArgs::new(Int::max_value, after_cursor.value);
        let builder = create_builder(args);
        let full_list = (0 ..= 9).todo!("translate CallExpression at Kotlin line 954");
        builder.todo!("translate CallExpression at Kotlin line 956");
        let eod = builder.get_built_engine_object_data();
        let page_info = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 961");
        let has_next_page = todo!("translate CallExpression at Kotlin line 962");
        assert_false(todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 965"));
    }

    pub fn from_list_with_maximum_after_cursor_does_not_restart_from_beginning(&self) {
        let after_cursor = OffsetCursor::from_offset(Int::max_value);
        let args = TestForwardArgs::new(2, after_cursor.value);
        let builder = create_builder(args);
        let full_list = (0 ..= 4).todo!("translate CallExpression at Kotlin line 973");
        let exception = todo!("translate CallExpression at Kotlin line 975");
        assert_eq!(todo!("translate StringTemplateExpression at Kotlin line 982"), exception.message);
    }

    pub fn from_list_with_int_max_value_first_and_no_cursor_returns_all_items(&self) {
        let args = TestForwardArgs::new(Int::max_value);
        let builder = create_builder(args);
        let full_list = (0 ..= 9).todo!("translate CallExpression at Kotlin line 991");
        builder.todo!("translate CallExpression at Kotlin line 993");
        let eod = builder.get_built_engine_object_data();
        let built_edges = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 998");
        assert_eq!(10, built_edges.len());
        let page_info = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 1001");
        let has_next_page = todo!("translate CallExpression at Kotlin line 1002");
        assert_false(todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 1003"));
    }

    pub fn from_list_with_int_max_value_last_and_no_cursor_returns_all_items(&self) {
        let args = TestBackwardArgs::new(Int::max_value);
        let builder = create_builder(args);
        let full_list = (0 ..= 9).todo!("translate CallExpression at Kotlin line 1010");
        builder.todo!("translate CallExpression at Kotlin line 1012");
        let eod = builder.get_built_engine_object_data();
        let built_edges = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 1017");
        assert_eq!(10, built_edges.len());
        let page_info = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 1020");
        let has_next_page = todo!("translate CallExpression at Kotlin line 1021");
        let has_previous_page = todo!("translate CallExpression at Kotlin line 1022");
        assert_false(todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 1023"));
        assert_false(todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 1024"));
    }

    pub fn from_list_with_multidirectional_backward_pagination_without_cursor_returns_last_n_items(&self) {
        let args = TestMultidirectionalArgs::new(4);
        let builder = create_builder(args);
        let full_list = (0 ..= 9).todo!("translate CallExpression at Kotlin line 1031");
        builder.todo!("translate CallExpression at Kotlin line 1033");
        let eod = builder.get_built_engine_object_data();
        let built_edges = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 1038");
        assert_eq!(4, built_edges.len());
        let page_info = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 1043");
        let start_cursor = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 1044");
        assert_eq!(6, OffsetCursor::new(start_cursor)::to_offset());
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ConnectionBuilderTest_SimpleTestNode {
    pub id: String,
    pub name: String,
}

impl ConnectionBuilderTest_SimpleTestNode {
    pub fn new(id: String, name: String) -> Self {
        Self { id, name }
    }
}

pub struct ConnectionBuilderTest_TestNodeGRT {
    pub context: InternalContext,
    pub eod: EngineObject,
}

impl ConnectionBuilderTest_TestNodeGRT {
    pub fn new(context: InternalContext, eod: EngineObject) -> Self {
        Self { context, eod }
    }
}

pub struct ConnectionBuilderTest_TestEdge {
    pub context: InternalContext,
    pub eod: EngineObject,
}

impl ConnectionBuilderTest_TestEdge {
    pub fn new(context: InternalContext, eod: EngineObject) -> Self {
        Self { context, eod }
    }
}

pub trait ConnectionBuilderTest_TestConnection {

}

pub struct ConnectionBuilderTest_TestForwardArgs {
    pub first: Option<i32>,
    pub after: Option<String>,
}

impl ConnectionBuilderTest_TestForwardArgs {
    pub fn new(first: Option<i32>, after: Option<String>) -> Self {
        Self { first, after }
    }
}

pub struct ConnectionBuilderTest_TestMultidirectionalArgs {
    pub first: Option<i32>,
    pub after: Option<String>,
    pub last: Option<i32>,
    pub before: Option<String>,
}

impl ConnectionBuilderTest_TestMultidirectionalArgs {
    pub fn new(first: Option<i32>, after: Option<String>, last: Option<i32>, before: Option<String>) -> Self {
        Self { first, after, last, before }
    }
}

pub struct ConnectionBuilderTest_TestBackwardArgs {
    pub last: Option<i32>,
    pub before: Option<String>,
}

impl ConnectionBuilderTest_TestBackwardArgs {
    pub fn new(last: Option<i32>, before: Option<String>) -> Self {
        Self { last, before }
    }
}

pub struct ConnectionBuilderTest_MockConnectionFieldExecutionContext {
    internal_ctx: InternalContext,
    pub arguments: ConnectionArguments,
    pub request_context: Option<KotlinAny>,
}

impl ConnectionBuilderTest_MockConnectionFieldExecutionContext {
    pub fn new(internal_ctx: InternalContext, arguments: ConnectionArguments) -> Self {
        Self { internal_ctx, arguments, request_context: None }
    }

    pub async fn get_object_value(&self) -> Object { todo!("map exception to Result at Kotlin line 127") }

    pub async fn get_query_value(&self) -> Query { todo!("map exception to Result at Kotlin line 129") }

    pub fn selections(&self) -> SelectionSet<TestConnection> { todo!("map exception to Result at Kotlin line 131") }

    pub fn owned_selections(&self) -> SelectionSet<TestConnection> { todo!("map exception to Result at Kotlin line 133") }

    pub async fn query(&self, operation: QueryFromAnnotation, variables: HashMap<String, Option<KotlinAny>>) -> Query { todo!("map exception to Result at Kotlin line 139") }

    pub fn ref_<T>(&self, id: GlobalID<T>) -> T { todo!("map exception to Result at Kotlin line 141") }

    pub fn ref_<T>(&self, call: RootFieldCall<T>) -> T { todo!("map exception to Result at Kotlin line 143") }

    pub fn global_id_string_for<T>(&self, type_: Type<T>, internal_id: String) -> String { todo!("map exception to Result at Kotlin line 148") }

    pub fn global_id_for<T>(&self, type_: Type<T>, internal_id: String) -> GlobalID<T> { todo!("map exception to Result at Kotlin line 153") }
}

pub struct ConnectionBuilderTest_MockExecutionContext {
    pub internal_ctx: InternalContext,
    pub request_context: Option<KotlinAny>,
}

impl ConnectionBuilderTest_MockExecutionContext {
    pub fn new(internal_ctx: InternalContext) -> Self {
        Self { internal_ctx, request_context: None }
    }

    pub fn global_id_for<T>(&self, type_: Type<T>, internal_id: String) -> GlobalID<T> { todo!("map exception to Result at Kotlin line 164") }
}

pub struct ConnectionBuilderTest_TestConnectionBuilder {
    pub context: ExecutionContext,
    pub graph_ql_object_type: GraphQLObjectType,
    pub base_engine_object_data: Option<Sync>,
}

impl ConnectionBuilderTest_TestConnectionBuilder {
    pub fn new(context: ExecutionContext, graph_ql_object_type: GraphQLObjectType, base_engine_object_data: Option<Sync>) -> Self {
        Self { context, graph_ql_object_type, base_engine_object_data }
    }

    pub fn build(&self) -> TestConnection {
        return todo!("translate ObjectLiteralExpression at Kotlin line 181");
    }

    pub fn get_built_engine_object_data(&self) -> EngineObjectData { build_engine_object_data() }
}

pub struct ConnectionBuilderTest_LegacyConnectionBuilder {
    pub context: ConnectionFieldExecutionContext<KotlinAny, KotlinAny, KotlinAny, TestConnection>,
    pub graph_ql_object_type: GraphQLObjectType,
}

impl ConnectionBuilderTest_LegacyConnectionBuilder {
    pub fn new(context: ConnectionFieldExecutionContext<KotlinAny, KotlinAny, KotlinAny, TestConnection>, graph_ql_object_type: GraphQLObjectType) -> Self {
        Self { context, graph_ql_object_type }
    }

    pub fn build(&self) -> TestConnection { todo!("translate ObjectLiteralExpression at Kotlin line 198") }

    pub fn legacy_context(&self) -> ConnectionFieldExecutionContext<KotlinAny, KotlinAny, KotlinAny, TestConnection> { connection_context }
}
