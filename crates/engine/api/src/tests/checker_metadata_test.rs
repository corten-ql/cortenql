// Draft only. Source core/engine/api/src/test/kotlin/viaduct/engine/api/CheckerMetadataTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 6
pub struct CheckerMetadataTest {

}

impl CheckerMetadataTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn to_tag_string_with_field_name(&self) {
        let metadata = CheckerMetadata::new("Himeji".to_owned(), "User".to_owned(), "email".to_owned());
        assert_eq!("Himeji:User.email".to_owned(), metadata.to_tag_string());
    }

    pub fn to_tag_string_without_field_name(&self) {
        let metadata = CheckerMetadata::new("Gandalf".to_owned(), "Query".to_owned());
        assert_eq!("Gandalf:Query".to_owned(), metadata.to_tag_string());
    }
}
