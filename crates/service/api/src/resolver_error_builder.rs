// Draft only. Source core/service/api/src/main/kotlin/viaduct/service/api/spi/ResolverErrorBuilder.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::stable_api::StableApi;
use crate::graph_ql_error::GraphQLError;

// Kotlin line 6
pub trait ResolverErrorBuilder {
    fn exception_to_graph_ql_error(&self, throwable: KotlinError, error_metadata: Metadata) -> Option<Vec<GraphQLError>>;
}

pub struct ResolverErrorBuilder_Companion {
    pub noop: ResolverErrorBuilder,
}

impl ResolverErrorBuilder_Companion {
    pub fn new() -> Self {
        Self { noop: todo!("translate CallExpression at Kotlin line 33") }
    }
}
