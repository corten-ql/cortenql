// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/Conformer.kt
use std::collections::{HashMap, HashSet};
use vd_shared_arbitrary::config::Config;
use vd_shared_arbitrary::arb_ext::fail_property;
use vd_shared_arbitrary::checked_arb::with_check;
use vd_shared_arbitrary::util_63014771::ExecutionInputComparator;
use vd_shared_arbitrary::graph_ql_runtime_wirings::arb_runtime_wiring;
use vd_engine_api::engine_schema::EngineSchema;

// Kotlin line 46
pub struct Conformer {
    pub schema: EngineSchema,
    pub random: RandomSource,
    fn_: Inferred,
    pub modern_recorder: Inferred,
    pub gj_recorder: Inferred,
    pub shared_document_cache: Inferred,
    pub modern_graph_ql: Inferred,
    pub gj_graph_ql: Inferred,
}

impl Conformer {
    pub fn new(schema: EngineSchema, random: RandomSource, fn_: Inferred) -> Self {
        Self { schema, random, fn_, modern_recorder: RecordingInstrumentation::new(), gj_recorder: RecordingInstrumentation::new(), shared_document_cache: DocumentCache::new(), modern_graph_ql: create_viaduct_graph_ql(schema, self.shared_document_cache, vec![self.modern_recorder]), gj_graph_ql: create_gj_graph_ql(schema, self.shared_document_cache, vec![self.gj_recorder]) }
    }

    pub fn check_all(&self, arb: Arb<ExecutionInput>, iter: i32, check_no_modern_errors: bool, check_results_equal: bool, check_fetches_equal: bool, check_instrumentations_equal: bool, extra_checks: CheckResult) {
        let check_result = mk_check_result(check_no_modern_errors, check_results_equal, check_fetches_equal, check_instrumentations_equal, extra_checks);
        todo!("translate SafeQualifiedExpression at Kotlin line 134");
    }

    pub fn check_all(&self, iter: i32, check_no_modern_errors: bool, check_results_equal: bool, check_fetches_equal: bool, check_instrumentations_equal: bool, extra_checks: CheckResult) -> Inferred { check_all(self, iter, check_no_modern_errors, check_results_equal, check_fetches_equal, check_instrumentations_equal, extra_checks) }

    pub fn check(&self, query: String, variables: HashMap<String, Option<KotlinAny>>, check_no_modern_errors: bool, check_results_equal: bool, check_fetches_equal: bool, check_instrumentations_equal: bool, graph_ql_context: GraphQLContext, extra_checks: CheckResult) {
        let input = create_execution_input(self.schema, query, variables, graph_ql_context);
        let check_result = mk_check_result(check_no_modern_errors, check_results_equal, check_fetches_equal, check_instrumentations_equal, extra_checks);
        try_check(input, check_result).get_or_throw();
    }

    fn mk_check_result(&self, check_no_modern_errors: bool, check_results_equal: bool, check_fetches_equal: bool, check_instrumentations_equal: bool, extra_checks: CheckResult) -> CheckResult { CheckResult::all(if check_no_modern_errors { CheckResult::no_modern_errors } else { CheckResult::pass }, if check_fetches_equal { CheckResult::fetches_equal } else { CheckResult::pass }, if check_results_equal { CheckResult::results_equal } else { CheckResult::pass }, if check_instrumentations_equal { CheckResult::instrumentations_equal } else { CheckResult::pass }, extra_checks) }

    fn try_check(&self, input: ExecutionInput, check_result: CheckResult) -> Result<()> { todo!("translate CallExpression at Kotlin line 208") }
}

// Kotlin line 224
#[derive(Debug, Clone, PartialEq)]
pub struct CheckCtx {
    pub execution_result: ExecutionResult,
    pub recording_instrumentation: RecordingInstrumentation,
}

impl CheckCtx {
    pub fn new(execution_result: ExecutionResult, recording_instrumentation: RecordingInstrumentation) -> Self {
        Self { execution_result, recording_instrumentation }
    }
}

// Kotlin line 226
pub trait CheckResult {

}

pub struct CheckResult_Companion {
    pub pass: CheckResult,
    pub no_modern_errors: CheckResult,
    pub results_equal: CheckResult,
    pub fetches_equal: CheckResult,
    pub instrumentations_equal: CheckResult,
    object_mapper: Inferred,
    graph_ql_error_comparator: Inferred,
}

impl CheckResult_Companion {
    pub fn new() -> Self {
        Self { pass: todo!("translate CallExpression at Kotlin line 241"), no_modern_errors: todo!("translate CallExpression at Kotlin line 244"), results_equal: todo!("translate CallExpression at Kotlin line 248"), fetches_equal: todo!("translate CallExpression at Kotlin line 276"), instrumentations_equal: todo!("translate CallExpression at Kotlin line 280"), object_mapper: ObjectMapper::new(), graph_ql_error_comparator: todo!("translate CallExpression at Kotlin line 287") }
    }

