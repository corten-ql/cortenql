// Draft only. Source core/tenant/api/src/testFixtures/kotlin/viaduct/api/testing/spec/base/BaseNodeSpec.kt
use std::collections::{HashMap, HashSet};
use crate::node_execution_context::NodeExecutionContext;
use crate::selection_set::SelectionSet;
use crate::node_object::NodeObject;
use vd_shared_apiannotations::experimental_api::ExperimentalApi;
use vd_shared_apiannotations::internal_api::InternalApi;

// Kotlin line 9
pub struct BaseNodeSpec<T> {
    pub selections: SelectionSet<T>,
}

impl<T> BaseNodeSpec<T> {
    pub fn new() -> Self {
        Self { selections: todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 17") }
    }

    pub fn get_node_context_k_class(&self, resolver_class: Class<KotlinAny>) -> Inferred { get_resolver_context_k_class(resolver_class) }
}
