// Draft only. Source core/tenant/api/src/main/kotlin/viaduct/api/context/MutationFieldExecutionContext.kt
use std::collections::{HashMap, HashSet};
use crate::mutation_from_annotation::MutationFromAnnotation;
use crate::arguments::Arguments;
use crate::composite_output::CompositeOutput;
use crate::mutation::Mutation;
use crate::query::Query;
use vd_shared_apiannotations::stable_api::StableApi;

// Kotlin line 10
pub trait MutationFieldExecutionContext<Q, M, A, R> {
    async fn mutation(&self, operation: MutationFromAnnotation, variables: HashMap<String, Option<KotlinAny>>) -> M;
}
