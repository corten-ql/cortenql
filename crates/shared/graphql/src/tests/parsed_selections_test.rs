// Draft only. Source core/shared/graphql/src/test/kotlin/viaduct/graphql/utils/ParsedSelectionsTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 13
pub struct ParsedSelectionsTest {

}

impl ParsedSelectionsTest {
    pub fn new() -> Self {
        Self {  }
    }

    fn parse(&self, type_name: String, fragment: String) -> ParsedSelections { ParsedSelections::from_document(type_name, Parser::parse(fragment)) }

    pub fn empty(&self) {
        let ps = ParsedSelections::empty("Query".to_owned());
        assert_eq!(0, ps.selections.selections.len());
        assert_eq!(0, ps.fragment_map.len());
        assert_eq!(0, ps.to_document().definitions.len());
        assert_eq!(HashSet::new(), ps.collect_variable_references());
        assert_null(ps.filter_to_path(vec![]));
    }

    pub fn collect_variable_references_follows_reachable_fragments_and_all_spread_directives(&self) {
        let selections = parse("Query".to_owned(), format!("fragment Main on Query { ...Part @include(if: \{}) ...Part @skip(if: \{}) } ", include, skip) + format!("fragment Part on Query { field(value: \{}) } fragment Unused on Query { field(value: \{}) }", value, ignored));
        assert_eq!(set_of("include".to_owned(), "skip".to_owned(), "value".to_owned()), selections.collect_variable_references());
    }

    pub fn collect_variable_references_terminates_on_cyclic_fragments(&self) {
        let selections = parse("Query".to_owned(), format!("fragment Main on Query { ...First } fragment First on Query { field(value: \{}) ...Second } ", first) + format!("fragment Second on Query { field(value: \{}) ...First }", second));
        assert_eq!(set_of("first".to_owned(), "second".to_owned()), selections.collect_variable_references());
    }

    pub fn collect_variable_references_leaves_undefined_fragments_for_schema_validation(&self) {
        let selections = parse("Query".to_owned(), format!("fragment Main on Query { ...Missing @include(if: \{}) ...Known } ", include) + format!("fragment Known on Query { field(value: \{}) }", value));
        assert_eq!(set_of("include".to_owned(), "value".to_owned()), selections.collect_variable_references());
    }

    pub fn from_document_rejects_entrypoint_fragment_on_wrong_type(&self) {
        todo!("translate CallExpression at Kotlin line 64");
    }

    pub fn from_document_rejects_duplicate_fragment_definitions(&self) {
        todo!("translate CallExpression at Kotlin line 71");
    }

    pub fn from_document_rejects_non_fragment_definitions(&self) {
        todo!("translate CallExpression at Kotlin line 85");
    }

