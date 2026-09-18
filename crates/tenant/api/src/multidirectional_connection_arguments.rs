// Draft only. Source core/tenant/api/src/main/kotlin/viaduct/api/types/MultidirectionalConnectionArguments.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::experimental_api::ExperimentalApi;
use vd_shared_apiannotations::stable_api::StableApi;
use vd_tenant_shared::connection_arguments_support::ConnectionArgumentsSupport;

// Kotlin line 7
pub trait MultidirectionalConnectionArguments {
    fn requires_total_count_for_offset_limit(&self) -> bool { ConnectionArgumentsSupport::multidirectional_requires_total_count(first, after, last, before) }
    fn to_offset_limit(&self, default_page_size: i32) -> OffsetLimit { ConnectionArgumentsSupport::multidirectional_offset_limit(first, after, last, before, default_page_size)::todo!("translate CallExpression at Kotlin line 39") }
    fn to_offset_limit(&self, total_count: i32, default_page_size: i32) -> OffsetLimit { ConnectionArgumentsSupport::multidirectional_offset_limit(first, after, last, before, total_count, default_page_size)::todo!("translate CallExpression at Kotlin line 54") }
    fn validate(&self) -> Inferred { ConnectionArgumentsSupport::validate_multidirectional(first, after, last, before) }
}
