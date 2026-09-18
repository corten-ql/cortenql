// Draft only. Source core/tenant/runtime/src/test/kotlin/viaduct/tenant/runtime/context/NamedOperationSelectionsTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::graph_ql_operation::GraphQLOperation;
use vd_tenant_api::mutation_from_annotation::MutationFromAnnotation;
use vd_tenant_api::query_from_annotation::QueryFromAnnotation;
use vd_tenant_api::global_id::GlobalID;
use vd_tenant_api::selection_set_factory::SelectionSetFactory;
use vd_tenant_api::tests::execution_context_mocks::MockInternalContext;
use vd_tenant_api::tests::execution_context_mocks::MockMutationFieldExecutionContext;
use vd_tenant_api::tests::mocks::MockReflectionLoader;
use vd_tenant_api::tests::execution_context_mocks::MockResolverExecutionContext;
use vd_tenant_api::tests::mocks::MockType;
use vd_tenant_api::tests::execution_context_mocks::PrebakedResults;
use vd_tenant_api::selection_set::SelectionSet;
use vd_tenant_api::arguments::Arguments;
use vd_tenant_api::composite_output::CompositeOutput;
use vd_tenant_api::mutation::Mutation;
use vd_tenant_api::node_object::NodeObject;
use vd_tenant_api::query::Query;
use vd_shared_apiannotations::experimental_api::ExperimentalApi;
use vd_shared_apiannotations::internal_api::InternalApi;
use vd_engine_api::tests::mocks::MockSchema;
use vd_engine_api::tests::mocks::create_engine_selection_set_factory;
use vd_service_api::global_id_codec_default::GlobalIDCodecDefault;
use crate::selection_set_factory_impl::SelectionSetFactoryImpl;
use crate::selection_set_impl::SelectionSetImpl;

// Kotlin line 37
pub const QUERY_OPERATION: &'static str = """
query FindResult(${'$'}id: ID!, ${'$'}value: String!, ${'$'}showLabel: Boolean!) {
  find(id: ${'$'}id, value: ${'$'}value) { ...ResultFields }
}
""";

// Kotlin line 43
pub const MUTATION_OPERATION: &'static str = """
mutation RecordResult(${'$'}id: ID!, ${'$'}value: String!, ${'$'}showLabel: Boolean!) {
  record(id: ${'$'}id, value: ${'$'}value) { ...ResultFields }
}
""";

// Kotlin line 49
pub const RESULT_FRAGMENT: &'static str = """
fragment ResultFields on Result {
  id
  label @include(if: ${'$'}showLabel)
}
""";

// Kotlin line 56
pub struct NamedOperationSelectionsTest {
    schema: Inferred,
    query_type: Inferred,
    mutation_type: Inferred,
    node_type: Inferred,
    internal_context: Inferred,
    selection_set_factory: Inferred,
    query_results: Inferred,
    mutation_results: Inferred,
    variables: Inferred,
}

impl NamedOperationSelectionsTest {
    pub fn new() -> Self {
        Self { schema: MockSchema::mk(todo!("translate StringTemplateExpression at Kotlin line 58")), query_type: MockType::new("Query".to_owned(), todo!("translate ClassLiteralExpression at Kotlin line 64")), mutation_type: MockType::new("Mutation".to_owned(), todo!("translate ClassLiteralExpression at Kotlin line 65")), node_type: MockType::mk_node_object("Result".to_owned()), internal_context: MockInternalContext::new(self.schema, MockReflectionLoader::new(self.query_type, self.mutation_type, self.node_type)), selection_set_factory: SelectionSetFactoryImpl::new(create_engine_selection_set_factory(self.schema), GlobalIDCodecDefault), query_results: CapturingResults::new(QueryResult), mutation_results: CapturingResults::new(MutationResult), variables: map_of(todo!("translate BinaryExpression at Kotlin line 74"), todo!("translate BinaryExpression at Kotlin line 74"), todo!("translate BinaryExpression at Kotlin line 74")) }
    }

    pub fn mock_query_retains_named_fragments_and_normalizes_global_id_variables(&self) { todo!("translate CallExpression at Kotlin line 78") }

    pub fn mock_mutation_retains_named_fragments_and_normalizes_global_id_variables(&self) { todo!("translate CallExpression at Kotlin line 86") }

    pub fn mock_query_fails_clearly_without_a_selection_factory(&self) { todo!("translate CallExpression at Kotlin line 94") }

    fn query_context(&self, factory: Option<SelectionSetFactory>) -> Inferred { MockResolverExecutionContext::new(self.internal_context, self.query_results, factory) }

    fn mutation_context(&self) -> Inferred { MockMutationFieldExecutionContext::new(Arguments::no_arguments, None, SelectionSet::empty(self.node_type), self.internal_context, self.mutation_results, self.selection_set_factory) }

    fn assert_selections(&self, selections: SelectionSet<KotlinAny>, root_type: String, field: String) {
        let engine_selections = (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 119")).engine_selection_set;
        assert_eq!(root_type, engine_selections.type_);
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 122"), todo!("translate BinaryExpression at Kotlin line 122")), engine_selections.arguments_of_selection(root_type, field));
        let result_selections = engine_selections.selection_set_for_field(root_type, field);
        assert!(result_selections.contains_field("Result".to_owned(), "id".to_owned()));
        assert_false(result_selections.contains_field("Result".to_owned(), "label".to_owned()));
    }
}

pub struct NamedOperationSelectionsTest_CapturingResults<T> {
    result: T,
    pub selections: SelectionSet<T>,
}

impl<T> NamedOperationSelectionsTest_CapturingResults<T> {
    pub fn new(result: T) -> Self {
        Self { result, selections: todo!("derive property at Kotlin line 131") }
    }

    pub fn get(&self, selections: SelectionSet<T>) -> T {
        self.selections = selections;
        return self.result;
    }
}

pub struct NamedOperationSelectionsTest_QueryResult {

}

impl NamedOperationSelectionsTest_QueryResult {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct NamedOperationSelectionsTest_MutationResult {

}

impl NamedOperationSelectionsTest_MutationResult {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct NamedOperationSelectionsTest_FindResult {

}

impl NamedOperationSelectionsTest_FindResult {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct NamedOperationSelectionsTest_RecordResult {

}

impl NamedOperationSelectionsTest_RecordResult {
    pub fn new() -> Self {
        Self {  }
    }
}
