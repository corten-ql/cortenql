// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/SyncEngineObjectDataFactory.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_selection_set::EngineSelectionSet;
use vd_engine_api::field_directives::FieldDirectives;
use vd_engine_api::resolver_instrumentation_context::ResolverInstrumentationContext;
use vd_engine_api::viaduct_resolver_instrumentation::ViaductResolverInstrumentation;
use crate::object_engine_result::ObjectEngineResult;
use vd_shared_errors::exceptions::DataFailureException;

// Kotlin line 14
pub struct SyncEngineObjectDataFactory {

}

impl SyncEngineObjectDataFactory {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, object_engine_result: ObjectEngineResult, error_message: String, selection_set: Option<EngineSelectionSet>, parent_path: Option<ResultPath>, skip_access_check: bool, instrumentation_context: Option<ResolverInstrumentationContext>) -> SyncProxyEngineObjectData {
        if selection_set == None {
            return SyncProxyEngineObjectData::new(object_engine_result.type_, HashMap::new(), error_message);
        };
        todo!("translate CallExpression at Kotlin line 52");
        return resolve_impl(object_engine_result, error_message, selection_set, parent_path, skip_access_check, instrumentation_context);
    }

    async fn resolve_impl(&self, object_engine_result: ObjectEngineResultImpl, error_message: String, selection_set: EngineSelectionSet, parent_path: Option<ResultPath>, skip_access_check: bool, instrumentation_context: Option<ResolverInstrumentationContext>) -> SyncProxyEngineObjectData {
        let data = HashMap::new();
        let projected_selection_set = selection_set.selection_set_for_type(object_engine_result.type_.name);
        let engine_selections = projected_selection_set.selections();
        let conditionally_excluded_result_keys = projected_selection_set.conditionally_excluded_result_keys();
        todo!("translate Class at Kotlin line 87");
        let selection_states = ArrayList::new(engine_selections.len());
        todo!("translate ForExpression at Kotlin line 99");
        todo!("translate SafeQualifiedExpression at Kotlin line 138");
        Value::wait_all(selection_states.todo!("translate CallExpression at Kotlin line 159"))::todo!("translate CallExpression at Kotlin line 159");
        todo!("translate ForExpression at Kotlin line 162");
        return SyncProxyEngineObjectData::new(object_engine_result.type_, data, error_message, conditionally_excluded_result_keys);
    }

    async fn unwrap(&self, value: Option<KotlinAny>, subselections: Option<EngineSelectionSet>, error_message: String, parent_path: Option<ResultPath>, skip_access_check: bool, field_directives: Option<FieldDirectives>, instrumentation_context: Option<ResolverInstrumentationContext>) -> Option<KotlinAny> {
        return todo!("translate WhenExpression at Kotlin line 207");
    }

    fn maybe_selections(&self, object_engine_result: ObjectEngineResultImpl, selection_set: EngineSelectionSet, field_name: String, selection_name: String) -> Option<EngineSelectionSet> { EngineObjectDataUtils::maybe_subselections(object_engine_result.type_, field_name, selection_name, selection_set) }

    fn oer_key(&self, selection_set: EngineSelectionSet, parent_type: GraphQLObjectType, selection_name: String, field_name: String) -> Key {
        let engine_selection = selection_set.resolve_selection(parent_type.name, selection_name);
        let args = selection_set.arguments_of_selection(engine_selection.type_condition, engine_selection.selection_name).unwrap_or_else(|| HashMap::new());
        return ObjectEngineResult::Key::new(field_name, engine_selection.selection_name, args);
    }
}

// Kotlin line 324
pub struct FieldErrorsException {
    pub graph_ql_errors: Vec<GraphQLError>,
}

impl FieldErrorsException {
    pub fn new(graph_ql_errors: Vec<GraphQLError>) -> Self {
        Self { graph_ql_errors }
    }
}