    pub fn all(&self, checks: CheckResult) -> CheckResult { checks.todo!("translate CallExpression at Kotlin line 303").todo!("translate CallExpression at Kotlin line 303") }
}

// Kotlin line 311
fn assert_equals_and_ordered(path: ResultPath, exp: Option<KotlinAny>, act: Option<KotlinAny>) {
    todo!("translate CallExpression at Kotlin line 321");
    todo!("translate WhenExpression at Kotlin line 324");
}

// Kotlin line 350
fn assert_data_fetches_equal(exp: Vec<DataFetchingEnvironment>, act: Vec<DataFetchingEnvironment>) {
    let exp_groups = exp.todo!("translate CallExpression at Kotlin line 354");
    let act_groups = act.todo!("translate CallExpression at Kotlin line 355");
    todo!("translate CallExpression at Kotlin line 357");
    todo!("translate CallExpression at Kotlin line 367");
    exp_groups.todo!("translate CallExpression at Kotlin line 378").keys.todo!("translate CallExpression at Kotlin line 380");
    exp.todo!("translate CallExpression at Kotlin line 389");
}

// Kotlin line 402
pub fn assert_merged_fields_equal(result_path: ResultPath, exp: MergedField, act: MergedField) {
    todo!("translate CallExpression at Kotlin line 407");
    exp.fields.zip(act.fields).todo!("translate CallExpression at Kotlin line 418");
}

// Kotlin line 436
pub fn assert_execution_step_info_equal(exp: ExecutionStepInfo, act: ExecutionStepInfo) {
    assert_eq!(exp.field == None, act.field == None);
    if exp.field != None {
        assert_merged_fields_equal(exp.path, exp.field, act.field);
        assert_eq!(exp.result_key, act.result_key);
    };
    assert_eq!(exp.path, act.path);
    assert_eq!(exp.arguments, act.arguments);
    assert_eq!(exp.has_parent(), act.has_parent());
    if exp.has_parent() {
        assert_execution_step_info_equal(exp.parent, act.parent);
    };
    assert_types_equal(exp.type_, act.type_);
    assert_eq!(exp.object_type == None, act.object_type == None);
    if exp.object_type != None {
        assert_types_equal(exp.object_type, act.object_type);
    };
    assert_types_equal(exp.unwrapped_non_null_type, act.unwrapped_non_null_type);
    assert_same(exp.field_definition, act.field_definition);
    assert_eq!(exp.is_list_type, act.is_list_type);
    assert_eq!(exp.is_non_null_type, act.is_non_null_type);
}

// Kotlin line 464
pub fn assert_types_equal(exp: GraphQLType, act: GraphQLType) {
    todo!("translate WhenExpression at Kotlin line 468");
}

// Kotlin line 481
pub fn assert_nodes_equal(exp: Node<KotlinAny>, act: Node<KotlinAny>) {
    assert_eq!(AstPrinter::print_ast(exp), AstPrinter::print_ast(act));
}

// Kotlin line 488
pub fn assert_instrumentation_events_equal(exp: RecordingInstrumentation, act: RecordingInstrumentation) {
    todo!("translate CallExpression at Kotlin line 499");
    exp.field_execution_contexts.zip(act.field_execution_contexts).todo!("translate CallExpression at Kotlin line 502");
    todo!("translate CallExpression at Kotlin line 506");
    exp.field_fetching_contexts.zip(act.field_fetching_contexts).todo!("translate CallExpression at Kotlin line 509");
    todo!("translate CallExpression at Kotlin line 513");
    exp.field_completion_contexts.zip(act.field_completion_contexts).todo!("translate CallExpression at Kotlin line 516");
    todo!("translate CallExpression at Kotlin line 520");
    exp.field_list_completion_contexts.zip(act.field_list_completion_contexts).todo!("translate CallExpression at Kotlin line 523");
}

// Kotlin line 528
pub fn assert_instrumentation_contexts_equal<T>(exp: RecordingInstrumentationContext<T>, act: RecordingInstrumentationContext<T>, relaxed: bool) {
    if relaxed {
        if exp.on_dispatched_called.get() {
            assert_eq!(exp.on_dispatched_called.get(), act.on_dispatched_called.get());
        };
    } else {
        assert_eq!(exp.on_dispatched_called.get(), act.on_dispatched_called.get());
    };
    assert_eq!(exp.on_completed_called.get(), act.on_completed_called.get());
    assert_eq!(exp.completed_exception, act.completed_exception);
}
