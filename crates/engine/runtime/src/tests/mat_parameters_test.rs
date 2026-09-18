// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/MatParametersTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::resolution_policy::ResolutionPolicy;
use vd_engine_api::resolved_engine_object_data::ResolvedEngineObjectData;
use vd_engine_api::materialized_field_value_reader::MaterializedFieldValueReader;
use crate::has_resolver::HasResolver;
use crate::mat_source::MatSource;
use crate::object_engine_result_impl::ObjectEngineResultImpl;
use crate::key_tree::KeyTree;
use crate::key_tree::KeyTreeFilter;
use crate::ledger_reader::LedgerReader;
use crate::mat::Mat;
use crate::mat_ledger::MatLedger;
use crate::mat_path::MatPath;
use crate::mat_result::MatResult;
use crate::object_engine_result::ObjectEngineResult;
use vd_shared_graphql::value_extensions::raw_value;

// Kotlin line 36
pub struct MatParametersTest {

}

impl MatParametersTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn ledger_source_is_retained(&self) {
        let parameters = mk_execution_parameters("extend type Query { x:Int }".to_owned(), todo!("translate BinaryExpression at Kotlin line 41"), "{ x }".to_owned());
        let ledger = MatLedgerImpl::new(Mat::null, MaterializedFieldValueReader::default);
        let result = create_at_root(parameters, ledger);
        assert_same(ledger, result.ledger);
    }

    pub fn ledger_source_filters_requested_shape(&self) {
        let parameters = mk_execution_parameters("extend type Query { x:Int y:Int }".to_owned(), todo!("translate BinaryExpression at Kotlin line 58"), "{ x }".to_owned());
        let result = create_at_root(parameters, KeyTree::todo!("translate CallExpression at Kotlin line 64"), todo!("translate LambdaExpression at Kotlin line 68"));
        assert_eq!(KeyTree::todo!("translate CallExpression at Kotlin line 72"), result.requested_shape);
    }

    pub fn parameters_for_a_standard_object_are_created_without_suspending(&self) { todo!("translate CallExpression at Kotlin line 81") }

    pub fn parameters_for_a_parent_managed_object_need_the_ledger_s_coverage(&self) {
        let parameters = mk_execution_parameters("extend type Query { x:Int }".to_owned(), todo!("translate BinaryExpression at Kotlin line 105"), "{ x }".to_owned());
        let query_type = parameters.engine_execution_context.active_schema.schema.query_type;
        let object_result = ObjectEngineResultImpl::new_for_type(query_type, MatSource::Ledger::new(MatLedgerImpl::new(Mat::null, MaterializedFieldValueReader::default), ResolutionPolicy::parent_managed));
        let requested = KeyTree::todo!("translate CallExpression at Kotlin line 117");
        assert_null(MatParameters::create_without_suspending(object_result, requested, parameters));
    }

    pub fn covered_parent_managed_objects_do_not_inspect_returned_coverage(&self) {
        let parameters = mk_execution_parameters("extend type Query { x:Int }".to_owned(), todo!("translate BinaryExpression at Kotlin line 127"), "{ x }".to_owned());
        let query_type = parameters.engine_execution_context.active_schema.schema.query_type;
        let requested = KeyTree::todo!("translate CallExpression at Kotlin line 131");
        let ledger = MatLedgerImpl::new(Mat::null, MaterializedFieldValueReader::default);
        let mut inspections = 0;
        ledger.initialize(MatResult::new(requested, Result::success(ResolvedEngineObjectData::new(query_type, map_of(todo!("translate BinaryExpression at Kotlin line 139")))), todo!("translate LambdaExpression at Kotlin line 140")));
        let object_result = ObjectEngineResultImpl::new_for_type(query_type, MatSource::Ledger::new(ledger, ResolutionPolicy::parent_managed));
        let result = MatParameters::create_without_suspending(object_result, requested, parameters);
        assert_not_null(result);
        assert_eq!(requested, todo!("translate SafeQualifiedExpression at Kotlin line 154"));
        assert_eq!(0, inspections);
    }

    pub fn parent_managed_descendants_retain_fields_excluded_by_their_standard_backing_source(&self) { todo!("translate CallExpression at Kotlin line 160") }

    pub fn parent_managed_reads_discover_uncovered_returned_fields(&self) { todo!("translate CallExpression at Kotlin line 203") }

    pub fn ledger_source_preserves_parameters(&self) {
        let parameters = mk_execution_parameters("extend type Query { x:Int }".to_owned(), todo!("translate BinaryExpression at Kotlin line 244"), "{ x }".to_owned());
        let result = create_at_root(parameters);
        assert_same(parameters, result.parameters);
    }

    pub fn ledger_source_uses_root_path(&self) {
        let parameters = mk_execution_parameters("extend type Query { x:Int }".to_owned(), todo!("translate BinaryExpression at Kotlin line 257"), "{ x }".to_owned());
        let query_type = parameters.engine_execution_context.active_schema.schema.query_type;
        let result = create_at_root(parameters);
        assert_eq!(MatPath::new(query_type), result.path);
    }

    pub fn ledger_source_preserves_root_node_id(&self) {
        let parameters = mk_execution_parameters("extend type Query { x:Int }".to_owned(), todo!("translate BinaryExpression at Kotlin line 271"), "{ x }".to_owned());
        let result = create_at_root(parameters, "Query:1".to_owned());
        assert_eq!("Query:1".to_owned(), result.root_node_id);
    }

    pub fn unbacked_source_throws(&self) {
        let parameters = mk_execution_parameters("extend type Query { x:Int }".to_owned(), todo!("translate BinaryExpression at Kotlin line 287"), "{ x }".to_owned());
        let query_type = parameters.engine_execution_context.active_schema.schema.query_type;
        let thrown = todo!("translate CallExpression at Kotlin line 292");
        assert_eq!("MatParameters requires a ledger-backed OER, found no backing at Query".to_owned(), thrown.message);
    }

    pub fn embedded_sources_order_path_segments_from_root(&self) {
        let parameters = todo!("translate CallExpression at Kotlin line 308");
        let schema = parameters.engine_execution_context.active_schema;
        let query_type = schema.schema.query_type;
        let a_type = check_not_null(schema.schema.get_object_type("A".to_owned()));
        let b_type = check_not_null(schema.schema.get_object_type("B".to_owned()));
        let a_segment = MatPath::Segment::new(a_type, ObjectEngineResult::Key::new("a".to_owned()));
        let b_segment = MatPath::Segment::new(b_type, ObjectEngineResult::Key::new("b".to_owned()));
        let result = create_embedded(parameters, a_segment, b_segment);
        assert_eq!(MatPath::new(query_type, vec![a_segment, b_segment]), result.path);
    }

    pub fn embedded_source_wraps_terminal_shape(&self) {
        let parameters = todo!("translate CallExpression at Kotlin line 343");
        let segment = MatPath::Segment::new(parameters.current_object_engine_result.type_, ObjectEngineResult::Key::new("f".to_owned()));
        let result = create_embedded(parameters, segment, KeyTree::todo!("translate CallExpression at Kotlin line 364"));
        assert_eq!(KeyTree::todo!("translate CallExpression at Kotlin line 370"), result.requested_shape);
    }

    pub fn embedded_source_rebuilds_parameters_at_root(&self) {
        let parameters = todo!("translate CallExpression at Kotlin line 381");
        let segment = MatPath::Segment::new(parameters.current_object_engine_result.type_, ObjectEngineResult::Key::new("f".to_owned()));
        let result = create_embedded(parameters, segment);
        assert_eq!(KeyTree::todo!("translate CallExpression at Kotlin line 402"), result.parameters.query_plan.key_tree(result.parameters));
        assert_same(ExecutionOrigin::root, result.parameters.execution_origin);
    }

    pub fn embedded_source_inlines_ancestor_variable_references(&self) {
        let outer_parameters = todo!("translate CallExpression at Kotlin line 414");
        let child_plan = outer_parameters.query_plan.copy(outer_parameters.selection_set);
        let child_parameters = outer_parameters.for_child_plan(child_plan, CoercedVariables::of(map_of(todo!("translate BinaryExpression at Kotlin line 432"))), outer_parameters.target_for_child_plan(child_plan));
        let mat_params = create_embedded(child_parameters, MatPath::Segment::new(outer_parameters.current_object_engine_result.type_, ObjectEngineResult::Key::new("f".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 440")))), KeyTree::todo!("translate CallExpression at Kotlin line 442"));
        let rebuilt_field = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 447");
        assert_eq!(1, rebuilt_field.field.arguments.single().value.raw_value());
        rebuilt_field.field.collect_variable_references().should_be_empty();
    }

    pub fn embedded_source_through_a_union_field_keeps_the_member_type_condition(&self) {
        let parameters = todo!("translate CallExpression at Kotlin line 457");
        let schema = parameters.engine_execution_context.active_schema.schema;
        let result = create_embedded(parameters, MatPath::Segment::new(check_not_null(schema.get_object_type("A".to_owned())), ObjectEngineResult::Key::new("f".to_owned())), MatPath::Segment::new(check_not_null(schema.get_object_type("G".to_owned())), ObjectEngineResult::Key::new("g".to_owned())));
        assert_eq!("{f{...on A{g{x}}}}".to_owned(), AstPrinter::print_ast_compact(result.parameters.selection_set.to_ast_selection_set()));
    }

    fn create_at_root(&self, parameters: ExecutionParameters, terminal_shape: KeyTree, ledger: MatLedger, mat_filter: KeyTreeFilter, root_node_id: Option<String>) -> MatParameters {
        let query_type = parameters.engine_execution_context.active_schema.schema.query_type;
        return check_not_null(MatParameters::create_without_suspending(ObjectEngineResultImpl::new_for_type(query_type, MatSource::Ledger::new(ledger, mat_filter, root_node_id)), terminal_shape, parameters));
    }

    fn create_embedded(&self, parameters: ExecutionParameters, segments: Segment, terminal_shape: KeyTree) -> MatParameters {
        let schema = parameters.engine_execution_context.active_schema;
        let query_type = schema.schema.query_type;
        let mut object_result = ObjectEngineResultImpl::new_for_type(query_type, MatSource::Ledger::new(MatLedgerImpl::new(Mat::null, MaterializedFieldValueReader::default)));
        todo!("translate ForExpression at Kotlin line 527");
        return check_not_null(MatParameters::create_without_suspending(object_result, terminal_shape, parameters));
    }
}
