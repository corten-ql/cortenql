// Draft only. Source core/tenant/api/src/main/kotlin/viaduct/api/context/VariablesProviderContext.kt
use std::collections::{HashMap, HashSet};
use crate::arguments::Arguments;
use vd_shared_apiannotations::stable_api::StableApi;

// Kotlin line 6
pub trait VariablesProviderContext<A> {
    fn arguments(&self) -> A;
}
