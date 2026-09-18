// Draft only. Source core/shared/codegen/src/test/kotlin/viaduct/codegen/km/ctdiff/CtDiffTests.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 12
pub struct CtDiffTests {

}

impl CtDiffTests {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn given_equivalent_classes_when_compared_no_errors_should_be_reported(&self) {
        assert_no_diff(todo!("translate ClassLiteralExpression at Kotlin line 54"), todo!("translate ClassLiteralExpression at Kotlin line 54"));
    }

    pub fn class_annotation_mismatch(&self) {
        assert_diffs(vec!["CLASS_ANNOTATIONS_AGREE".to_owned()], todo!("translate ClassLiteralExpression at Kotlin line 61"), todo!("translate ClassLiteralExpression at Kotlin line 62"));
    }

    pub fn different_fields(&self) {
        assert_diffs(vec!["CLASS_FIELDS_AGREE".to_owned(), "FIELD_TYPES_AGREE".to_owned(), "FIELD_ANNOTATIONS_AGREE".to_owned(), "FIELD_MODIFIERS_AGREE".to_owned()], todo!("translate ClassLiteralExpression at Kotlin line 70"), todo!("translate ClassLiteralExpression at Kotlin line 71"));
    }

    pub fn different_methods1(&self) {
        assert_diffs(vec!["METHOD_ANNOTATIONS_AGREE".to_owned(), "METHOD_MODIFIERS_AGREE".to_owned()], todo!("translate ClassLiteralExpression at Kotlin line 79"), todo!("translate ClassLiteralExpression at Kotlin line 80"));
    }

    pub fn different_methods2(&self) {
        assert_diffs(vec!["CLASS_METHODS_AGREE".to_owned()], todo!("translate ClassLiteralExpression at Kotlin line 88"), todo!("translate ClassLiteralExpression at Kotlin line 89"));
    }

    pub fn different_methods3(&self) {
        assert_diffs(vec!["CLASS_METHODS_AGREE".to_owned()], todo!("translate ClassLiteralExpression at Kotlin line 97"), todo!("translate ClassLiteralExpression at Kotlin line 98"));
    }

    pub fn different_methods4(&self) {
        assert_diffs(vec!["CLASS_METHODS_AGREE".to_owned()], todo!("translate ClassLiteralExpression at Kotlin line 106"), todo!("translate ClassLiteralExpression at Kotlin line 107"));
    }

    pub fn different_methods5(&self) {
        assert_diffs(vec!["METHOD_ANNOTATIONS_AGREE".to_owned()], todo!("translate ClassLiteralExpression at Kotlin line 115"), todo!("translate ClassLiteralExpression at Kotlin line 116"));
    }

    pub fn bridge_flag_only_on_actual_method_is_rejected(&self) {
        let delegate = JavassistClassFinder::new();
        let class_finder = todo!("translate ObjectLiteralExpression at Kotlin line 123");
        let cmp = ClassDiff::new(EXP_PKG, ACT_PKG, class_finder);
        cmp.compare(todo!("translate ClassLiteralExpression at Kotlin line 128").java, todo!("translate ClassLiteralExpression at Kotlin line 128").java);
        todo!("translate BinaryExpression at Kotlin line 130");
    }

    pub fn different_ctor1(&self) {
        assert_diffs(vec!["CTOR_ANNOTATIONS_AGREE".to_owned(), "CTOR_MODIFIERS_AGREE".to_owned(), "CTOR_ANNOTATIONS_AGREE".to_owned(), "CTOR_MODIFIERS_AGREE".to_owned()], todo!("translate ClassLiteralExpression at Kotlin line 137"), todo!("translate ClassLiteralExpression at Kotlin line 138"));
    }

    pub fn different_ctor2(&self) {
        assert_diffs(vec!["CLASS_CTORS_AGREE".to_owned()], todo!("translate ClassLiteralExpression at Kotlin line 146"), todo!("translate ClassLiteralExpression at Kotlin line 147"));
    }

    pub fn nested_classes1_diff_kind(&self) {
        assert_diffs(vec!["CLASS_MODIFIERS_AGREE".to_owned(), "CLASS_SUPERCLASS_AGREES".to_owned(), "CLASS_CTORS_AGREE".to_owned(), "CLASS_ANNOTATIONS_AGREE".to_owned()], todo!("translate ClassLiteralExpression at Kotlin line 155"), todo!("translate ClassLiteralExpression at Kotlin line 156"));
    }

    pub fn nested_classes1_diff_annotation(&self) {
        assert_diffs(vec!["CLASS_ANNOTATIONS_AGREE".to_owned()], todo!("translate ClassLiteralExpression at Kotlin line 164"), todo!("translate ClassLiteralExpression at Kotlin line 165"));
    }

    pub fn nested_classes1_diff_staticness(&self) {
        assert_diffs(vec!["CLASS_MODIFIERS_AGREE".to_owned(), "CLASS_CTORS_AGREE".to_owned(), "CLASS_ANNOTATIONS_AGREE".to_owned()], todo!("translate ClassLiteralExpression at Kotlin line 173"), todo!("translate ClassLiteralExpression at Kotlin line 174"));
    }

    pub fn nested_classes2(&self) {
        assert_diffs(vec!["CLASS_MODIFIERS_AGREE".to_owned(), "CLASS_ANNOTATIONS_AGREE".to_owned(), "CLASS_ANNOTATIONS_AGREE".to_owned()], todo!("translate ClassLiteralExpression at Kotlin line 182"), todo!("translate ClassLiteralExpression at Kotlin line 183"));
    }

    pub fn different_interfaces(&self) {
        assert_diffs(vec!["CLASS_SUPER_INTERFACES_AGREE".to_owned()], todo!("translate ClassLiteralExpression at Kotlin line 191"), todo!("translate ClassLiteralExpression at Kotlin line 192"));
    }
}

pub struct CtDiffTests_Companion {
    pub exp_pkg: String,
    pub act_pkg: String,
}

impl CtDiffTests_Companion {
    pub fn new() -> Self {
        Self { exp_pkg: "expectedspkg".to_owned(), act_pkg: "actualspkg".to_owned() }
    }

    pub fn compare(&self, expected: KClass<KotlinAny>, actual: KClass<KotlinAny>) -> ClassDiff {
        let class_diff = ClassDiff::new(self.exp_pkg, self.act_pkg);
        class_diff.compare(expected.java, actual.java);
        return class_diff;
    }

    pub fn assert_no_diff(&self, expected: KClass<KotlinAny>, actual: KClass<KotlinAny>) {
        let cmp = compare(expected, actual);
        cmp.diffs.assert_empty_multiline("No differences in expected and actual, invariant should be empty".to_owned());
        todo!("translate BinaryExpression at Kotlin line 32");
    }

    pub fn assert_diffs(&self, expected_diffs: Vec<String>, expected: KClass<KotlinAny>, actual: KClass<KotlinAny>) {
        let cmp = compare(expected, actual);
        let cmp_diff_labels = cmp.diffs.todo!("translate CallExpression at Kotlin line 41");
        todo!("translate BinaryExpression at Kotlin line 42");
    }

    pub fn count_elements(&self, c: Class<KotlinAny>) -> i32 {
        let self_ = 1;
        let local_elements = (self_ + c.fields_to_compare.len() + c.methods_to_compare.len() + c.declared_constructors.len());
        return c.declared_classes.todo!("translate CallExpression at Kotlin line 48");
    }
}
