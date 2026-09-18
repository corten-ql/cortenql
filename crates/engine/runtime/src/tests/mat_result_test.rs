// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/mat/MatResultTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_object_data::EngineObjectData;

// Kotlin line 9
pub struct MatResultTest {

}

impl MatResultTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn successful_null_source_is_preserved(&self) {
        let coverage = KeyTree::empty;
        let result = MatResult::new(coverage, Result::success(None));
        assert_same(coverage, result.coverage);
        assert!(result.source.is_success);
        assert_null(result.source.get_or_throw());
    }

    pub fn failed_source_is_preserved(&self) {
        let failure = IllegalStateException::new("materialization failed".to_owned());
        let result = MatResult::new(KeyTree::empty, Result::failure(failure));
        assert!(result.source.is_failure);
        assert_same(failure, result.source.exception_or_null());
    }
}
