// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/execution/FieldChildPlan.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::coordinate::Coordinate;
use vd_engine_api::required_selection_set::RequiredSelectionSet;

// Kotlin line 7
#[derive(Debug, Clone, PartialEq)]
pub struct FieldChildPlan {
    pub required_selection_set_id: Id,
    pub query_plan_parent_type: GraphQLCompositeType,
    pub origin_coordinate: Coordinate,
}

impl FieldChildPlan {
    pub fn new(required_selection_set_id: Id, query_plan_parent_type: GraphQLCompositeType, origin_coordinate: Coordinate) -> Self {
        Self { required_selection_set_id, query_plan_parent_type, origin_coordinate }
    }
}
