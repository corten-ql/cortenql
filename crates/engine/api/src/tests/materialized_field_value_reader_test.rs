// Draft only. Source core/engine/api/src/test/kotlin/viaduct/engine/api/spi/MaterializedFieldValueReaderTest.kt
use std::collections::{HashMap, HashSet};
use crate::engine_object_data::EngineObjectData;
use crate::resolution_policy::ResolutionPolicy;
use crate::resolved_engine_object_data::ResolvedEngineObjectData;

// Kotlin line 22
pub struct MaterializedFieldValueReaderTest {

}

impl MaterializedFieldValueReaderTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn ready_reads_preserve_values_nulls_and_missing_fields(&self) {
        let type_ = mockk();
        let source = ResolvedEngineObjectData::new(type_, map_of(todo!("translate BinaryExpression at Kotlin line 26"), todo!("translate BinaryExpression at Kotlin line 26")));
        assert_eq!(ReadResult::new("Ada".to_owned(), false), MaterializedFieldValueReader::default::read_if_ready(source, "name".to_owned(), "alias".to_owned()));
        assert_eq!(ReadResult::new(None, false), MaterializedFieldValueReader::default::read_if_ready(source, "present".to_owned(), "alias".to_owned()));
        assert_eq!(ReadResult::new(None, true), MaterializedFieldValueReader::default::read_if_ready(source, "missing".to_owned(), "alias".to_owned()));
    }

    pub fn ready_reads_defer_asynchronous_sources_and_readers_that_have_not_opted_in(&self) {
        let source = mockk();
        let custom = todo!("translate CallExpression at Kotlin line 36");
        assert_null(MaterializedFieldValueReader::default::read_if_ready(source, "name".to_owned(), "alias".to_owned()));
        assert_null(custom.read_if_ready(source, "name".to_owned(), "alias".to_owned()));
        todo!("translate CallExpression at Kotlin line 40");
    }

    pub fn ready_reads_propagate_getter_failure_and_cancellation(&self) {
        let source = mockk();
        todo!("translate ForExpression at Kotlin line 46");
    }

    pub fn ready_reads_tolerate_enumeration_failures_but_propagate_cancellation(&self) {
        let source = mockk();
        todo!("translate BinaryExpression at Kotlin line 55");
        todo!("translate BinaryExpression at Kotlin line 56");
        assert_eq!(ReadResult::new(None, false), MaterializedFieldValueReader::default::read_if_ready(source, "name".to_owned(), "alias".to_owned()));
        let cancellation = CancellationException::new("cancelled".to_owned());
        todo!("translate BinaryExpression at Kotlin line 60");
        assert_same(cancellation, todo!("translate CallExpression at Kotlin line 61"));
    }

    pub fn default_coverage_policy_preserves_inherited_ownership(&self) {
        let source = mockk();
        todo!("translate ForExpression at Kotlin line 68");
    }

    pub fn default_reads_schema_name_without_enumerating_selections_for_a_value(&self) { todo!("translate CallExpression at Kotlin line 75") }

    pub fn default_distinguishes_explicit_null_from_missing_field(&self) { todo!("translate CallExpression at Kotlin line 85") }

    pub fn default_tolerates_unavailable_selection_enumeration(&self) { todo!("translate CallExpression at Kotlin line 96") }

    pub fn default_propagates_cancellation_from_selection_enumeration(&self) {
        let source = mockk();
        let cancellation = CancellationException::new("Cancelled read".to_owned());
        todo!("translate BinaryExpression at Kotlin line 108");
        todo!("translate BinaryExpression at Kotlin line 109");
        assert_same(cancellation, todo!("translate CallExpression at Kotlin line 113"));
    }

    pub fn default_propagates_field_read_failures(&self) {
        let source = mockk();
        let failure = IllegalStateException::new("Resolution failed".to_owned());
        todo!("translate BinaryExpression at Kotlin line 123");
        assert_same(failure, todo!("translate CallExpression at Kotlin line 127"));
        assert_same(failure, todo!("translate CallExpression at Kotlin line 133"));
    }
}
