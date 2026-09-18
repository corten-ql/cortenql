// Draft only. Source core/tenant/api/src/main/kotlin/viaduct/api/internal/InternalSelectionSet.kt
use std::collections::{HashMap, HashSet};
use crate::type_::Type;
use crate::selection_set::EmptySelectionSet;
use crate::selection_set::SelectionSet;
use crate::composite_output::CompositeOutput;
use vd_shared_apiannotations::internal_api::InternalApi;

// Kotlin line 9
pub trait InternalSelectionSet<T> {
    fn type_(&self) -> Type<T>;
}

// Kotlin line 15
pub fn internal_type<T>(receiver: SelectionSet<T>) -> Type<T> { todo!("translate WhenExpression at Kotlin line 18") }
