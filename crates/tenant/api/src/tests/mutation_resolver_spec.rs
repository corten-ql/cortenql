// Draft only. Source core/tenant/api/src/testFixtures/kotlin/viaduct/api/testing/spec/MutationResolverSpec.kt
use std::collections::{HashMap, HashSet};
use crate::mutation_field_execution_context::MutationFieldExecutionContext;
use crate::internal_context::InternalContext;
use crate::selection_set_factory::SelectionSetFactory;
use crate::tests::execution_context_mocks::MockMutationFieldExecutionContext;
use crate::selection_set::SelectionSet;
use crate::tests::base_field_spec::BaseFieldSpec;
use crate::tests::base_resolver_spec::build_context_mutation_map;
use crate::arguments::Arguments;
use crate::composite_output::CompositeOutput;
use crate::mutation::Mutation;
use crate::query::Query;
use vd_shared_apiannotations::experimental_api::ExperimentalApi;
use vd_shared_apiannotations::internal_api::InternalApi;

// Kotlin line 17
pub struct MutationResolverSpec<Q, M, A> {
    pub context_mutation_values: Vec<Mutation>,
}

impl<Q, M, A> MutationResolverSpec<Q, M, A> {
    pub fn new() -> Self {
        Self { context_mutation_values: vec![] }
    }

    pub fn create_context(&self, resolver_class: Class<KotlinAny>, internal_context: InternalContext, selection_set_factory: SelectionSetFactory) -> MutationFieldExecutionContext<KotlinAny, KotlinAny, KotlinAny, KotlinAny> {
        let ctx_k_class = get_resolver_context_k_class(resolver_class);
        let query_results_map = build_query_results_map(internal_context, selection_set_factory);
        let mutation_results_map = build_context_mutation_map(self.context_mutation_values, internal_context, selection_set_factory);
        let inner_ctx = MockMutationFieldExecutionContext::new(arguments.unwrap_or_else(|| Arguments::no_arguments), request_context, todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 43"), internal_context, query_results_map, mutation_results_map, selection_set_factory, reference_spy);
        return ctx_k_class.wrap_or_return(inner_ctx);
    }
}
