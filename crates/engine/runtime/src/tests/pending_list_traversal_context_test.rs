// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/PendingListTraversalContextTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 18
pub struct PendingListTraversalContextTest {

}

impl PendingListTraversalContextTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn pending_list_can_complete_outside_the_request_coroutine_context(&self) {
        complete_on_external_thread("items".to_owned(), "{ value }".to_owned(), vec![map_of(todo!("translate BinaryExpression at Kotlin line 24")), map_of(todo!("translate BinaryExpression at Kotlin line 24"))]);
    }

    pub fn pending_object_with_a_ready_nested_list_can_complete_outside_the_request_coroutine_context(&self) {
        complete_on_external_thread("container".to_owned(), "{ items { value } }".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 33")));
    }

    fn complete_on_external_thread<T>(&self, field_name: String, selections: String, payload: T) -> Inferred { todo!("translate CallExpression at Kotlin line 41") }
}
