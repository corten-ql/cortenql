// Draft only. Source core/engine/api/src/test/kotlin/viaduct/engine/api/parse/DocumentParserTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 12
pub struct DocumentParserTest {
    large_doc: String,
}

impl DocumentParserTest {
    pub fn new() -> Self {
        Self { large_doc: todo!("derive property at Kotlin line 16") }
    }

    fn assert_large_doc_parsed(&self, doc: Document) {
        let selections = doc.get_definitions_of_type(todo!("translate ClassLiteralExpression at Kotlin line 38").java).first().selection_set.selections;
        assert_eq!(NUM_SELECTIONS, selections.len());
    }

    fn assert_deep_doc_parsed(&self, doc: Document) {
        let operation = doc.get_definitions_of_type(todo!("translate ClassLiteralExpression at Kotlin line 48").java).first();
        assert_eq!(1, operation.selection_set.selections.len());
    }

    pub fn sentinel_default_parser_throws_on_large_documents(&self) {
        ParserOptions::set_default_parser_options(ParserOptions::get_default_parser_options()::todo!("translate CallExpression at Kotlin line 61"));
        let err = todo!("translate CallExpression at Kotlin line 72");
        assert(err.java_class.name.starts_with("graphql.parser".to_owned()));
    }

    pub fn parse_string_parses_large_documents(&self) {
        assert_large_doc_parsed(DocumentParser::parse(self.large_doc));
    }

    pub fn parse_reader_parses_large_documents(&self) {
        assert_large_doc_parsed(DocumentParser::parse(StringReader::new(self.large_doc)));
    }

    pub fn parse_string_parses_deeply_nested_documents(&self) {
        let deep_doc = todo!("translate CallExpression at Kotlin line 94");
        assert_deep_doc_parsed(DocumentParser::parse(deep_doc));
    }

    pub fn default_parser_options_are_same_as_gj_default_parser_options_modulo_parser_limits(&self) {
        let vopts = DocumentParser::default_parser_options;
        let gjopts = ParserOptions::get_default_parser_options();
        assert_eq!(gjopts.is_capture_ignored_chars, vopts.is_capture_ignored_chars);
        assert_eq!(gjopts.is_capture_source_location, vopts.is_capture_source_location);
        assert_eq!(gjopts.is_capture_line_comments, vopts.is_capture_line_comments);
        assert_eq!(Int::max_value, vopts.max_characters);
        assert_eq!(Int::max_value, vopts.max_tokens);
        assert_eq!(Int::max_value, vopts.max_whitespace_tokens);
        assert_eq!(Int::max_value, vopts.max_rule_depth);
    }
}

pub struct DocumentParserTest_Companion {
    pub num_selections: i32,
    pub deep_selection_depth: i32,
}

impl DocumentParserTest_Companion {
    pub fn new() -> Self {
        Self { num_selections: 10000, deep_selection_depth: 600 }
    }
}
