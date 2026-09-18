// Draft only. Source core/shared/codegen/src/test/kotlin/viaduct/codegen/km/ctdiff/KmMetadataDiffTests.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 11
pub struct KmMetadataDiffTests {

}

impl KmMetadataDiffTests {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn test_agree(&self) {
        let metadata_diff = compare(todo!("translate ClassLiteralExpression at Kotlin line 14"), todo!("translate ClassLiteralExpression at Kotlin line 14"));
        metadata_diff.diffs.assert_empty_multiline("Invariant for ExpAgree and Agree should be empty".to_owned());
    }

    pub fn test_disagree(&self) {
        assert_diffs(vec!["KM_CLASS_MODALITY_AGREES".to_owned()], todo!("translate ClassLiteralExpression at Kotlin line 22"), todo!("translate ClassLiteralExpression at Kotlin line 23"));
        assert_diffs(vec!["KM_CLASS_NAMES_AGREE".to_owned()], todo!("translate ClassLiteralExpression at Kotlin line 27"), todo!("translate ClassLiteralExpression at Kotlin line 28"));
        assert_diffs(vec!["KM_CLASS_CONSTRUCTORS_AGREE".to_owned(), "KM_CONSTRUCTORS_HAS_ANNOTATIONS_AGREE".to_owned(), "KM_CONSTRUCTORS_PARAMS_DECLARES_DEFAULT_AGREE".to_owned()], todo!("translate ClassLiteralExpression at Kotlin line 36"), todo!("translate ClassLiteralExpression at Kotlin line 37"));
        assert_diffs(vec!["KM_CLASS_FUNCTIONS_AGREE".to_owned(), "KM_FUNCTIONS_MODALITY_AGREE".to_owned(), "KM_FUNCTIONS_VISIBILITY_AGREE".to_owned()], todo!("translate ClassLiteralExpression at Kotlin line 41"), todo!("translate ClassLiteralExpression at Kotlin line 42"));
        assert_diffs(vec!["KM_CLASS_PROPERTIES_AGREE".to_owned(), "KM_PROPERTIES_VISIBILITY_AGREE".to_owned(), "KM_PROPERTIES_GETTER_VISIBILITY_AGREE".to_owned(), "KM_PROPERTIES_SETTER_VISIBILITY_AGREE".to_owned(), "KM_PROPERTIES_FIELD_SIGNATURE_AGREE".to_owned(), "KM_PROPERTIES_GETTER_SIGNATURE_AGREE".to_owned(), "KM_PROPERTIES_SETTER_SIGNATURE_AGREE".to_owned()], todo!("translate ClassLiteralExpression at Kotlin line 54"), todo!("translate ClassLiteralExpression at Kotlin line 55"));
        assert_diffs(vec!["KM_ENUM_ENTRIES_AGREE".to_owned()], todo!("translate ClassLiteralExpression at Kotlin line 59"), todo!("translate ClassLiteralExpression at Kotlin line 60"));
        assert_diffs(vec!["KM_NESTED_CLASSES_AGREE".to_owned()], todo!("translate ClassLiteralExpression at Kotlin line 64"), todo!("translate ClassLiteralExpression at Kotlin line 65"));
    }
}

pub struct KmMetadataDiffTests_Companion {
    exp_pkg: String,
    act_pkg: String,
}

impl KmMetadataDiffTests_Companion {
    pub fn new() -> Self {
        Self { exp_pkg: "expectedspkg".to_owned(), act_pkg: "actualspkg".to_owned() }
    }

    pub fn assert_diffs(&self, expected_diffs: Vec<String>, expected: KClass<KotlinAny>, actual: KClass<KotlinAny>) {
        let cmp = compare(expected, actual);
        let cmp_diff_labels = cmp.diffs.todo!("translate CallExpression at Kotlin line 79");
        todo!("translate BinaryExpression at Kotlin line 80");
    }

    fn compare(&self, expected: KClass<KotlinAny>, actual: KClass<KotlinAny>) -> KmMetadataDiff {
        let metadata_diff = KmMetadataDiff::new(self.exp_pkg, self.act_pkg);
        metadata_diff.compare(expected.java, actual.java);
        return metadata_diff;
    }
}
