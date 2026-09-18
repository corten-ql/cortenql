// Draft only. Source core/shared/codegen/src/test/kotlin/viaduct/codegen/ct/KmToCtTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 7
pub struct KmToCtTest {

}

impl KmToCtTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn ct_class_make_nested_class_fixed_deeply_nested(&self) {
        let cp = ClassPool::new(true);
        let root = cp.make_class("Root".to_owned());
        let a = root.make_nested_class_fixed("A".to_owned(), 0);
        let b = root.make_nested_class_fixed("B".to_owned(), 0);
        a.make_nested_class_fixed("AA".to_owned(), 0);
        b.make_nested_class_fixed("BA".to_owned(), 0);
        assert_eq!(set_of(NestEdge::new(a, root, "A".to_owned(), 25), NestEdge::new(b, root, "B".to_owned(), 25)), root.nested_edges.to_set());
    }
}
