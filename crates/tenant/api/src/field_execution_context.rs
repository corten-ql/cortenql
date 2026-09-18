// Draft only. Source core/tenant/api/src/main/kotlin/viaduct/api/context/FieldExecutionContext.kt
use std::collections::{HashMap, HashSet};
use crate::arguments::Arguments;
use crate::composite_output::CompositeOutput;
use crate::object::Object;
use crate::query::Query;
use vd_shared_apiannotations::stable_api::StableApi;

// Kotlin line 9
pub trait FieldExecutionContext<O, Q, A, R> {
    async fn get_query_value(&self) -> Q;
    async fn get_object_value(&self) -> O;
}
