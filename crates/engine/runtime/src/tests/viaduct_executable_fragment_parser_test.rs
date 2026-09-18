// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/fragment/ViaductExecutableFragmentParserTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::fragment::Fragment;
use vd_engine_api::cached_document_parser::CachedDocumentParser;

// Kotlin line 11
pub struct ViaductExecutableFragmentParserTest {

}

impl ViaductExecutableFragmentParserTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn test_parse_method(&self) {
        let fragment = mockk();
        let expected_document = todo!("translate StringTemplateExpression at Kotlin line 15").trim_indent();
        todo!("translate BinaryExpression at Kotlin line 22");
        let parser = ViaductExecutableFragmentParser::new();
        let result = parser.parse(fragment);
        let result_string = AstPrinter::print_ast(result);
        let expected_document_parsed = CachedDocumentParser::parse_document(expected_document);
        let expected_string = AstPrinter::print_ast(expected_document_parsed);
        assert_eq!(expected_string, result_string);
    }
}
