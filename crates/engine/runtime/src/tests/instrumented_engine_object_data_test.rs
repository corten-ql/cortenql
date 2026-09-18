// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/instrumentation/resolver/InstrumentedEngineObjectDataTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_object_data::EngineObjectData;

// Kotlin line 19
pub struct InstrumentedEngineObjectDataTest {
    test_graph_ql_object_type: Inferred,
}

impl InstrumentedEngineObjectDataTest {
    pub fn new() -> Self {
        Self { test_graph_ql_object_type: GraphQLObjectType::new_object()::name("TestType".to_owned())::build() }
    }
}

pub struct InstrumentedEngineObjectDataTest_SyncTests {

}

impl InstrumentedEngineObjectDataTest_SyncTests {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn get_calls_instrumentation_during_execution(&self) {
        let mock_engine_object_data: Sync = mockk();
        let instrumentation = RecordingResolverInstrumentation::new();
        let state = instrumentation.create_instrumentation_state(mockk());
        let selection = "testField".to_owned();
        let expected_result = "testValue".to_owned();
        todo!("translate BinaryExpression at Kotlin line 34");
        todo!("translate BinaryExpression at Kotlin line 35");
        let test_class = InstrumentedEngineObjectData::Sync::new(mock_engine_object_data, instrumentation, state);
        let result = test_class.get(selection);
        assert_eq!(expected_result, result);
        assert_eq!(1, instrumentation.sync_fetch_selection_contexts.len());
        let context = instrumentation.sync_fetch_selection_contexts.first();
        assert_eq!(selection, context.parameters.selection);
        assert_eq!("TestType".to_owned(), context.parameters.parent_type_name);
        assert_eq!(expected_result, context.result);
        assert_null(context.error);
    }

    pub fn get_or_null_calls_instrumentation_during_execution(&self) {
        let mock_engine_object_data: Sync = mockk();
        let instrumentation = RecordingResolverInstrumentation::new();
        let state = instrumentation.create_instrumentation_state(mockk());
        let selection = "testField".to_owned();
        todo!("translate BinaryExpression at Kotlin line 59");
        todo!("translate BinaryExpression at Kotlin line 60");
        let test_class = InstrumentedEngineObjectData::Sync::new(mock_engine_object_data, instrumentation, state);
        let result_or_null = test_class.get_or_null(selection);
        assert_null(result_or_null);
        assert_eq!(1, instrumentation.sync_fetch_selection_contexts.len());
        let context = instrumentation.sync_fetch_selection_contexts.first();
        assert_eq!(selection, context.parameters.selection);
        assert_null(context.result);
        assert_null(context.error);
    }

    pub fn is_present_delegates_without_instrumenting_a_selection_read(&self) {
        let mock_engine_object_data: Sync = mockk();
        let instrumentation = RecordingResolverInstrumentation::new();
        let state = instrumentation.create_instrumentation_state(mockk());
        todo!("translate BinaryExpression at Kotlin line 80");
        let test_class = InstrumentedEngineObjectData::Sync::new(mock_engine_object_data, instrumentation, state);
        assert!(test_class.is_present("testField".to_owned()));
        assert!(instrumentation.sync_fetch_selection_contexts.is_empty());
    }

    pub fn get_propagates_instrumentation_exceptions(&self) {
        let mock_engine_object_data: Sync = mockk();
        let instrumentation = ThrowingResolverInstrumentation::new(true);
        let state = instrumentation.create_instrumentation_state(mockk());
        todo!("translate BinaryExpression at Kotlin line 96");
        let test_class = InstrumentedEngineObjectData::Sync::new(mock_engine_object_data, instrumentation, state);
        todo!("translate CallExpression at Kotlin line 99");
    }

    pub fn get_propagates_get_exceptions(&self) {
        let mock_engine_object_data: Sync = mockk();
        let instrumentation = RecordingResolverInstrumentation::new();
        let state = instrumentation.create_instrumentation_state(mockk());
        let selection = "testField".to_owned();
        let get_exception = RuntimeException::new("Get failed".to_owned());
        todo!("translate BinaryExpression at Kotlin line 112");
        todo!("translate BinaryExpression at Kotlin line 113");
        let test_class = InstrumentedEngineObjectData::Sync::new(mock_engine_object_data, instrumentation, state);
        let thrown = todo!("translate CallExpression at Kotlin line 117");
        assert_same(get_exception, thrown);
        assert_eq!(1, instrumentation.sync_fetch_selection_contexts.len());
        let context = instrumentation.sync_fetch_selection_contexts.first();
        assert_null(context.result);
        assert_same(get_exception, context.error);
    }

