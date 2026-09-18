// Draft only. Source core/tenant/api/src/test/kotlin/viaduct/api/batch/BatchingTest.kt
use std::collections::{HashMap, HashSet};
use crate::field_value::FieldValue;
use crate::node_execution_context::SelectiveNodeExecutionContext;
use crate::internal_selection_set::InternalSelectionSet;
use crate::internal_selection_set::internal_type;
use crate::tests::mock_selection_set_factory::MockSelectionSetFactory;
use crate::composite_field::CompositeField;
use crate::field::Field;
use crate::type_::Type;
use crate::field_coordinate::FieldCoordinate;
use crate::selection_set::SelectionSet;
use crate::composite_output::CompositeOutput;
use crate::grt::GRT;
use crate::node_object::NodeObject;
use vd_shared_apiannotations::experimental_api::ExperimentalApi;
use vd_shared_apiannotations::internal_api::InternalApi;

// Kotlin line 41
pub struct BatchingTest {
    node_type: Inferred,
    specialized_node_type: Inferred,
    details_type: Inferred,
    name_field: Inferred,
    price_field: Inferred,
    details_field: Inferred,
    summary_field: Inferred,
    rating_field: Inferred,
}

impl BatchingTest {
    pub fn new() -> Self {
        Self { node_type: Type::of_class(todo!("translate ClassLiteralExpression at Kotlin line 42")), specialized_node_type: Type::of_class(todo!("translate ClassLiteralExpression at Kotlin line 43")), details_type: Type::of_class(todo!("translate ClassLiteralExpression at Kotlin line 44")), name_field: TestField::new("name".to_owned(), self.node_type), price_field: TestField::new("price".to_owned(), self.node_type), details_field: TestCompositeField::new("details".to_owned(), self.node_type, self.details_type), summary_field: TestField::new("summary".to_owned(), self.details_type), rating_field: TestField::new("rating".to_owned(), self.details_type) }
    }

    pub fn same_selection_batching_groups_equal_selections_and_preserves_context_order_keys_and_omissions(&self) { todo!("translate CallExpression at Kotlin line 53") }

    pub fn result_keys_use_normal_map_equality(&self) { todo!("translate CallExpression at Kotlin line 84") }

    pub fn result_keys_from_another_group_fail_every_context_of_the_returning_group_only(&self) { todo!("translate CallExpression at Kotlin line 99") }

    pub fn a_failing_group_resolves_its_contexts_to_the_failure_without_affecting_other_groups(&self) { todo!("translate CallExpression at Kotlin line 118") }

    pub fn a_timeout_in_one_group_resolves_only_that_group_to_the_timeout(&self) { todo!("translate CallExpression at Kotlin line 138") }

    pub fn a_timeout_in_a_single_group_resolves_its_contexts_to_the_timeout(&self) { todo!("translate CallExpression at Kotlin line 157") }

    pub fn an_exception_from_group_by_fails_the_whole_call(&self) { todo!("translate CallExpression at Kotlin line 171") }

    pub fn an_error_from_a_group_s_block_fails_the_whole_call(&self) { todo!("translate CallExpression at Kotlin line 191") }

    pub fn cancelling_the_caller_cancels_every_group(&self) { todo!("translate CallExpression at Kotlin line 207") }

    pub fn cancelling_the_caller_during_a_single_group_s_block_stops_the_batch_call(&self) { todo!("translate CallExpression at Kotlin line 236") }

    pub fn a_failing_single_group_resolves_its_contexts_to_the_failure(&self) { todo!("translate CallExpression at Kotlin line 257") }

    pub fn own_field_batching_groups_different_nested_selections_and_exposes_their_union(&self) { todo!("translate CallExpression at Kotlin line 268") }

    pub fn custom_batching_groups_by_tenant_key_and_preserves_context_order(&self) { todo!("translate CallExpression at Kotlin line 307") }

    pub fn groups_resolve_concurrently(&self) { todo!("translate CallExpression at Kotlin line 328") }

    pub fn a_single_group_resolves_in_the_caller_s_coroutine(&self) { todo!("translate CallExpression at Kotlin line 348") }

    pub fn batch_selection_view_uses_any_member_semantics_through_field_navigation(&self) {
        let details_selection = TestSelectionSet::new(self.details_type, set_of(self.summary_field));
        let first = TestContext::new("first".to_owned(), TestSelectionSet::new(self.node_type, set_of(self.name_field, self.details_field), set_of(self.node_type.name, self.specialized_node_type.name), map_of(todo!("translate BinaryExpression at Kotlin line 371"))));
        let second = TestContext::new("second".to_owned(), TestSelectionSet::new(self.node_type, set_of(self.price_field)));
        let selections = vec![first, second].selections();
        assert_same(self.node_type, selections.internal_type());
        assert!(selections.contains(self.name_field));
        assert!(selections.contains(self.price_field));
        assert!(selections.selected_field_coordinates().contains(self.details_field.coordinate()));
        assert!(selections.requests_type(self.specialized_node_type));
        assert!(selections.selection_set_for(self.details_field).contains(self.summary_field));
    }

