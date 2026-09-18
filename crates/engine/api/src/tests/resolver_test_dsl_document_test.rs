// Draft only. Source core/engine/api/src/test/kotlin/viaduct/engine/api/testing/ResolverTestDslDocumentTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 8
pub struct ResolverTestDslDocumentTest {

}

impl ResolverTestDslDocumentTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn parses_declarations_and_strips_fixture_directives_without_constructing_a_world(&self) {
        let document = ResolverTestDslDocument::parse(todo!("translate StringTemplateExpression at Kotlin line 12").trim_indent());
        let field = document.field_definitions.single();
        assert_eq!(todo!("translate BinaryExpression at Kotlin line 28"), todo!("translate BinaryExpression at Kotlin line 28"));
        assert_eq!("queryValue.source".to_owned(), field.script);
        assert_eq!(DslVariable::new("renamed".to_owned(), DslVariableSource::argument, vec!["seed".to_owned()]), field.variables.single());
        assert!(field.is_selective);
        assert_eq!(DslNodeResolver::new("User".to_owned(), vec!["one".to_owned()], "{'score': 7}".to_owned(), false), document.node_definitions.single());
        let input = document.checker_definitions.first().inputs.single();
        assert_eq!("policy".to_owned(), input.name);
        assert_eq!(DslVariablesProvider::new(set_of("n".to_owned()), "{'n': 7}".to_owned()), input.variables_provider);
        assert_eq!("deny".to_owned(), document.checker_definitions.last().script);
        assert!(document.schema_sdl.contains("interface Node".to_owned()));
        assert!(document.schema_sdl.contains("source(value: Int)".to_owned()));
        todo!("translate ForExpression at Kotlin line 39");
    }
}
