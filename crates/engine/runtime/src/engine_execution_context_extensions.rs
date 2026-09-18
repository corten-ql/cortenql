// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/EngineExecutionContextExtensions.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::caller::Caller;
use vd_engine_api::coordinate::Coordinate;
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::execution_attribution::ExecutionAttribution;
use vd_engine_api::materialized_field_value_reader::MaterializedFieldValueReader;
use vd_service_api::error_reporter::ErrorReporter;

// Kotlin line 16
pub trait EngineExecutionContextExtensions {
    fn mat_resolution_enabled(&self) -> bool { as_impl().mat_resolution_enabled }
    fn materialized_field_value_reader(&self) -> MaterializedFieldValueReader { as_impl().materialized_field_value_reader }
    fn incremental_execution_enabled(&self) -> bool { as_impl().incremental_execution_enabled }
    fn resolver_output_missing_field_reporter(&self) -> ErrorReporter { as_impl().resolver_output_missing_field_reporter }
    fn resolver_output_missing_field_errors_enabled(&self) -> bool { as_impl().resolver_output_missing_field_errors_enabled }
    fn field_rss_origin_filtering_kill_switch_enabled(&self) -> bool { as_impl().field_rss_origin_filtering_kill_switch_enabled }
    fn dispatcher_registry(&self) -> DispatcherRegistry { as_impl().dispatcher_registry }
    fn resolver_instrumentation(&self) -> Instrumentation { as_impl().resolver_instrumentation }
    fn is_field_mat_eligible(&self) -> Box<dyn Fn(Coordinate) -> bool> { as_impl().is_field_mat_eligible }
    fn data_fetching_environment(&self) -> Option<DataFetchingEnvironment> { as_impl().data_fetching_environment }
    fn field_scope_supplier(&self) -> Supplier<FieldExecutionScope> { as_impl().field_scope_supplier }
    fn as_impl(&self) -> EngineExecutionContextImpl {
        return todo!("translate SafeQualifiedExpression at Kotlin line 29").unwrap_or_else(|| error(todo!("translate StringTemplateExpression at Kotlin line 30")));
    }
    fn set_execution_handle(&self, handle: Option<ExecutionHandle>) {
        as_impl().execution_handle = handle;
    }
    fn copy(&self, active_schema: EngineSchema, field_scope_supplier: Supplier<FieldExecutionScope>, data_fetching_environment: Option<DataFetchingEnvironment>, mat_batch_depth: Option<i32>, current_resolver: Option<Caller>) -> EngineExecutionContextImpl {
        return as_impl().copy(active_schema, field_scope_supplier, data_fetching_environment, mat_batch_depth, current_resolver);
    }
    fn field_scope_with_attribution(&self, attribution: ExecutionAttribution) -> FieldExecutionScopeImpl { EngineExecutionContextImpl::FieldExecutionScopeImpl::new(field_scope.fragments, field_scope.variables, field_scope.resolution_policy, attribution, field_scope.caller) }
    fn has_resolver(&self, type_name: String, field_name: String) -> bool {
        return as_impl().has_resolver(type_name, field_name);
    }
}