    pub fn to_document(&self) {
        parse("Foo".to_owned(), "fragment Main on Foo { field }".to_owned()).todo!("translate CallExpression at Kotlin line 98");
        parse("Foo".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 107").trim_indent()).todo!("translate CallExpression at Kotlin line 111");
    }

    pub fn filter_to_path_empty_path(&self) {
        let ps = parse("Query".to_owned(), "fragment Main on Query { field }".to_owned());
        assert_parsed_selections_equal(ps, ps.filter_to_path(vec![]));
    }

    pub fn filter_to_path_unselected_segment(&self) {
        let ps = parse("Query".to_owned(), "fragment Main on Query { foo }".to_owned());
        assert_null(ps.filter_to_path(vec!["bar".to_owned()]));
    }

    pub fn filter_to_path_extra_segments(&self) {
        let ps = parse("Query".to_owned(), "fragment Main on Query { foo }".to_owned());
        assert_null(ps.filter_to_path(vec!["foo".to_owned(), "bar".to_owned()]));
    }

    pub fn filter_to_path_simple(&self) {
        let parsed = parse("Query".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 141").trim_indent());
        let filtered = todo!("translate PostfixExpression at Kotlin line 151");
        assert_parsed_selections_equal(parse("Query".to_owned(), "fragment Main on Query { a1 { b2 { c4 } } }".to_owned()), filtered);
        assert_eq!("fragment Main on Query {a1{b2{c4}}}".to_owned(), AstPrinter::print_ast_compact(filtered.to_document()));
    }

    pub fn filter_to_path_partial_filtering(&self) {
        let parsed = parse("Query".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 167").trim_indent());
        let filtered = todo!("translate PostfixExpression at Kotlin line 177");
        assert_parsed_selections_equal(parse("Query".to_owned(), "fragment Main on Query { a1 { b2 { c3 c4 } } }".to_owned()), filtered);
    }

    pub fn filter_to_path_fragmented_docs(&self) {
        let parsed = parse("Query".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 189").trim_indent());
        let filtered = todo!("translate PostfixExpression at Kotlin line 195");
        assert_parsed_selections_equal(parse("Query".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 200").trim_indent()), filtered);
    }

    pub fn filter_to_path_partial_filtering_of_fragmented_docs_unfiltered_fragments_are_inlined(&self) {
        let parsed = parse("Query".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 222").trim_indent());
        let filtered = parsed.filter_to_path(vec!["a".to_owned()]);
        assert_parsed_selections_equal(parse("Query".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 232").trim_indent()), filtered);
    }

    pub fn filter_to_path_field_directives_are_preserved(&self) {
        let parsed = parse("Query".to_owned(), "fragment Main on Query { a @dir(a:1) { b @dir(b:2) } }".to_owned());
        let filtered = todo!("translate PostfixExpression at Kotlin line 254");
        assert_parsed_selections_equal(parsed, filtered);
    }

    pub fn filter_to_path_fragment_spread_directives_are_mapped_to_directives_on_inline_fragments(&self) {
        let parsed = parse("Query".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 262").trim_indent());
        let filtered = parsed.filter_to_path(vec!["a1".to_owned()]);
        assert_parsed_selections_equal(parse("Query".to_owned(), "fragment Main on Query { ... on A @dir(foo:1) { a1 } }".to_owned()), filtered);
    }

    pub fn filter_to_path_aliased_field(&self) {
        let parsed = parse("Query".to_owned(), "fragment Main on Query { myAlias: original { sub } }".to_owned());
        assert_not_null(parsed.filter_to_path(vec!["myAlias".to_owned(), "sub".to_owned()]));
        assert_null(parsed.filter_to_path(vec!["original".to_owned()]));
    }

    pub fn equals(&self) {
        assert_false(ParsedSelections::equals(parse("Query".to_owned(), "fragment Main on Query { x }".to_owned()), self));
        assert_false(ParsedSelections::equals(parse("A".to_owned(), "fragment Main on A { x }".to_owned()), parse("B".to_owned(), "fragment Main on B { x }".to_owned())));
        assert_false(ParsedSelections::equals(parse("A".to_owned(), "fragment Main on A { a }".to_owned()), parse("A".to_owned(), "fragment Main on A { b }".to_owned())));
        assert_false(ParsedSelections::equals(parse("A".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 307").trim_indent()), parse("A".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 314").trim_indent())));
        assert_false(ParsedSelections::equals(parse("A".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 327").trim_indent()), parse("A".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 334").trim_indent())));
        assert!(ParsedSelections::equals(parse("A".to_owned(), "fragment Main on A { a }".to_owned()), parse("A".to_owned(), "fragment Main on A { a }".to_owned())));
        assert!(ParsedSelections::equals(parse("A".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 355").trim_indent()), parse("A".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 362").trim_indent())));
    }

    pub fn companion_equality_handles_equivalent_selections_regardless_of_fragment_order(&self) {
        let selections = parse("A".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 375").trim_indent());
        let equivalent_selections = parse("A".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 383").trim_indent());
        assert!(ParsedSelections::equals(selections, equivalent_selections));
    }
}

// Kotlin line 394
fn render(receiver: ParsedSelections) -> String { AstPrinter::print_ast_compact(to_document()) }

// Kotlin line 396
fn assert_parsed_selections_equal(expected: ParsedSelections, actual: Option<ParsedSelections>) {
    assert!(ParsedSelections::equals(expected, actual), format!("Expected:\n{}\nActual:\n{}", expected, actual));
}
