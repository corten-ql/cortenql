// Draft only. Source core/tenant/ksp/src/test/kotlin/viaduct/ksp/validation/ResolverFragmentSpecTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 9
pub struct ResolverFragmentSpecTest {

}

impl ResolverFragmentSpecTest {
    pub fn new() -> Self {
        Self {  }
    }

    fn create_spec(&self, package_name: String, class_name: String, source_file_name: String, type_name: String, fragment_type: ResolverFragmentType, fragment: String) -> ResolverFragmentSpec { ResolverFragmentSpec::new(fragment, Metadata::new(package_name, class_name, source_file_name, type_name, fragment_type)) }
}

pub struct ResolverFragmentSpecTest_SerializationRoundTrip {

}

impl ResolverFragmentSpecTest_SerializationRoundTrip {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn round_trip_serialization_preserves_all_metadata(&self) {
        let spec = create_spec(ResolverFragmentType::object, "fragment _ on User { id name }".to_owned());
        let serialized = spec.to_string();
        let reparsed = ResolverFragmentSpec::from_string(serialized);
        assert_eq!(spec.metadata.full_class_name, reparsed.metadata.full_class_name);
        assert_eq!(spec.metadata.source_file_name, reparsed.metadata.source_file_name);
        assert_eq!(spec.metadata.type_name, reparsed.metadata.type_name);
        assert_eq!(spec.metadata.fragment_type, reparsed.metadata.fragment_type);
        assert_eq!(spec.fragment, reparsed.fragment);
    }

    pub fn serialization_format_uses_metadata_tags(&self) {
        let spec = create_spec();
        let serialized = spec.to_string();
        assert!(serialized.starts_with("# <METADATA>".to_owned()));
        assert!(serialized.contains("</METADATA>".to_owned()));
        assert!(serialized.contains("\"className\":\"UserResolver\"".to_owned()));
        assert!(serialized.contains("\"typeName\":\"User\"".to_owned()));
        assert!(serialized.contains("\"fragmentType\":\"OBJECT\"".to_owned()));
    }
}

pub struct ResolverFragmentSpecTest_FromString {

}

impl ResolverFragmentSpecTest_FromString {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn parses_valid_metadata_block(&self) {
        let input = todo!("translate StringTemplateExpression at Kotlin line 65").trim_indent();
        let spec = ResolverFragmentSpec::from_string(input);
        assert_eq!("com.airbnb.UserResolver".to_owned(), spec.metadata.full_class_name);
        assert_eq!("UserResolver.kt".to_owned(), spec.metadata.source_file_name);
        assert_eq!("User".to_owned(), spec.metadata.type_name);
        assert_eq!(ResolverFragmentType::object, spec.metadata.fragment_type);
        assert_eq!("fragment _ on User { id }".to_owned(), spec.fragment);
    }

    pub fn throws_when_metadata_block_is_missing(&self) {
        let input = "fragment _ on User { id }".to_owned();
        let exception = todo!("translate CallExpression at Kotlin line 83");
        assert!(todo!("translate PostfixExpression at Kotlin line 87").contains("No metadata block found".to_owned()));
    }

    pub fn throws_when_fragment_content_is_blank(&self) {
        let input = todo!("translate StringTemplateExpression at Kotlin line 92").trim_indent();
        let exception = todo!("translate CallExpression at Kotlin line 96");
        assert!(todo!("translate PostfixExpression at Kotlin line 100").contains("Fragment content cannot be blank".to_owned()));
    }

    pub fn parses_multiline_fragment_content(&self) {
        let input = todo!("translate StringTemplateExpression at Kotlin line 105").trim_indent();
        let spec = ResolverFragmentSpec::from_string(input);
        assert!(spec.fragment.contains("id".to_owned()));
        assert!(spec.fragment.contains("name".to_owned()));
        assert!(spec.fragment.contains("email".to_owned()));
    }
}

pub struct ResolverFragmentSpecTest_DerivedProperties {

}

impl ResolverFragmentSpecTest_DerivedProperties {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn full_class_name_combines_package_name_and_class_name(&self) {
        let spec = create_spec("com.airbnb.viaduct.resolvers".to_owned(), "UserResolver".to_owned());
        assert_eq!("com.airbnb.viaduct.resolvers.UserResolver".to_owned(), spec.metadata.full_class_name);
    }

    pub fn full_class_name_handles_empty_package_name(&self) {
        let spec = create_spec("".to_owned(), "UserResolver".to_owned());
        assert_eq!("UserResolver".to_owned(), spec.metadata.full_class_name);
    }
}
