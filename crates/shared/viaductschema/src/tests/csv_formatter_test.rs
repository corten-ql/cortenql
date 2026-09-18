// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/cli/CsvFormatterTest.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;
use crate::tests::utils_062e958d::create_schema;

// Kotlin line 9
pub struct CsvFormatterTest {

}

impl CsvFormatterTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn escape_for_csv_returns_unchanged_string_when_no_quotes(&self) {
        assert_eq!("hello world".to_owned(), escape_for_csv("hello world".to_owned()));
    }

    pub fn escape_for_csv_doubles_single_quote(&self) {
        assert_eq!("say \"\"hello\"\"".to_owned(), escape_for_csv("say \"hello\"".to_owned()));
    }

    pub fn escape_for_csv_doubles_multiple_quotes(&self) {
        assert_eq!("a\"\"b\"\"c\"\"d".to_owned(), escape_for_csv("a\"b\"c\"d".to_owned()));
    }

    pub fn escape_for_csv_handles_empty_string(&self) {
        assert_eq!("".to_owned(), escape_for_csv("".to_owned()));
    }

    pub fn escape_for_csv_handles_string_of_just_quotes(&self) {
        assert_eq!("\"\"\"\"".to_owned(), escape_for_csv("\"\"".to_owned()));
    }

    pub fn format_directive_for_csv_formats_simple_directive(&self) {
        let schema = create_schema(todo!("translate StringTemplateExpression at Kotlin line 42").trim_indent());
        let foo_def = todo!("translate PostfixExpression at Kotlin line 50");
        let deprecated_dir = todo!("translate PostfixExpression at Kotlin line 51");
        let result = format_directive_for_csv(deprecated_dir);
        assert_eq!("deprecated,\"@deprecated\"".to_owned(), result);
    }

    pub fn format_directive_for_csv_formats_directive_with_string_argument(&self) {
        let schema = create_schema(todo!("translate StringTemplateExpression at Kotlin line 61").trim_indent());
        let foo_def = todo!("translate PostfixExpression at Kotlin line 69");
        let doc_dir = todo!("translate PostfixExpression at Kotlin line 70");
        let result = format_directive_for_csv(doc_dir);
        assert!(result.starts_with("doc,\"@doc(".to_owned()), "Should start with directive name and opening".to_owned());
        assert!(result.contains("\"\"hello world\"\"".to_owned()), "Should have escaped quotes around string value".to_owned());
    }

    pub fn format_directive_for_csv_formats_directive_with_list_argument(&self) {
        let schema = create_schema(todo!("translate StringTemplateExpression at Kotlin line 83").trim_indent());
        let foo_def = todo!("translate PostfixExpression at Kotlin line 91");
        let owners_dir = todo!("translate PostfixExpression at Kotlin line 92");
        let result = format_directive_for_csv(owners_dir);
        assert_eq!("owners".to_owned(), result.substring_before(",".to_owned()));
        assert!(result.contains("teams:".to_owned()), "Should contain argument name".to_owned());
    }

    pub fn format_directive_for_csv_formats_directive_with_boolean_argument(&self) {
        let schema = create_schema(todo!("translate StringTemplateExpression at Kotlin line 103").trim_indent());
        let foo_def = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 111");
        let bar_field = todo!("translate PostfixExpression at Kotlin line 112");
        let privacy_dir = todo!("translate PostfixExpression at Kotlin line 113");
        let result = format_directive_for_csv(privacy_dir);
        assert!(result.starts_with("privacy,\"@privacy(".to_owned()));
        assert!(result.contains("delegateToParent:true".to_owned()) || result.contains("delegateToParent: true".to_owned()));
    }

    pub fn format_directives_for_csv_returns_none_for_empty_list(&self) {
        let result = format_directives_for_csv(vec![]);
        assert_eq!(1, result.len());
        assert_eq!("NONE,".to_owned(), result[0]);
    }

    pub fn format_directives_for_csv_returns_one_entry_per_directive(&self) {
        let schema = create_schema(todo!("translate StringTemplateExpression at Kotlin line 134").trim_indent());
        let foo_def = todo!("translate PostfixExpression at Kotlin line 144");
        let result = format_directives_for_csv(foo_def.applied_directives.to_list());
        assert_eq!(3, result.len());
        assert!(result.todo!("translate CallExpression at Kotlin line 148"), "Should have entry for @a".to_owned());
        assert!(result.todo!("translate CallExpression at Kotlin line 149"), "Should have entry for @b".to_owned());
        assert!(result.todo!("translate CallExpression at Kotlin line 150"), "Should have entry for @c".to_owned());
    }

    pub fn format_directives_for_csv_handles_repeatable_directive(&self) {
        let schema = create_schema(todo!("translate StringTemplateExpression at Kotlin line 156").trim_indent());
        let foo_def = todo!("translate PostfixExpression at Kotlin line 164");
        let result = format_directives_for_csv(foo_def.applied_directives.to_list());
        assert_eq!(2, result.len());
        assert!(result.todo!("translate CallExpression at Kotlin line 168"), "Both entries should be for @tag".to_owned());
    }

    pub fn format_directives_for_csv_preserves_directive_order(&self) {
        let schema = create_schema(todo!("translate StringTemplateExpression at Kotlin line 174").trim_indent());
        let foo_def = todo!("translate PostfixExpression at Kotlin line 184");
        let result = format_directives_for_csv(foo_def.applied_directives.to_list());
        let directive_names = result.todo!("translate CallExpression at Kotlin line 188");
        let expected_order = foo_def.applied_directives.todo!("translate CallExpression at Kotlin line 189");
        assert_eq!(expected_order, directive_names);
    }
}