    pub fn get_wraps_returned_sync_engine_object_data_with_instrumentation(&self) {
        let nested_engine_object_data: Sync = mockk();
        let mock_engine_object_data: Sync = mockk();
        let instrumentation = RecordingResolverInstrumentation::new();
        let state = instrumentation.create_instrumentation_state(mockk());
        todo!("translate BinaryExpression at Kotlin line 135");
        todo!("translate BinaryExpression at Kotlin line 136");
        todo!("translate BinaryExpression at Kotlin line 137");
        let test_class = InstrumentedEngineObjectData::Sync::new(mock_engine_object_data, instrumentation, state);
        let result = test_class.get("nestedField".to_owned());
        result.should_be_instance_of();
        assert_same(nested_engine_object_data, result.engine_object_data);
    }

    pub fn get_wraps_sync_engine_object_data_values_inside_a_list(&self) {
        let nested_engine_object_data: Sync = mockk();
        let mock_engine_object_data: Sync = mockk();
        let instrumentation = RecordingResolverInstrumentation::new();
        let state = instrumentation.create_instrumentation_state(mockk());
        todo!("translate BinaryExpression at Kotlin line 154");
        todo!("translate BinaryExpression at Kotlin line 155");
        todo!("translate BinaryExpression at Kotlin line 156");
        let test_class = InstrumentedEngineObjectData::Sync::new(mock_engine_object_data, instrumentation, state);
        let result = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 160");
        assert_eq!(1, result.len());
        result[0].should_be_instance_of();
        assert_same(nested_engine_object_data, (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 164")).engine_object_data);
    }

    pub fn get_returns_original_list_unchanged_when_no_elements_need_wrapping(&self) {
        let mock_engine_object_data: Sync = mockk();
        let instrumentation = RecordingResolverInstrumentation::new();
        let state = instrumentation.create_instrumentation_state(mockk());
        let scalar_list = vec!["a".to_owned(), "b".to_owned(), "c".to_owned()];
        todo!("translate BinaryExpression at Kotlin line 174");
        todo!("translate BinaryExpression at Kotlin line 175");
        let test_class = InstrumentedEngineObjectData::Sync::new(mock_engine_object_data, instrumentation, state);
        let result = test_class.get("scalarListField".to_owned());
        assert_same(scalar_list, result);
    }

    pub fn get_does_not_double_wrap_an_already_instrumented_sync_engine_object_data(&self) {
        let inner_engine_object_data: Sync = mockk();
        let already_instrumented = InstrumentedEngineObjectData::Sync::new(inner_engine_object_data, RecordingResolverInstrumentation::new(), mockk());
        let mock_engine_object_data: Sync = mockk();
        let instrumentation = RecordingResolverInstrumentation::new();
        let state = instrumentation.create_instrumentation_state(mockk());
        todo!("translate BinaryExpression at Kotlin line 192");
        todo!("translate BinaryExpression at Kotlin line 193");
        todo!("translate BinaryExpression at Kotlin line 194");
        let test_class = InstrumentedEngineObjectData::Sync::new(mock_engine_object_data, instrumentation, state);
        let result = test_class.get("field".to_owned());
        assert_same(already_instrumented, result);
    }

    pub fn get_on_wrapped_nested_sync_engine_object_data_also_goes_through_instrumentation(&self) {
        let nested_engine_object_data: Sync = mockk();
        let mock_engine_object_data: Sync = mockk();
        let instrumentation = RecordingResolverInstrumentation::new();
        let state = instrumentation.create_instrumentation_state(mockk());
        todo!("translate BinaryExpression at Kotlin line 210");
        todo!("translate BinaryExpression at Kotlin line 211");
        todo!("translate BinaryExpression at Kotlin line 212");
        todo!("translate BinaryExpression at Kotlin line 213");
        let test_class = InstrumentedEngineObjectData::Sync::new(mock_engine_object_data, instrumentation, state);
        let nested = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 217");
        let leaf_result = nested.get("leafField".to_owned());
        assert_eq!("leafValue".to_owned(), leaf_result);
        assert_eq!(2, instrumentation.sync_fetch_selection_contexts.len());
        let selections = instrumentation.sync_fetch_selection_contexts.todo!("translate CallExpression at Kotlin line 222");
        assert_eq!(vec!["nestedField".to_owned(), "leafField".to_owned()], selections);
    }

    pub fn fetch_delegates_to_get_with_instrumentation(&self) { todo!("translate CallExpression at Kotlin line 228") }

    pub fn fetch_or_null_delegates_to_get_or_null_with_instrumentation(&self) { todo!("translate CallExpression at Kotlin line 253") }
}
