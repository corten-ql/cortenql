// Draft only. Source core/engine/api/src/test/kotlin/viaduct/engine/api/fragment/FragmentTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 12
pub struct FragmentTest {

}

impl FragmentTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn test_correctly_parses_fragment_without_arguments(&self) {
        let fragment = fragment(todo!("translate StringTemplateExpression at Kotlin line 17").trim_indent());
        assert_eq!("Foo".to_owned(), fragment.definition.name);
        assert_eq!("SomeType".to_owned(), fragment.definition.type_condition.name);
    }

    pub fn test_correctly_parses_fragment_with_arguments(&self) {
        let args = FragmentVariables::from_map(map_of(todo!("translate BinaryExpression at Kotlin line 33"), todo!("translate BinaryExpression at Kotlin line 34"), todo!("translate BinaryExpression at Kotlin line 35")));
        let arg1: FragmentVariable<Option<String>>;
        let arg2: FragmentVariable<Option<String>>;
        let arg3: FragmentVariable<Option<i32>>;
        let fragment = fragment(todo!("translate StringTemplateExpression at Kotlin line 45").trim_indent(), args);
        assert_eq!("Foo".to_owned(), fragment.definition.name);
        assert_eq!("SomeType".to_owned(), fragment.definition.type_condition.name);
        let field1 = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 56");
        assert_eq!("arg1".to_owned(), field1.arguments[0].name);
        assert_eq!("arg1".to_owned(), (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 58")).name);
    }

    pub fn test_correctly_parses_fragment_with_arguments_from_constructor(&self) {
        let args = FragmentVariables::from_map(map_of(todo!("translate BinaryExpression at Kotlin line 66"), todo!("translate BinaryExpression at Kotlin line 67"), todo!("translate BinaryExpression at Kotlin line 68")));
        let arg1: FragmentVariable<Option<String>>;
        let arg2: FragmentVariable<Option<String>>;
        let arg3: FragmentVariable<Option<i32>>;
        let fragment = Fragment::new(todo!("translate StringTemplateExpression at Kotlin line 78").trim_indent(), args);
        assert_eq!("Foo".to_owned(), fragment.definition.name);
        assert_eq!("SomeType".to_owned(), fragment.definition.type_condition.name);
        let field1 = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 89");
        assert_eq!("arg1".to_owned(), field1.arguments[0].name);
        assert_eq!("arg1".to_owned(), (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 91")).name);
    }

    pub fn test_correctly_parses_fragment_with_arguments_from_constructor_with_var_map(&self) {
        let arg_map = map_of(todo!("translate BinaryExpression at Kotlin line 98"), todo!("translate BinaryExpression at Kotlin line 99"), todo!("translate BinaryExpression at Kotlin line 100"));
        let args = FragmentVariables::from_map(arg_map);
        let arg1: FragmentVariable<Option<String>>;
        let arg2: FragmentVariable<Option<String>>;
        let arg3: FragmentVariable<Option<i32>>;
        let fragment = Fragment::new(todo!("translate StringTemplateExpression at Kotlin line 110").trim_indent(), arg_map);
        assert_eq!("Foo".to_owned(), fragment.definition.name);
        assert_eq!("SomeType".to_owned(), fragment.definition.type_condition.name);
        let field1 = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 121");
        assert_eq!("arg1".to_owned(), field1.arguments[0].name);
        assert_eq!("arg1".to_owned(), (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 123")).name);
    }

    pub fn test_throws_errors_when_referencing_non_existent_variable(&self) {
        let var1 = FragmentVariable::new("var1".to_owned(), "some value".to_owned());
        let exception = todo!("translate CallExpression at Kotlin line 130");
        assert_eq!(todo!("translate StringTemplateExpression at Kotlin line 141").trim_indent(), todo!("translate SafeQualifiedExpression at Kotlin line 146"));
    }

    pub fn test_captures_multiple_errors_during_fragment_parsing(&self) {
        let var1 = FragmentVariable::new("var1".to_owned(), "some value".to_owned());
        let exception = todo!("translate CallExpression at Kotlin line 154");
        todo!("translate AnnotatedExpression at Kotlin line 168");
    }

    pub fn test_field_iterator_has_correct_number_of_fields(&self) {
        let frag_text = Fragment::new(todo!("translate StringTemplateExpression at Kotlin line 184").trim_indent());
        let field_list = frag_text.iterator().as_sequence().to_list();
        assert_eq!(3, field_list.len());
    }

    pub fn test_fragment_source_empty(&self) {
        let dd = FragmentSource::companion::empty;
        assert_eq!("".to_owned(), dd.document_string());
        assert!(dd.document().definitions.is_empty());
    }

    pub fn test_fragment_source_from_string(&self) {
        let str = todo!("translate StringTemplateExpression at Kotlin line 206").trim_indent();
        let dd = FragmentSource::create(str);
        assert_eq!(str, dd.document_string());
        assert_eq!("fragment Foo on SomeType {field1 field2}".to_owned(), AstPrinter::print_ast_compact(dd.document()));
    }

    pub fn test_fragment_source_from_document(&self) {
        let str = todo!("translate StringTemplateExpression at Kotlin line 225").trim_indent();
        let doc = Parser::parse(str);
        let dd = FragmentSource::create(doc);
        assert_eq!(doc, dd.document());
        assert_eq!("fragment Foo on SomeType {field1 field2}".to_owned(), AstPrinter::print_ast_compact(dd.document()));
        assert_eq!(AstPrinter::print_ast_compact(doc), dd.document_string());
    }
}
