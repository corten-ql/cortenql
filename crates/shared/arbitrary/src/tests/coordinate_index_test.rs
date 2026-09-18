// Draft only. Source core/shared/arbitrary/src/test/kotlin/viaduct/arbitrary/graphql/CoordinateIndexTest.kt
use std::collections::{HashMap, HashSet};
use crate::tests::kotest_property_base::KotestPropertyBase;
use vd_engine_api::engine_schema::EngineSchema;

// Kotlin line 16
pub struct CoordinateIndexTest {
    all_coords: HashSet<TypeOrFieldCoordinate>,
}

impl CoordinateIndexTest {
    pub fn new() -> Self {
        Self { all_coords: todo!("derive property at Kotlin line 133") }
    }

    pub fn ordering_is_stable_for_the_same_seed(&self) { todo!("translate CallExpression at Kotlin line 19") }

    pub fn indexed_item_is_not_included_in_before(&self) { todo!("translate CallExpression at Kotlin line 36") }

    pub fn indexed_item_is_not_included_in_after(&self) { todo!("translate CallExpression at Kotlin line 51") }

    pub fn before_items_have_lower_index(&self) { todo!("translate CallExpression at Kotlin line 66") }

    pub fn after_items_have_higher_index(&self) { todo!("translate CallExpression at Kotlin line 82") }

    pub fn before_and_after_are_complements(&self) { todo!("translate CallExpression at Kotlin line 98") }

    pub fn comparator(&self) { todo!("translate CallExpression at Kotlin line 112") }
}
