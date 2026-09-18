// Draft only. Source core/tenant/runtime/src/main/kotlin/viaduct/tenant/runtime/context/MutationFieldExecutionContextImpl.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::mutation_field_execution_context::MutationFieldExecutionContext;
use vd_tenant_api::base_field_execution_context::ResolverOwnedSelectionsContext;
use vd_tenant_api::base_field_execution_context::SelectiveFieldExecutionContext;
use vd_tenant_api::mutation_from_annotation::MutationFromAnnotation;
use vd_tenant_api::internal_context::InternalContext;
use vd_tenant_api::type_::Type;
use vd_tenant_api::selection_set::SelectionSet;
use vd_tenant_api::arguments::Arguments;
use vd_tenant_api::composite_output::CompositeOutput;
use vd_tenant_api::mutation::Mutation;
use vd_tenant_api::query::Query;

// Kotlin line 15
pub struct MutationFieldExecutionContextImpl<Q, M> {
    pub base_data: InternalContext,
    pub engine_execution_context_wrapper: EngineExecutionContextWrapper,
    pub selections: SelectionSet<CompositeOutput>,
    pub request_context: Option<KotlinAny>,
    pub arguments: Arguments,
    pub owned_selections: Lazy<SelectionSet<CompositeOutput>>,
}

impl<Q, M> MutationFieldExecutionContextImpl<Q, M> {
    pub fn new(base_data: InternalContext, engine_execution_context_wrapper: EngineExecutionContextWrapper, selections: SelectionSet<CompositeOutput>, request_context: Option<KotlinAny>, arguments: Arguments, owned_selections: Lazy<SelectionSet<CompositeOutput>>) -> Self {
        Self { base_data, engine_execution_context_wrapper, selections, request_context, arguments, owned_selections }
    }

    pub fn selections(&self) -> SelectionSet<CompositeOutput> { selection_set() }

    pub fn owned_selections(&self) -> SelectionSet<CompositeOutput> { owned_selection_set() }

    pub async fn mutation(&self, operation: MutationFromAnnotation, variables: HashMap<String, Option<KotlinAny>>) -> M { mutation(self.engine_execution_context_wrapper.selections_for_operation(mutation_type(), operation.operation_text, variables)) }

    fn mutation_type(&self) -> Type<M> { todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 47") }

    async fn mutation<T>(&self, selections: SelectionSet<T>) -> Inferred { self.engine_execution_context_wrapper.mutation(self, selections) }
}
