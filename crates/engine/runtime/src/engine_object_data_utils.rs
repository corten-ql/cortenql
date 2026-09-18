// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/EngineObjectDataUtils.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_selection_set::EngineSelectionSet;

// Kotlin line 9
pub struct EngineObjectDataUtils {
    introspection_fields: Inferred,
}

impl EngineObjectDataUtils {
    pub fn new() -> Self {
        Self { introspection_fields: vec![Introspection::type_name_meta_field_def, Introspection::schema_meta_field_def, Introspection::type_meta_field_def].todo!("translate CallExpression at Kotlin line 14") }
    }

    pub fn maybe_subselections(&self, object_type: GraphQLObjectType, field_name: String, selection_name: String, selection_set: EngineSelectionSet) -> Option<EngineSelectionSet> {
        let field = object_type.get_field(field_name).unwrap_or_else(|| self.introspection_fields[field_name]).unwrap_or_else(|| error(todo!("translate StringTemplateExpression at Kotlin line 30")));
        return if todo!("translate IsExpression at Kotlin line 31") {
            selection_set.selection_set_for_selection(object_type.name, selection_name);
        } else {
            None;
        };
    }
}
