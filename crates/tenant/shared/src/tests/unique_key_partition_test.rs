// Draft only. Source core/tenant/shared/src/test/kotlin/viaduct/tenant/runtime/jvm/UniqueKeyPartitionTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 6
pub struct UniqueKeyPartitionTest {

}

impl UniqueKeyPartitionTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn empty_input_has_no_groups(&self) {
        assert_eq!(vec![], todo!("translate CallExpression at Kotlin line 9"));
    }

    pub fn unique_input_remains_in_one_stable_group(&self) {
        let values = vec!["A1".to_owned(), "B1".to_owned(), "C1".to_owned()];
        let result = todo!("translate CallExpression at Kotlin line 16");
        assert_eq!(vec![values], result);
    }

    pub fn interleaved_duplicates_are_assigned_by_occurrence_while_preserving_order(&self) {
        let values = vec!["A1".to_owned(), "B1".to_owned(), "A2".to_owned(), "C1".to_owned(), "B2".to_owned()];
        let result = todo!("translate CallExpression at Kotlin line 25");
        assert_eq!(vec![vec!["A1".to_owned(), "B1".to_owned(), "C1".to_owned()], vec!["A2".to_owned(), "B2".to_owned()]], result);
    }

    pub fn group_count_equals_maximum_key_frequency(&self) {
        let values = vec!["A1".to_owned(), "B1".to_owned(), "A2".to_owned(), "A3".to_owned(), "B2".to_owned()];
        let result = todo!("translate CallExpression at Kotlin line 40");
        assert_eq!(vec![vec!["A1".to_owned(), "B1".to_owned()], vec!["A2".to_owned(), "B2".to_owned()], vec!["A3".to_owned()]], result);
    }
}
