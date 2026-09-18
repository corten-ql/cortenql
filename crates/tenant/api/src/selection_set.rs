// Draft only. Source core/tenant/api/src/main/kotlin/viaduct/api/select/SelectionSet.kt
use std::collections::{HashMap, HashSet};
use crate::composite_field::CompositeField;
use crate::field::Field;
use crate::type_::Type;
use crate::composite_output::CompositeOutput;
use vd_shared_apiannotations::experimental_api::ExperimentalApi;
use vd_shared_apiannotations::internal_api::InternalApi;
use vd_shared_apiannotations::stable_api::StableApi;

// Kotlin line 14
pub trait SelectionSet<T> {
    fn selected_field_coordinates(&self) -> HashSet<FieldCoordinate>;
    fn contains<U>(&self, field: Field<U>) -> bool;
    fn requests_type<U>(&self, type_: Type<U>) -> bool;
    fn selection_set_for<U, R>(&self, field: CompositeField<U, R>) -> SelectionSet<R>;
}

pub struct SelectionSet_Companion {

}

impl SelectionSet_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn empty<T>(&self, type_: Type<T>) -> SelectionSet<T> { EmptySelectionSet::new(type_) }
}

pub struct SelectionSet_NoSelections {
    pub type_: Inferred,
}

impl SelectionSet_NoSelections {
    pub fn new() -> Self {
        Self { type_: todo!("translate ObjectLiteralExpression at Kotlin line 170") }
    }

    pub fn selected_field_coordinates(&self) -> HashSet<FieldCoordinate> { HashSet::new() }

    pub fn contains<U>(&self, field: Field<U>) -> bool { false }

    pub fn requests_type<U>(&self, type_: Type<U>) -> bool { false }

    pub fn selection_set_for<U, R>(&self, field: CompositeField<U, R>) -> SelectionSet<R> { todo!("map exception to Result at Kotlin line 167") }
}

// Kotlin line 177
pub struct EmptySelectionSet<T> {
    pub type_: Type<T>,
}

impl<T> EmptySelectionSet<T> {
    pub fn new(type_: Type<T>) -> Self {
        Self { type_ }
    }

    pub fn selected_field_coordinates(&self) -> HashSet<FieldCoordinate> { HashSet::new() }

    pub fn contains<U>(&self, field: Field<U>) -> bool { false }

    pub fn requests_type<U>(&self, type_: Type<U>) -> bool { false }

    pub fn selection_set_for<U, R>(&self, field: CompositeField<U, R>) -> SelectionSet<R> { SelectionSet::empty(field.type_) }
}
