// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/graphql_java/LegacyInputInterceptor.kt
use std::collections::{HashMap, HashSet};
use vd_shared_graphql::scalars::Scalars;

// Kotlin line 11
pub struct LegacyInputInterceptor {
    gj_legacy_interceptor: Inferred,
}

impl LegacyInputInterceptor {
    pub fn new() -> Self {
        Self { gj_legacy_interceptor: LegacyCoercingInputInterceptor::migrates_values() }
    }

    pub fn intercept(&self, value: Option<KotlinAny>, graph_ql_type: GraphQLInputType, graphql_context: GraphQLContext, locale: Locale) -> Option<KotlinAny> { if value == None {
        None;
    } else { if Scalars::date_time_scalar::equals(graph_ql_type) {
        Scalars::date_time_scalar::coercing::serialize(value, graphql_context, locale);
    } else { if Scalars::graph_ql_long::equals(graph_ql_type) {
        value.to_string();
    } else { if todo!("translate IsExpression at Kotlin line 41") {
        value.to_string();
    } else {
        self.gj_legacy_interceptor.intercept(value, graph_ql_type, graphql_context, locale);
    } } } } }
}
