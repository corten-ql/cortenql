// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/SyncEngineObjectDataFactoryTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::checker_result::CheckerResult;
use vd_engine_api::checker_result_context::CheckerResultContext;
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::resolver_instrumentation_context::ResolverInstrumentationContext;
use vd_engine_api::viaduct_resolver_instrumentation::ViaductResolverInstrumentation;
use vd_engine_api::tests::mocks::MockCheckerErrorResult;
use crate::sync_engine_object_data_factory::FieldErrorsException;
use crate::field_resolution_result::FieldResolutionResult;
use crate::object_engine_result_impl::ObjectEngineResultImpl;
use crate::tests::object_engine_result_test_helper::ObjectEngineResultTestHelper;
use crate::sync_engine_object_data_factory::SyncEngineObjectDataFactory;
use crate::sync_proxy_engine_object_data::SyncProxyEngineObjectData;
use crate::value::Value;
use crate::composite_local_context::CompositeLocalContext;
use crate::tests::schema_utils::create_schema;
use crate::object_engine_result::ObjectEngineResult;
use crate::engine_selection_set_factory_impl::EngineSelectionSetFactoryImpl;

// Kotlin line 47
pub struct SyncEngineObjectDataFactoryTest {

}

impl SyncEngineObjectDataFactoryTest {
    pub fn new() -> Self {
        Self {  }
    }

    async fn resolve_sync_data(&self, object_engine_result: ObjectEngineResult, error_message: String, selection_set: Option<EngineSelectionSet>, parent_path: Option<ResultPath>, instrumentation_context: Option<ResolverInstrumentationContext>) -> SyncProxyEngineObjectData {
        return SyncEngineObjectDataFactory::resolve(object_engine_result, error_message, selection_set, parent_path, instrumentation_context);
    }

    fn recording_fetch_selection_instrumentation(&self, record: Box<dyn Fn(InstrumentFetchSelectionParameters) -> ()>) -> ViaductResolverInstrumentation { todo!("translate ObjectLiteralExpression at Kotlin line 71") }

    pub fn resolve_with_null_selection_set_returns_empty_data(&self) {
        todo!("translate CallExpression at Kotlin line 118");
    }

    pub fn resolve_simple_scalar_fields(&self) {
        todo!("translate CallExpression at Kotlin line 129");
    }

    pub fn resolve_nested_object_returns_sync_proxy_engine_object_data(&self) {
        todo!("translate CallExpression at Kotlin line 147");
    }

    pub fn resolve_nested_object(&self) {
        todo!("translate CallExpression at Kotlin line 176");
    }

    pub fn resolve_preserves_exact_alias_match_when_lookup_selection_set_contains_ambiguous_candidates(&self) {
        todo!("translate CallExpression at Kotlin line 215");
    }

    pub fn resolve_preserves_exact_alias_match_when_visible_selection_is_narrower_than_lookup_selection_set(&self) {
        todo!("translate CallExpression at Kotlin line 247");
    }

    pub fn resolve_deeply_nested_objects(&self) {
        todo!("translate CallExpression at Kotlin line 280");
    }

    pub fn resolve_nested_object_with_null_value(&self) {
        todo!("translate CallExpression at Kotlin line 309");
    }

    pub fn resolve_list_throws_on_first_element_error(&self) {
        todo!("translate CallExpression at Kotlin line 335");
    }

    pub fn resolve_with_access_check_failure_stores_exception(&self) {
        todo!("translate CallExpression at Kotlin line 355");
    }

    pub fn resolve_with_bypass_policy_check_directive_suppresses_access_check_failure(&self) {
        todo!("translate CallExpression at Kotlin line 390");
    }

    pub fn resolve_list_uses_field_directive_context_for_element_access_check_failures(&self) {
        todo!("translate CallExpression at Kotlin line 424");
    }

    pub fn resolve_with_successful_access_check_returns_value(&self) {
        todo!("translate CallExpression at Kotlin line 472");
    }

    pub fn resolve_with_field_arguments(&self) {
        todo!("translate CallExpression at Kotlin line 503");
    }

    pub fn resolve_with_aliased_and_argumented_selection(&self) {
        todo!("translate CallExpression at Kotlin line 530");
    }

    pub fn resolve_preserves_exact_alias_and_arguments_match_when_visible_selection_is_narrower_than_lookup_selection_set(&self) {
        todo!("translate CallExpression at Kotlin line 573");
    }

    pub fn resolve_nested_proxy_succeeds_when_visible_and_stored_selection_shapes_match(&self) {
        todo!("translate CallExpression at Kotlin line 605");
    }

    pub fn resolve_with_variable_arguments(&self) {
        todo!("translate CallExpression at Kotlin line 658");
    }

    pub fn resolve_impl_instruments_each_selection_when_context_is_present(&self) {
        todo!("translate CallExpression at Kotlin line 689");
    }

    pub fn resolve_impl_finishes_selection_instrumentation_after_slot_values_complete(&self) {
        todo!("translate CallExpression at Kotlin line 710");
    }

    pub fn resolve_impl_finishes_selection_instrumentation_with_the_throwable_when_the_slot_completes_exceptionally(&self) {
        todo!("translate CallExpression at Kotlin line 763");
    }

    pub fn resolve_impl_finishes_selection_instrumentation_with_a_cancellation_exception_when_the_slot_is_cancelled(&self) {
        todo!("translate CallExpression at Kotlin line 817");
    }

