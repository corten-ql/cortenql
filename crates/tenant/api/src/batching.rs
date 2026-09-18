// Draft only. Source core/tenant/api/src/main/kotlin/viaduct/api/batch/Batching.kt
use std::collections::{HashMap, HashSet};
use crate::field_value::FieldValue;
use crate::node_execution_context::SelectiveNodeExecutionContext;
use crate::internal_selection_set::InternalSelectionSet;
use crate::internal_selection_set::internal_type;
use crate::field::Field;
use crate::type_::Type;
use crate::field_coordinate::FieldCoordinate;
use crate::selection_set::SelectionSet;
use crate::composite_output::CompositeOutput;
use crate::node_object::NodeObject;
use vd_shared_apiannotations::experimental_api::ExperimentalApi;
use vd_shared_apiannotations::internal_api::InternalApi;
use vd_shared_errors::exceptions::result_of_suspend;

// Kotlin line 22
pub async fn batch_by_same_selection<T, C>(contexts: Vec<C>, resolve: Box<dyn Fn(Group<T, C, SelectionSet<T>>) -> HashMap<C, FieldValue<T>>>) -> HashMap<C, FieldValue<T>> { batch_by_custom_grouping(contexts, todo!("translate LambdaExpression at Kotlin line 39"), resolve) }

// Kotlin line 43
pub async fn batch_by_own_fields<T, C>(contexts: Vec<C>, resolve: Box<dyn Fn(Group<T, C, HashSet<FieldCoordinate>>) -> HashMap<C, FieldValue<T>>>) -> HashMap<C, FieldValue<T>> { batch_by_custom_grouping(contexts, todo!("translate CallableReferenceExpression at Kotlin line 85"), resolve) }

// Kotlin line 89
pub async fn batch_by_custom_grouping<T, C, K>(contexts: Vec<C>, group_by: Box<dyn Fn(SelectionSet<T>) -> K>, resolve: Box<dyn Fn(Group<T, C, K>) -> HashMap<C, FieldValue<T>>>) -> HashMap<C, FieldValue<T>> {
    let groups = contexts.todo!("translate CallExpression at Kotlin line 106");
    if groups.is_empty() { return HashMap::new() };
    if groups.len() == 1 {
        todo!("translate DestructuringDeclaration at Kotlin line 109");
        return resolve_group(key, group_contexts, resolve);
    };
    let group_results = todo!("translate CallExpression at Kotlin line 112");
    return linked_map_of().todo!("translate CallExpression at Kotlin line 115");
}

// Kotlin line 118
async fn resolve_group<T, C, K>(key: K, group_contexts: Vec<C>, resolve: Box<dyn Fn(Group<T, C, K>) -> HashMap<C, FieldValue<T>>>) -> HashMap<C, FieldValue<T>> {
    let allowed_contexts = group_contexts.to_set();
    return todo!("translate CallExpression at Kotlin line 125").todo!("translate CallExpression at Kotlin line 131");
}

// Kotlin line 134
pub fn selections<T, C>(receiver: Vec<C>) -> SelectionSet<T> {
    todo!("translate CallExpression at Kotlin line 144");
    return AnySelections::new(todo!("translate CallExpression at Kotlin line 147"));
}

// Kotlin line 150
pub struct GroupImpl<T, C, K> {
    pub contexts: Vec<C>,
    pub key: K,
    pub selections: SelectionSet<T>,
}

impl<T, C, K> GroupImpl<T, C, K> {
    pub fn new(contexts: Vec<C>, key: K) -> Self {
        Self { contexts, key, selections: AnySelections::new(contexts.todo!("translate CallExpression at Kotlin line 158")) }
    }
}

// Kotlin line 161
pub struct AnySelections<T> {
    members: Vec<SelectionSet<T>>,
    pub type_: Type<T>,
}

impl<T> AnySelections<T> {
    pub fn new(members: Vec<SelectionSet<T>>) -> Self {
        Self { members, type_: members.first().internal_type() }
    }

    pub fn selected_field_coordinates(&self) -> HashSet<FieldCoordinate> { self.members.todo!("translate CallExpression at Kotlin line 175") }

    pub fn contains<U>(&self, field: Field<U>) -> bool { self.members.todo!("translate CallExpression at Kotlin line 177") }

    pub fn requests_type<U>(&self, type_: Type<U>) -> bool { self.members.todo!("translate CallExpression at Kotlin line 179") }

    pub fn selection_set_for<U, R>(&self, field: CompositeField<U, R>) -> SelectionSet<R> { AnySelections::new(self.members.todo!("translate CallExpression at Kotlin line 181")) }
}
