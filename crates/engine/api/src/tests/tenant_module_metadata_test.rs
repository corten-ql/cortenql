// Draft only. Source core/engine/api/src/test/kotlin/viaduct/engine/api/TenantModuleMetadataTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 7
pub struct TenantModuleMetadataTest {

}

impl TenantModuleMetadataTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn from_map_extracts_name_from_map(&self) {
        let metadata = TenantModuleMetadata::from_map(map_of(todo!("translate BinaryExpression at Kotlin line 10")));
        assert_eq!("viaduct-data-wishlist".to_owned(), metadata.name);
    }

    pub fn from_map_returns_null_name_when_key_is_absent(&self) {
        let metadata = TenantModuleMetadata::from_map(HashMap::new());
        assert_null(metadata.name);
    }

    pub fn from_map_returns_null_name_when_map_has_other_keys(&self) {
        let metadata = TenantModuleMetadata::from_map(map_of(todo!("translate BinaryExpression at Kotlin line 24")));
        assert_null(metadata.name);
    }

    pub fn empty_singleton_has_null_name(&self) {
        assert_null(TenantModuleMetadata::empty::name);
    }
}
