// Draft only. Source core/tenant/api/src/main/kotlin/viaduct/api/resolver/VariablesProvider.kt
use std::collections::{HashMap, HashSet};
use crate::variables_provider_context::VariablesProviderContext;
use crate::arguments::Arguments;
use vd_shared_apiannotations::stable_api::StableApi;

// Kotlin line 7
pub trait VariablesProvider<A> {
    async fn provide(&self, context: VariablesProviderContext<A>) -> HashMap<String, Option<KotlinAny>>;
}
