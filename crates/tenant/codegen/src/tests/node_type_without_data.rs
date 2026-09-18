// Draft only. Source core/tenant/codegen/src/test/kotlin/viaduct/types/pointers/NodeTypeWithoutData.kt
use std::collections::{HashMap, HashSet};
use crate::tests::query_descriptor::QueryDescriptor;
use crate::tests::query_selection_context::QuerySelectionContext;

// Kotlin line 6
pub type GlobalID = String;

// Kotlin line 8
pub trait BaseNodeTypeWithoutData<OutputType> {
    fn get_for_subselection(&self, subselection_field_names: Vec<String>, query_selection_context: Option<QuerySelectionContext>) -> Inferred { self }
}

// Kotlin line 15
pub trait NodeTypeWithoutData<OutputType> {
    async fn get_key(&self) -> QueryDescriptor<GlobalID> {
        todo!("map exception to Result at Kotlin line 17");
    }
    async fn get_field_by_name(&self, field_name: String) -> Option<KotlinAny> {
        todo!("map exception to Result at Kotlin line 23");
    }
}
