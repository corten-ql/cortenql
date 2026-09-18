// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/mat/MatPathTest.kt
use std::collections::{HashMap, HashSet};
use crate::object_engine_result::ObjectEngineResult;

// Kotlin line 9
pub struct MatPathTest {
    root_type: Inferred,
    child_type: Inferred,
    grandchild_type: Inferred,
}

impl MatPathTest {
    pub fn new() -> Self {
        Self { root_type: object_type("Root".to_owned()), child_type: object_type("Child".to_owned()), grandchild_type: object_type("Grandchild".to_owned()) }
    }

    pub fn terminal_type_is_root_type_for_an_empty_path(&self) {
        let path = MatPath::new(self.root_type);
        assert_eq!(vec![], path.segments);
        assert_same(self.root_type, path.terminal_type);
    }

    pub fn terminal_type_is_the_last_segment_type(&self) {
        let child = MatPath::Segment::new(self.child_type, ObjectEngineResult::Key::new("child".to_owned(), "childAlias".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 29"))));
        let grandchild = MatPath::Segment::new(self.grandchild_type, ObjectEngineResult::Key::new("grandchild".to_owned()), vec![1, 2]);
        let path = MatPath::new(self.root_type, vec![child, grandchild]);
        assert_eq!(vec![child, grandchild], path.segments);
        assert_same(self.grandchild_type, path.terminal_type);
    }

    fn object_type(&self, name: String) -> GraphQLObjectType { GraphQLObjectType::new_object()::name(name)::build() }
}
