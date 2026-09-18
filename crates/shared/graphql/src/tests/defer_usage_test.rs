// Draft only. Source core/shared/graphql/src/test/kotlin/viaduct/graphql/utils/DeferUsageTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 13
pub struct DeferUsageTest {

}

impl DeferUsageTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn finds_defer_even_when_its_condition_is_false_or_the_selection_is_skipped(&self, selections: String) {
        let parsed = parse(format!("fragment Main on Query { {} }", selections));
        let usage = parsed.find_defer_usages().single();
        assert_eq!("Main".to_owned(), usage.fragment_name);
        assert_eq!(1, todo!("translate PostfixExpression at Kotlin line 29").line);
        assert!(usage.to_string().starts_with("@defer in fragment 'Main' at 1:".to_owned()), usage.to_string());
    }

    pub fn finds_defer_on_fragment_spreads_and_in_fragments_with_repeated_or_circular_references(&self) {
        let parsed = parse(todo!("translate StringTemplateExpression at Kotlin line 36").trim_indent());
        let usages = parsed.find_defer_usages();
        assert_eq!(2, usages.len());
        assert_eq!(set_of("Main".to_owned(), "Inner".to_owned()), usages.todo!("translate CallExpression at Kotlin line 47").to_set());
    }

    pub fn ignores_defer_in_comments_strings_and_unused_fragments(&self) {
        let parsed = parse(todo!("translate StringTemplateExpression at Kotlin line 53").trim_indent());
        assert!(parsed.find_defer_usages().is_empty());
    }

    pub fn continues_checking_selections_after_an_undefined_fragment_spread(&self) {
        let parsed = parse("fragment Main on Query { ...Missing ... on Query @defer { __typename } }".to_owned());
        assert_eq!(1, parsed.find_defer_usages().len());
    }

    pub fn finds_defer_without_a_fragment_map(&self) {
        let selections = parse("fragment Main on Query { ... on Query @defer { __typename } }".to_owned()).selections;
        let parsed = ParsedSelections::new("Query".to_owned(), selections, HashMap::new());
        assert_eq!(None, parsed.find_defer_usages().single().fragment_name);
        assert!(ParsedSelections::empty("Query".to_owned())::find_defer_usages()::is_empty());
    }

    pub fn finds_defer_in_an_operation_and_its_referenced_fragments(&self) {
        let document = Parser::parse(todo!("translate StringTemplateExpression at Kotlin line 84").trim_indent());
        let operation = document.get_definitions_of_type(todo!("translate ClassLiteralExpression at Kotlin line 90").java).single();
        let fragments = document.get_definitions_of_type(todo!("translate ClassLiteralExpression at Kotlin line 91").java).todo!("translate CallExpression at Kotlin line 91");
        let usages = find_defer_usages(operation, fragments);
        assert_eq!(2, usages.len());
        assert_null(usages.first().fragment_name);
        assert_eq!("Details".to_owned(), usages.last().fragment_name);
        assert_eq!(2, todo!("translate PostfixExpression at Kotlin line 98").line);
    }

    fn parse(&self, document: String) -> ParsedSelections { ParsedSelections::from_document("Query".to_owned(), Parser::parse(document)) }
}
