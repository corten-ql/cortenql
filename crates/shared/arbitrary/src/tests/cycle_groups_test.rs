// Draft only. Source core/shared/arbitrary/src/test/kotlin/viaduct/arbitrary/graphql/CycleGroupsTest.kt
use std::collections::{HashMap, HashSet};
use crate::tests::kotest_property_base::KotestPropertyBase;

// Kotlin line 13
pub struct CycleGroupsTest {

}

impl CycleGroupsTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn empty(&self) { todo!("translate CallExpression at Kotlin line 16") }

    pub fn no_input_types(&self) {
        let schema = "type Foo { x: Int }".to_owned().as_viaduct_schema;
        let all = CycleGroups::all_input_cycles(schema);
        let hard = CycleGroups::mandatory_input_cycles(schema);
        assert_eq!(CycleGroups::empty, all);
        assert_eq!(CycleGroups::empty, hard);
    }

    pub fn acyclic_input_types(&self) {
        let schema = todo!("translate StringTemplateExpression at Kotlin line 32").as_viaduct_schema;
        let all = CycleGroups::all_input_cycles(schema);
        let hard = CycleGroups::mandatory_input_cycles(schema);
        assert_eq!(CycleGroups::empty, all);
        assert_eq!(CycleGroups::empty, hard);
    }

    pub fn nullable_self_loop(&self) {
        let schema = "input Inp { inp: Inp }".to_owned().as_viaduct_schema;
        let all = CycleGroups::all_input_cycles(schema);
        let hard = CycleGroups::mandatory_input_cycles(schema);
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 49")), all.map);
        assert_eq!(CycleGroups::empty, hard);
    }

    pub fn nullable_2_type_cycle(&self) {
        let schema = todo!("translate StringTemplateExpression at Kotlin line 55").as_viaduct_schema;
        let all = CycleGroups::all_input_cycles(schema);
        let hard = CycleGroups::mandatory_input_cycles(schema);
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 62"), todo!("translate BinaryExpression at Kotlin line 62")), all.map);
        assert_eq!(CycleGroups::empty, hard);
    }

    pub fn nullable_2_type_cycle_with_observer(&self) {
        let schema = todo!("translate StringTemplateExpression at Kotlin line 68").as_viaduct_schema;
        let all = CycleGroups::all_input_cycles(schema);
        let hard = CycleGroups::mandatory_input_cycles(schema);
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 76"), todo!("translate BinaryExpression at Kotlin line 76")), all.map);
        assert_eq!(CycleGroups::empty, hard);
    }

    pub fn non_nullable_cycle_with_lists(&self) {
        let schema = todo!("translate StringTemplateExpression at Kotlin line 82").as_viaduct_schema;
        let all = CycleGroups::all_input_cycles(schema);
        let hard = CycleGroups::mandatory_input_cycles(schema);
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 89"), todo!("translate BinaryExpression at Kotlin line 89")), all.map);
        assert_eq!(CycleGroups::empty, hard);
    }

    pub fn non_null_recursion(&self) {
        let schema = "input Inp { inp: Inp! }".to_owned().as_viaduct_schema;
        let all = CycleGroups::all_input_cycles(schema);
        let hard = CycleGroups::mandatory_input_cycles(schema);
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 100")), all.map);
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 101")), hard.map);
    }

    pub fn non_null_co_recursion(&self) {
        let schema = todo!("translate StringTemplateExpression at Kotlin line 107").as_viaduct_schema;
        let all = CycleGroups::all_input_cycles(schema);
        let hard = CycleGroups::mandatory_input_cycles(schema);
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 114"), todo!("translate BinaryExpression at Kotlin line 114")), all.map);
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 115"), todo!("translate BinaryExpression at Kotlin line 115")), hard.map);
    }

    pub fn co_recursion_with_mixed_nullability(&self) {
        let schema = todo!("translate StringTemplateExpression at Kotlin line 120").as_viaduct_schema;
        let all = CycleGroups::all_input_cycles(schema);
        let hard = CycleGroups::mandatory_input_cycles(schema);
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 127"), todo!("translate BinaryExpression at Kotlin line 127")), all.map);
        assert_eq!(CycleGroups::empty, hard);
    }

    pub fn co_recursion_with_nullable_oneof(&self) {
        let schema = todo!("translate StringTemplateExpression at Kotlin line 133").as_viaduct_schema;
        let all = CycleGroups::all_input_cycles(schema);
        let hard = CycleGroups::mandatory_input_cycles(schema);
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 140"), todo!("translate BinaryExpression at Kotlin line 140")), all.map);
        assert_eq!(CycleGroups::empty, hard);
    }

    pub fn co_recursion_with_non_nullable_oneof(&self) {
        let schema = todo!("translate StringTemplateExpression at Kotlin line 146").as_viaduct_schema;
        let all = CycleGroups::all_input_cycles(schema);
        let hard = CycleGroups::mandatory_input_cycles(schema);
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 153"), todo!("translate BinaryExpression at Kotlin line 153")), all.map);
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 154"), todo!("translate BinaryExpression at Kotlin line 154")), hard.map);
    }
}
