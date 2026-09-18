// Draft only. Source core/tenant/api/src/main/kotlin/viaduct/api/types/BackwardConnectionArguments.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::experimental_api::ExperimentalApi;
use vd_shared_apiannotations::stable_api::StableApi;
use vd_tenant_shared::connection_arguments_support::ConnectionArgumentsSupport;

// Kotlin line 7
pub trait BackwardConnectionArguments {
    fn last(&self) -> Option<i32>;
    fn before(&self) -> Option<String>;
    fn requires_total_count_for_offset_limit(&self) -> bool { ConnectionArgumentsSupport::backward_requires_total_count(self.before) }
    fn to_offset_limit(&self, default_page_size: i32) -> OffsetLimit { ConnectionArgumentsSupport::backward_offset_limit(self.last, self.before, default_page_size)::todo!("translate CallExpression at Kotlin line 45") }
    fn to_offset_limit(&self, total_count: i32, default_page_size: i32) -> OffsetLimit { ConnectionArgumentsSupport::backward_offset_limit(self.last, self.before, total_count, default_page_size)::todo!("translate CallExpression at Kotlin line 64") }
    fn validate(&self) -> Inferred { ConnectionArgumentsSupport::validate_backward(self.last, self.before) }
}
