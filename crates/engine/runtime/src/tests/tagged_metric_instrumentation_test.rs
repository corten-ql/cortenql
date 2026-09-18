// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/instrumentation/TaggedMetricInstrumentationTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 24
pub struct TaggedMetricInstrumentationTest {

}

impl TaggedMetricInstrumentationTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn test_field_with_tags(&self) {
        let simple_meter_registry = SimpleMeterRegistry::new();
        let subject = TaggedMetricInstrumentation::new(simple_meter_registry);
        let state = mockk();
        let params = mockk();
        let execution_context = mockk();
        let field = mockk();
        let object_type = mockk();
        let execution_step_info = mockk();
        let parent_step_info = mockk();
        todo!("translate BinaryExpression at Kotlin line 174");
        todo!("translate BinaryExpression at Kotlin line 175");
        todo!("translate BinaryExpression at Kotlin line 176");
        todo!("translate BinaryExpression at Kotlin line 177");
        todo!("translate BinaryExpression at Kotlin line 178");
        todo!("translate BinaryExpression at Kotlin line 179");
        todo!("translate BinaryExpression at Kotlin line 180");
        todo!("translate BinaryExpression at Kotlin line 181");
        let ctx = subject.begin_field_fetching(params, state);
        todo!("translate CallExpression at Kotlin line 184");
        ctx.on_dispatched();
        ctx.on_completed(123, None);
        let meter = simple_meter_registry.meters.todo!("translate CallExpression at Kotlin line 188");
        assert_not_null(meter);
        let tags_map = todo!("translate SafeQualifiedExpression at Kotlin line 191").unwrap_or_else(|| HashMap::new());
        assert_eq!("testOperation".to_owned(), tags_map["operation_name".to_owned()]);
        assert_eq!("true".to_owned(), tags_map["success".to_owned()]);
        assert_eq!("foo.bar".to_owned(), tags_map["field".to_owned()]);
    }
}

pub struct TaggedMetricInstrumentationTest_ExecutionTest {
    pub simple_meter_registry: Inferred,
    pub subject: Inferred,
    pub state: Inferred,
    pub params: Inferred,
    pub input: Inferred,
}

impl TaggedMetricInstrumentationTest_ExecutionTest {
    pub fn new() -> Self {
        Self { simple_meter_registry: SimpleMeterRegistry::new(), subject: TaggedMetricInstrumentation::new(self.simple_meter_registry), state: mockk(), params: mockk(), input: mockk() }
    }

    pub fn setup(&self) {
        todo!("translate BinaryExpression at Kotlin line 37");
        todo!("translate BinaryExpression at Kotlin line 38");
    }

    pub fn test_begin_execute_should_emit_metric(&self) {
        let ctx = self.subject.begin_execution(self.params, self.state);
        todo!("translate CallExpression at Kotlin line 44");
        ctx.on_dispatched();
        ctx.on_completed(ExecutionResultImpl::new_execution_result()::data(123)::build(), None);
        let meter = self.simple_meter_registry.meters.todo!("translate CallExpression at Kotlin line 48");
        assert_not_null(meter);
        let tags_map = todo!("translate SafeQualifiedExpression at Kotlin line 50").unwrap_or_else(|| HashMap::new());
        assert_eq!("testOperation".to_owned(), tags_map["operation_name".to_owned()]);
        assert_eq!("true".to_owned(), tags_map["success".to_owned()]);
    }

    pub fn test_execution_with_exception_should_emit_metric_with_success_false_tag(&self) {
        let ctx = self.subject.begin_execution(self.params, self.state);
        todo!("translate CallExpression at Kotlin line 58");
        ctx.on_dispatched();
        ctx.on_completed(None, RuntimeException::new("test exception".to_owned()));
        let meter = self.simple_meter_registry.meters.todo!("translate CallExpression at Kotlin line 62");
        assert_not_null(meter);
        let tags_map = todo!("translate SafeQualifiedExpression at Kotlin line 64").unwrap_or_else(|| HashMap::new());
        assert_eq!("testOperation".to_owned(), tags_map["operation_name".to_owned()]);
        assert_eq!("false".to_owned(), tags_map["success".to_owned()]);
    }