    pub fn batch_selection_view_combines_empty_and_non_engine_selections_with_matching_root_types(&self) {
        let contexts = vec![TestContext::new("empty".to_owned(), SelectionSet::empty(self.node_type)), TestContext::new("selected".to_owned(), TestSelectionSet::new(self.node_type, set_of(self.name_field)))];
        let selections = contexts.selections();
        assert_same(self.node_type, selections.internal_type());
        assert!(selections.contains(self.name_field));
        assert_false(selections.contains(self.price_field));
    }

    pub fn batch_selection_view_accepts_selections_from_the_mock_factory(&self) {
        let factory = MockSelectionSetFactory::new(mockk());
        let contexts = vec![TestContext::new("mock".to_owned(), factory.selections_on(self.node_type, "name".to_owned(), HashMap::new())), TestContext::new("empty".to_owned(), SelectionSet::empty(self.node_type))];
        let selections = contexts.selections();
        assert_same(self.node_type, selections.internal_type());
        assert!(selections.contains(self.name_field));
    }

    pub fn batch_selection_view_rejects_mismatched_root_types(&self) {
        let other_type = todo!("translate ObjectLiteralExpression at Kotlin line 419");
        let contexts = vec![TestContext::new("first".to_owned(), TestSelectionSet::new(self.node_type)), TestContext::new("second".to_owned(), TestSelectionSet::new(other_type))];
        let failure = todo!("translate CallExpression at Kotlin line 428");
        assert_eq!("All selections in a batch view must describe the same type".to_owned(), failure.message);
    }

    pub fn custom_selections_without_metadata_remain_inspectable_but_cannot_be_batched(&self) {
        let selections = todo!("translate ObjectLiteralExpression at Kotlin line 435");
        assert!(selections.contains(self.name_field));
        let failure = todo!("translate CallExpression at Kotlin line 438");
        assert_eq!("Custom SelectionSet implementations used by the framework must implement InternalSelectionSet".to_owned(), failure.message);
    }

    pub fn empty_batches_return_an_empty_map_without_invoking_the_callback(&self) { todo!("translate CallExpression at Kotlin line 450") }

    fn value(&self, value: String) -> FieldValue<TestNode> { FieldValue::of_value(TestNode::new(value)) }

    async fn time_out_recording(&self, timeout: CompletableDeferred<TimeoutCancellationException>) {
        todo!("translate TryExpression at Kotlin line 471");
    }

    fn coordinate(&self) -> FieldCoordinate { FieldCoordinate::new(containing_type.name, name) }
}

pub struct BatchingTest_TestNode {
    pub value: String,
}

impl BatchingTest_TestNode {
    pub fn new(value: String) -> Self {
        Self { value }
    }
}

pub struct BatchingTest_SpecializedNode {

}

impl BatchingTest_SpecializedNode {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct BatchingTest_Details {

}

impl BatchingTest_Details {
    pub fn new() -> Self {
        Self {  }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct BatchingTest_TestField<T> {
    pub name: String,
    pub containing_type: Type<T>,
}

impl<T> BatchingTest_TestField<T> {
    pub fn new(name: String, containing_type: Type<T>) -> Self {
        Self { name, containing_type }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct BatchingTest_TestCompositeField<T, R> {
    pub name: String,
    pub containing_type: Type<T>,
    pub type_: Type<R>,
}

impl<T, R> BatchingTest_TestCompositeField<T, R> {
    pub fn new(name: String, containing_type: Type<T>, type_: Type<R>) -> Self {
        Self { name, containing_type, type_ }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct BatchingTest_TestSelectionSet<T> {
    pub type_: Type<T>,
    fields: HashSet<Field<T>>,
    requested_types: HashSet<String>,
    field_selections: HashMap<Field<KotlinAny>, SelectionSet<KotlinAny>>,
}

impl<T> BatchingTest_TestSelectionSet<T> {
    pub fn new(type_: Type<T>, fields: HashSet<Field<T>>, requested_types: HashSet<String>, field_selections: HashMap<Field<KotlinAny>, SelectionSet<KotlinAny>>) -> Self {
        Self { type_, fields, requested_types, field_selections }
    }

    pub fn selected_field_coordinates(&self) -> HashSet<FieldCoordinate> { self.fields.todo!("translate CallExpression at Kotlin line 502") }

    pub fn contains<U>(&self, field: Field<U>) -> bool { self.fields.contains(field) }

    pub fn requests_type<U>(&self, type_: Type<U>) -> bool { todo!("translate BinaryExpression at Kotlin line 506") }

    pub fn selection_set_for<U, R>(&self, field: CompositeField<U, R>) -> SelectionSet<R> { todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 509").unwrap_or_else(|| SelectionSet::empty(field.type_)) }
}

pub struct BatchingTest_TestContext {
    value: String,
    selection_set: SelectionSet<TestNode>,
    pub delegate: SelectiveNodeExecutionContext<TestNode>,
}

impl BatchingTest_TestContext {
    pub fn new(value: String, selection_set: SelectionSet<TestNode>, delegate: SelectiveNodeExecutionContext<TestNode>) -> Self {
        Self { value, selection_set, delegate }
    }

    pub fn selections(&self) -> SelectionSet<TestNode> { self.selection_set }

    pub fn equals(&self, other: Option<KotlinAny>) -> bool { todo!("translate IsExpression at Kotlin line 519") && self.value == other.value }

    pub fn hash_code(&self) -> i32 { self.value.hash_code() }
}
