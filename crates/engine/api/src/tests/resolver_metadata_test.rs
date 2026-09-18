// Draft only. Source core/engine/api/src/test/kotlin/viaduct/engine/api/ResolverMetadataTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 7
pub struct ResolverMetadataTest {

}

impl ResolverMetadataTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn to_tag_string_returns_flavor_colon_name(&self) {
        let metadata = ResolverMetadata::for_modern("User.name".to_owned());
        assert_eq!("modern:User.name".to_owned(), metadata.to_tag_string());
    }

    pub fn to_tag_string_for_mock_resolver_includes_mock_as_flavor(&self) {
        let metadata = ResolverMetadata::for_mock("mock-field-unbatched-resolver".to_owned());
        assert_eq!("mock:mock-field-unbatched-resolver".to_owned(), metadata.to_tag_string());
    }

    pub fn is_remote_defaults_to_false(&self) {
        let metadata = ResolverMetadata::for_modern("User.name".to_owned());
        assert_eq!(false, metadata.is_remote);
    }

    pub fn to_tag_string_returns_the_same_instance_on_every_call_and_follows_copies(&self) {
        let metadata = ResolverMetadata::for_modern("User.name".to_owned());
        assert_same(metadata.to_tag_string(), metadata.to_tag_string());
        assert_eq!("modern:User.email".to_owned(), metadata.copy("User.email".to_owned()).to_tag_string());
    }
}
