// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/JSONScalarConformanceTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 8
pub struct JSONScalarConformanceTest {

}

impl JSONScalarConformanceTest {
    pub fn new() -> Self {
        Self {  }
    }

    fn check(&self, json_value: Option<KotlinAny>) {
        todo!("translate CallExpression at Kotlin line 11");
    }

    pub fn null_value(&self) {
        assert!(None);
    }

    pub fn scalar_value(&self) {
        assert!(1);
    }

    pub fn map_value(&self) {
        assert!(map_of(todo!("translate BinaryExpression at Kotlin line 36")));
    }

    pub fn nested_map_value(&self) {
        assert!(map_of(todo!("translate BinaryExpression at Kotlin line 41")));
    }

    pub fn list_value(&self) {
        assert!(vec![1, 2, None]);
    }

    pub fn heterogenous_list_value(&self) {
        assert!(vec![1, map_of(todo!("translate BinaryExpression at Kotlin line 51"))]);
    }

    pub fn nested_list_value(&self) {
        assert!(vec![vec![1, 2], None, vec![3, None]]);
    }

    pub fn list_of_maps_value(&self) {
        assert!(vec![map_of(todo!("translate BinaryExpression at Kotlin line 61")), map_of(todo!("translate BinaryExpression at Kotlin line 61"))]);
    }
}
