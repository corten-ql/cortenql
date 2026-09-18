// Draft only. Source core/tenant/api/src/main/kotlin/viaduct/api/types/ForwardConnectionArguments.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::experimental_api::ExperimentalApi;
use vd_shared_apiannotations::stable_api::StableApi;
use vd_tenant_shared::connection_arguments_support::ConnectionArgumentsSupport;

// Kotlin line 7
pub trait ForwardConnectionArguments {
    fn first(&self) -> Option<i32>;
    fn after(&self) -> Option<String>;
    fn to_offset_limit(&self, default_page_size: i32) -> OffsetLimit { ConnectionArgumentsSupport::forward_offset_limit(self.first, self.after, default_page_size)::todo!("translate CallExpression at Kotlin line 32") }
    fn validate(&self) -> Inferred { ConnectionArgumentsSupport::validate_forward(self.first, self.after) }
}
