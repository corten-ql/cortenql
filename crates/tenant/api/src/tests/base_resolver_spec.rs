// Draft only. Source core/tenant/api/src/testFixtures/kotlin/viaduct/api/testing/spec/base/BaseResolverSpec.kt
use std::collections::{HashMap, HashSet};
use crate::internal_context::InternalContext;
use crate::selection_set_factory::SelectionSetFactory;
use crate::tests::execution_context_mocks::PrebakedResults;
use crate::type_::Type;
use crate::selection_set::SelectionSet;
use crate::tests::mutation_for_selection::MutationForSelection;
use crate::tests::query_for_selection::QueryForSelection;
use crate::tests::reference_spy::ReferenceSpy;
use crate::composite_output::CompositeOutput;
use crate::mutation::Mutation;
use crate::query::Query;
use vd_shared_apiannotations::experimental_api::ExperimentalApi;
use vd_shared_apiannotations::internal_api::InternalApi;
use vd_tenant_runtime::selection_set_impl::SelectionSetImpl;

// Kotlin line 20
pub struct BaseResolverSpec {
    pub request_context: Option<KotlinAny>,
    pub context_query_values: Vec<Query>,
    pub reference_spy: Option<ReferenceSpy>,
}

impl BaseResolverSpec {
    pub fn new() -> Self {
        Self { request_context: None, context_query_values: vec![], reference_spy: None }
    }

    pub fn build_query_results_map(&self, internal_context: InternalContext, selection_set_factory: SelectionSetFactory) -> PrebakedResults<Query> { build_context_query_map(self.context_query_values, internal_context, selection_set_factory) }

    pub fn get_resolver_context_k_class<C>(&self, resolver_class: Class<KotlinAny>) -> KClass<C> {
        let context_class = resolver_class.classes.todo!("translate CallExpression at Kotlin line 46").unwrap_or_else(|| todo!("map exception to Result at Kotlin line 47"));
        todo!("translate AnnotatedExpression at Kotlin line 50");
    }

    pub fn wrap_or_return<C>(&self, inner_ctx: C) -> C { todo!("translate SafeQualifiedExpression at Kotlin line 58").unwrap_or_else(|| inner_ctx) }
}

// Kotlin line 61
pub const BLANK_CONTEXT_QUERY_SELECTION_KEY: &'static str = "NoSelections";

// Kotlin line 63
pub fn build_context_query_map(context_queries: Vec<Query>, internal_context: InternalContext, selection_set_factory: SelectionSetFactory) -> PrebakedResults<Query> { build_context_map(context_queries, internal_context.schema.schema.query_type.name, "Query".to_owned(), todo!("translate ClassLiteralExpression at Kotlin line 73"), todo!("translate LambdaExpression at Kotlin line 74"), todo!("translate LambdaExpression at Kotlin line 75"), internal_context, selection_set_factory) }

// Kotlin line 80
pub fn build_context_mutation_map(context_mutations: Vec<Mutation>, internal_context: InternalContext, selection_set_factory: SelectionSetFactory) -> PrebakedResults<Mutation> { build_context_map(context_mutations, internal_context.schema.schema.mutation_type.name, "Mutation".to_owned(), todo!("translate ClassLiteralExpression at Kotlin line 90"), todo!("translate LambdaExpression at Kotlin line 91"), todo!("translate LambdaExpression at Kotlin line 92"), internal_context, selection_set_factory) }

// Kotlin line 97
fn build_context_map<T>(context_values: Vec<T>, root_type_name: String, type_name: String, wrapper_class: KClass<KotlinAny>, extract_selection: Box<dyn Fn(T) -> String>, extract_value: Box<dyn Fn(T) -> T>, internal_context: InternalContext, selection_set_factory: SelectionSetFactory) -> PrebakedResults<T> {
    if context_values.is_empty() { return prebaked_results_of(HashMap::new()) };
    if context_values.todo!("translate CallExpression at Kotlin line 110") > 1 {
        todo!("map exception to Result at Kotlin line 111");
    };
    let root_type = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 118");
    let result_map = context_values.todo!("translate CallExpression at Kotlin line 119");
    return prebaked_results_of(result_map);
}

// Kotlin line 130
pub fn create_selection_set_key(selection_set: SelectionSet<KotlinAny>) -> String {
    return todo!("translate WhenExpression at Kotlin line 131");
}

// Kotlin line 138
pub fn prebaked_results_of<T>(results: HashMap<String, T>) -> Inferred { todo!("translate ObjectLiteralExpression at Kotlin line 139") }
