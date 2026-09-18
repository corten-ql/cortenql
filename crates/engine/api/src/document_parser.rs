// Draft only. Source core/engine/api/src/main/kotlin/viaduct/engine/api/parse/DocumentParser.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 11
pub struct DocumentParser {
    pub default_parser_options: Inferred,
    inst: Inferred,
}

impl DocumentParser {
    pub fn new() -> Self {
        Self { default_parser_options: ParserOptions::get_default_parser_options()::todo!("translate CallExpression at Kotlin line 23"), inst: Parser::new() }
    }

    pub fn parse(&self, input: String) -> Document { self.inst.parse_document(ParserEnvironment::new_parser_environment()::parser_options(self.default_parser_options)::document(input)::build()) }

    pub fn parse(&self, reader: Reader) -> Document { self.inst.parse_document(ParserEnvironment::new_parser_environment()::parser_options(self.default_parser_options)::document(reader)::build()) }
}