    pub fn test_execution_without_data_should_emit_metric_with_success_false_tag(&self) {
        let ctx = self.subject.begin_execution(self.params, self.state);
        todo!("translate CallExpression at Kotlin line 72");
        ctx.on_dispatched();
        ctx.on_completed(ExecutionResultImpl::new_execution_result()::add_error(GraphqlErrorBuilder::new_error()::message("some error".to_owned())::build())::build(), None);
        let meter = self.simple_meter_registry.meters.todo!("translate CallExpression at Kotlin line 84");
        assert_not_null(meter);
        let tags_map = todo!("translate SafeQualifiedExpression at Kotlin line 86").unwrap_or_else(|| HashMap::new());
        assert_eq!("testOperation".to_owned(), tags_map["operation_name".to_owned()]);
        assert_eq!("false".to_owned(), tags_map["success".to_owned()]);
    }
}

pub struct TaggedMetricInstrumentationTest_OperationTest {
    pub simple_meter_registry: Inferred,
    pub subject: Inferred,
    pub state: Inferred,
    pub params: Inferred,
    pub execution_context: Inferred,
    pub operation_definition: Inferred,
}

impl TaggedMetricInstrumentationTest_OperationTest {
    pub fn new() -> Self {
        Self { simple_meter_registry: SimpleMeterRegistry::new(), subject: TaggedMetricInstrumentation::new(self.simple_meter_registry), state: mockk(), params: mockk(), execution_context: mockk(), operation_definition: mockk() }
    }

    pub fn setup(&self) {
        todo!("translate BinaryExpression at Kotlin line 105");
        todo!("translate BinaryExpression at Kotlin line 106");
        todo!("translate BinaryExpression at Kotlin line 107");
    }

    pub fn test_begin_execute_operation_should_emit_metric_with_success_tag(&self) {
        let ctx = self.subject.begin_execute_operation(self.params, self.state);
        todo!("translate CallExpression at Kotlin line 113");
        ctx.on_dispatched();
        ctx.on_completed(ExecutionResultImpl::new_execution_result()::data(123)::build(), None);
        let meter = self.simple_meter_registry.meters.todo!("translate CallExpression at Kotlin line 117");
        assert_not_null(meter);
        let tags_map = todo!("translate SafeQualifiedExpression at Kotlin line 119").unwrap_or_else(|| HashMap::new());
        assert_eq!("testOperation".to_owned(), tags_map["operation_name".to_owned()]);
        assert_eq!("true".to_owned(), tags_map["success".to_owned()]);
    }

    pub fn test_execute_operation_with_exception_should_emit_metric_with_success_false_tag(&self) {
        let ctx = self.subject.begin_execute_operation(self.params, self.state);
        todo!("translate CallExpression at Kotlin line 127");
        ctx.on_dispatched();
        ctx.on_completed(None, RuntimeException::new("test exception".to_owned()));
        let meter = self.simple_meter_registry.meters.todo!("translate CallExpression at Kotlin line 131");
        assert_not_null(meter);
        let tags_map = todo!("translate SafeQualifiedExpression at Kotlin line 133").unwrap_or_else(|| HashMap::new());
        assert_eq!("testOperation".to_owned(), tags_map["operation_name".to_owned()]);
        assert_eq!("false".to_owned(), tags_map["success".to_owned()]);
    }

    pub fn test_execute_operation_without_data_should_emit_metric_with_success_false_tag(&self) {
        let ctx = self.subject.begin_execute_operation(self.params, self.state);
        todo!("translate CallExpression at Kotlin line 141");
        ctx.on_dispatched();
        ctx.on_completed(ExecutionResultImpl::new_execution_result()::add_error(GraphqlErrorBuilder::new_error()::message("some error".to_owned())::build())::build(), None);
        let meter = self.simple_meter_registry.meters.todo!("translate CallExpression at Kotlin line 153");
        assert_not_null(meter);
        let tags_map = todo!("translate SafeQualifiedExpression at Kotlin line 155").unwrap_or_else(|| HashMap::new());
        assert_eq!("testOperation".to_owned(), tags_map["operation_name".to_owned()]);
        assert_eq!("false".to_owned(), tags_map["success".to_owned()]);
    }
}