    pub fn resolve_impl_works_without_instrumentation_context(&self) {
        todo!("translate CallExpression at Kotlin line 874");
    }

    pub fn resolve_impl_instruments_nested_object_selections(&self) {
        todo!("translate CallExpression at Kotlin line 887");
    }

    pub fn resolve_impl_passes_result_path_in_instrumentation_parameters_when_parent_path_provided(&self) {
        todo!("translate CallExpression at Kotlin line 925");
    }

    pub fn resolve_impl_passes_null_result_path_when_no_parent_path_provided(&self) {
        todo!("translate CallExpression at Kotlin line 952");
    }

    pub fn resolve_impl_propagates_result_path_through_nested_object_selections(&self) {
        todo!("translate CallExpression at Kotlin line 972");
    }

    pub fn resolve_impl_propagates_result_path_through_field_resolution_result_wrapping_nested_object(&self) {
        todo!("translate CallExpression at Kotlin line 1013");
    }

    pub fn resolve_impl_propagates_result_path_through_deeply_nested_field_resolution_result_chain(&self) {
        todo!("translate CallExpression at Kotlin line 1067");
    }

    pub fn resolve_with___typename_does_not_throw(&self) {
        todo!("translate CallExpression at Kotlin line 1190");
    }

    pub fn resolve_nested_object_with___typename_does_not_throw(&self) {
        todo!("translate CallExpression at Kotlin line 1210");
    }

    pub fn resolve_awaits_all_incomplete_cell_values_concurrently_before_assembling_results(&self) {
        todo!("translate CallExpression at Kotlin line 1241");
    }

    pub fn resolve_impl_propagates_result_path_with_list_index_segments_through_nested_objects(&self) {
        todo!("translate CallExpression at Kotlin line 1294");
    }

    pub fn resolve_does_not_throw_when_both_raw_value_slot_and_access_check_slot_are_exceptional(&self) {
        todo!("translate CallExpression at Kotlin line 1362");
    }

    pub fn resolve_does_not_throw_when_raw_value_slot_contains_sync_throw_error_stored_in_backing_map(&self) {
        todo!("translate CallExpression at Kotlin line 1393");
    }

    pub fn resolve_with_skip_access_check_true_does_not_wait_for_access_check_slot(&self) { todo!("translate CallExpression at Kotlin line 1425") }

    pub fn resolve_with_skip_access_check_false_waits_for_access_check_slot_and_would_deadlock_if_never_completed(&self) { todo!("translate CallExpression at Kotlin line 1456") }
}

pub struct SyncEngineObjectDataFactoryTest_BypassAwareCheckerErrorResult {
    pub error: KotlinError,
}

impl SyncEngineObjectDataFactoryTest_BypassAwareCheckerErrorResult {
    pub fn new(error: KotlinError) -> Self {
        Self { error }
    }

    pub fn is_error_for_resolver(&self, ctx: CheckerResultContext) -> bool { todo!("translate SafeQualifiedExpression at Kotlin line 49") != true }

    pub fn combine(&self, field_result: Error) -> Error { field_result }
}

pub struct SyncEngineObjectDataFactoryTest_Fixture {
    pub sdl: String,
    pub test: Inferred,
    pub schema: Inferred,
    selection_set_factory: Inferred,
}

impl SyncEngineObjectDataFactoryTest_Fixture {
    pub fn new(sdl: String, test: Inferred) -> Self {
        Self { sdl, test, schema: create_schema(sdl), selection_set_factory: EngineSelectionSetFactoryImpl::new(self.schema) }
    }

    pub fn mk_selection_set(&self, typename: String, fragment: String, variables: HashMap<String, Option<KotlinAny>>) -> Inferred { self.selection_set_factory.engine_selection_set(typename, fragment, variables) }

    pub fn mk_oer(&self, typename: String, result_map: HashMap<String, Option<KotlinAny>>, errors: Vec<(String, KotlinError)>, variables: HashMap<String, Option<KotlinAny>>, selections: String) -> ObjectEngineResultImpl { ObjectEngineResultTestHelper::new_from_map(self.schema.schema.get_object_type(typename), result_map, errors.to_mutable_list(), vec![], self.schema, create_engine_selection_set(typename, selections, variables, self.schema)) }
}

pub struct SyncEngineObjectDataFactoryTest_Companion {

}

impl SyncEngineObjectDataFactoryTest_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn mk_oer_with_list_field_error(&self, query_type: GraphQLObjectType) -> OerWithListFieldError {
        let oer = ObjectEngineResultImpl::new_for_type(query_type);
        let err = ValidationError::new_validation_error()::validation_error_type(ValidationErrorType::wrong_type)::description("Test error".to_owned())::build();
        let list_with_error = vec![todo!("translate CallExpression at Kotlin line 1499"), todo!("translate CallExpression at Kotlin line 1507"), todo!("translate CallExpression at Kotlin line 1515")];
        oer.todo!("translate CallExpression at Kotlin line 1525");
        return OerWithListFieldError::new(oer, err);
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct SyncEngineObjectDataFactoryTest_Companion_OerWithListFieldError {
    pub oer: ObjectEngineResultImpl,
    pub error: GraphQLError,
}

impl SyncEngineObjectDataFactoryTest_Companion_OerWithListFieldError {
    pub fn new(oer: ObjectEngineResultImpl, error: GraphQLError) -> Self {
        Self { oer, error }
    }
}
