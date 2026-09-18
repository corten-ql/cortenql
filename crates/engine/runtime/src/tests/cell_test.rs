// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/CellTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 16
pub struct CellTest {
    test_scope: Inferred,
}

impl CellTest {
    pub fn new() -> Self {
        Self { test_scope: CoroutineScope::new(Dispatchers::default + SupervisorJob::new()) }
    }

    pub fn set_max_slots(&self) {
        todo!("translate CallExpression at Kotlin line 21");
    }

    pub fn attempt_to_create_with_invalid_number_of_slots(&self) {
        todo!("translate CallExpression at Kotlin line 37");
        todo!("translate CallExpression at Kotlin line 38");
    }

    pub fn write_then_read(&self) {
        todo!("translate CallExpression at Kotlin line 43");
    }

    pub fn read_then_write(&self) {
        todo!("translate CallExpression at Kotlin line 66");
    }

    pub fn compute_if_unclaimed_throws_if_already_claimed(&self) {
        todo!("translate CallExpression at Kotlin line 85");
    }

    pub fn compute_block_throws(&self) {
        todo!("translate CallExpression at Kotlin line 101");
    }

    pub fn did_not_set_all_slots(&self) {
        todo!("translate CallExpression at Kotlin line 118");
    }

    pub fn set_slot_more_than_once(&self) {
        todo!("translate CallExpression at Kotlin line 138");
    }

    pub fn set_negative_slot_no(&self) {
        let cell = Cell::create(1);
        let e = todo!("translate CallExpression at Kotlin line 155");
        assert!(todo!("translate PostfixExpression at Kotlin line 160").contains("Invalid slotNo -1".to_owned()));
    }

    pub fn set_too_large_slot_no(&self) {
        let cell = Cell::create(1);
        let e = todo!("translate CallExpression at Kotlin line 166");
        assert!(todo!("translate PostfixExpression at Kotlin line 171").contains("Invalid slotNo 1".to_owned()));
    }
}
