// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/rewriter/DocumentRewriteHelperTest.kt
use std::collections::{HashMap, HashSet};
use crate::document_rewriter_helper::DocumentRewriterHelper;

// Kotlin line 10
pub struct DocumentRewriteHelperTest {

}

impl DocumentRewriteHelperTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn test_rewrite_field_name_without_alias(&self) {
        let field = mockk();
        todo!("translate BinaryExpression at Kotlin line 14");
        todo!("translate BinaryExpression at Kotlin line 15");
        let result = DocumentRewriterHelper::rewrite_field_name("prefix".to_owned(), field);
        assert_eq!("prefix_testField".to_owned(), result);
    }

    pub fn test_rewrite_field_name_with_alias(&self) {
        let field = mockk();
        todo!("translate BinaryExpression at Kotlin line 24");
        todo!("translate BinaryExpression at Kotlin line 25");
        let result = DocumentRewriterHelper::rewrite_field_name("prefix".to_owned(), field);
        assert_eq!("prefix_testField_zzz_aliasField".to_owned(), result);
    }

    pub fn test_name_with_alias_without_alias(&self) {
        let field = mockk();
        todo!("translate BinaryExpression at Kotlin line 34");
        todo!("translate BinaryExpression at Kotlin line 35");
        let result = field.name_with_alias();
        assert_eq!("testField".to_owned(), result);
    }

    pub fn test_name_with_alias_with_alias(&self) {
        let field = mockk();
        todo!("translate BinaryExpression at Kotlin line 44");
        todo!("translate BinaryExpression at Kotlin line 45");
        let result = field.name_with_alias();
        assert_eq!("testField_zzz_aliasField".to_owned(), result);
    }

    fn name_with_alias(&self) -> String {
        return if alias != None && alias != "".to_owned() {
            todo!("translate StringTemplateExpression at Kotlin line 53");
        } else {
            name;
        };
    }
}
