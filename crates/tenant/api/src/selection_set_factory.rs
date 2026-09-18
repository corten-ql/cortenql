// Draft only. Source core/tenant/api/src/main/kotlin/viaduct/api/internal/select/SelectionSetFactory.kt
use std::collections::{HashMap, HashSet};
use crate::selections::Selections;
use crate::type_::Type;
use crate::selection_set::SelectionSet;
use crate::composite_output::CompositeOutput;
use vd_shared_apiannotations::internal_api::InternalApi;

// Kotlin line 9
pub trait SelectionSetFactory {
    fn selections_on<T>(&self, type_: Type<T>, selections: String, variables: HashMap<String, Option<KotlinAny>>) -> SelectionSet<T>;
}
