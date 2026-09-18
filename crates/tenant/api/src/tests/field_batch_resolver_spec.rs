// Draft only. Source core/tenant/api/src/testFixtures/kotlin/viaduct/api/testing/spec/FieldBatchResolverSpec.kt
use std::collections::{HashMap, HashSet};
use crate::field_execution_context::FieldExecutionContext;
use crate::internal_context::InternalContext;
use crate::selection_set_factory::SelectionSetFactory;
use crate::tests::execution_context_mocks::MockFieldExecutionContext;
use crate::selection_set::SelectionSet;
use crate::tests::base_resolver_spec::BaseResolverSpec;
use crate::tests::null_query::NullQuery;
use crate::arguments::Arguments;
use crate::object::Object;
use crate::query::Query;
use vd_shared_apiannotations::experimental_api::ExperimentalApi;
use vd_shared_apiannotations::internal_api::InternalApi;

// Kotlin line 16
pub struct FieldBatchResolverSpec<O, Q> {
    pub object_values: Vec<O>,
    pub query_values: Option<Vec<Q>>,
    pub selections: SelectionSet<KotlinAny>,
}

impl<O, Q> FieldBatchResolverSpec<O, Q> {
    pub fn new() -> Self {
        Self { object_values: vec![], query_values: None, selections: SelectionSet::no_selections }
    }

    pub fn create_contexts(&self, resolver_class: Class<KotlinAny>, internal_context: InternalContext, selection_set_factory: SelectionSetFactory) -> Vec<FieldExecutionContext<KotlinAny, KotlinAny, KotlinAny, KotlinAny>> {
        let ctx_k_class = get_resolver_context_k_class(resolver_class);
        let resolved_query_values = self.query_values.unwrap_or_else(|| self.object_values.todo!("translate CallExpression at Kotlin line 37"));
        todo!("translate CallExpression at Kotlin line 38");
        let query_results_map = build_query_results_map(internal_context, selection_set_factory);
        return self.object_values.todo!("translate CallExpression at Kotlin line 44");
    }
}
