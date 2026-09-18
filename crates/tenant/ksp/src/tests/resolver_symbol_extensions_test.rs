// Draft only. Source core/tenant/ksp/src/test/kotlin/viaduct/ksp/ResolverSymbolExtensionsTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 17
pub struct ResolverSymbolExtensionsTest {

}

impl ResolverSymbolExtensionsTest {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct ResolverSymbolExtensionsTest_ExtractTypeNameFromBaseClass {

}

impl ResolverSymbolExtensionsTest_ExtractTypeNameFromBaseClass {
    pub fn new() -> Self {
        Self {  }
    }

    fn create_mock_declaration_with_super_types(&self, super_types: Vec<KSTypeReference>) -> Inferred { todo!("translate CallExpression at Kotlin line 21") }

    pub fn throws_when_declaration_has_no_super_types(&self) {
        let mock_declaration = create_mock_declaration_with_super_types(empty_sequence());
        let exception = todo!("translate CallExpression at Kotlin line 30");
        assert!(todo!("translate SafeQualifiedExpression at Kotlin line 33") == true);
    }

    pub fn throws_when_base_class_is_not_a_ks_class_declaration(&self) {
        let mock_non_class_declaration = mockk(true);
        let mock_type_ref = todo!("translate CallExpression at Kotlin line 39");
        let mock_declaration = create_mock_declaration_with_super_types(sequence_of(mock_type_ref));
        let exception = todo!("translate CallExpression at Kotlin line 46");
        assert!(todo!("translate SafeQualifiedExpression at Kotlin line 49") == true);
    }

    pub fn throws_when_resolver_for_annotation_not_present(&self) {
        let mock_base_class = todo!("translate CallExpression at Kotlin line 54");
        let mock_type_ref = todo!("translate CallExpression at Kotlin line 58");
        let mock_declaration = create_mock_declaration_with_super_types(sequence_of(mock_type_ref));
        let exception = todo!("translate CallExpression at Kotlin line 65");
        assert!(todo!("translate SafeQualifiedExpression at Kotlin line 68") == true);
    }

    pub fn throws_when_type_name_argument_not_found(&self) {
        let mock_annotation = todo!("translate CallExpression at Kotlin line 73");
        let mock_base_class = todo!("translate CallExpression at Kotlin line 77");
        let mock_type_ref = todo!("translate CallExpression at Kotlin line 81");
        let mock_declaration = create_mock_declaration_with_super_types(sequence_of(mock_type_ref));
        let exception = todo!("translate CallExpression at Kotlin line 88");
        assert!(todo!("translate SafeQualifiedExpression at Kotlin line 91") == true);
    }

    pub fn extracts_type_name_from_resolver_for_annotation_successfully(&self) {
        let mock_type_name_arg = todo!("translate CallExpression at Kotlin line 96");
        let mock_annotation = todo!("translate CallExpression at Kotlin line 100");
        let mock_base_class = todo!("translate CallExpression at Kotlin line 104");
        let mock_type_ref = todo!("translate CallExpression at Kotlin line 107");
        let mock_declaration = create_mock_declaration_with_super_types(sequence_of(mock_type_ref));
        let result = mock_declaration.extract_type_name_from_base_class();
        assert_eq!("User".to_owned(), result);
    }
}

pub struct ResolverSymbolExtensionsTest_ConvertToFullFragment {

}

impl ResolverSymbolExtensionsTest_ConvertToFullFragment {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn returns_longhand_fragment_unchanged(&self) {
        let longhand = todo!("translate StringTemplateExpression at Kotlin line 124").trim_indent();
        let result = convert_to_full_fragment(longhand, "User".to_owned());
        assert_eq!(longhand, result);
    }

    pub fn converts_shorthand_to_longhand(&self) {
        let result = convert_to_full_fragment("id name".to_owned(), "User".to_owned());
        let expected = todo!("translate StringTemplateExpression at Kotlin line 140").trim_indent();
        assert_eq!(expected, result);
    }

    pub fn throws_if_shorthand_contains_directive(&self) {
        todo!("translate CallExpression at Kotlin line 150");
    }

    pub fn handles_fragment_with_leading_whitespace(&self) {
        let longhand = "  fragment UserFragment on User { id }".to_owned();
        let result = convert_to_full_fragment(longhand, "User".to_owned());
        assert_eq!("fragment UserFragment on User { id }".to_owned(), result);
    }
}
