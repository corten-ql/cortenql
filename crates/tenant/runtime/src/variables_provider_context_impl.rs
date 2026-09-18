// Draft only. Source core/tenant/runtime/src/main/kotlin/viaduct/tenant/runtime/context/VariablesProviderContextImpl.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::variables_provider_context::VariablesProviderContext;
use vd_tenant_api::internal_context::InternalContext;
use vd_tenant_api::arguments::Arguments;

// Kotlin line 7
pub struct VariablesProviderContextImpl<A> {
    pub base_data: InternalContext,
    pub request_context: Option<KotlinAny>,
    pub arguments: A,
}

impl<A> VariablesProviderContextImpl<A> {
    pub fn new(base_data: InternalContext, request_context: Option<KotlinAny>, arguments: A) -> Self {
        Self { base_data, request_context, arguments }
    }
}
