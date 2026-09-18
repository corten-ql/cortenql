// Draft only. Source core/shared/graphql/src/test/kotlin/viaduct/graphql/utils/SelectionsParserUtilsTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 17
pub struct SelectionsParserUtilsTest {
    parse: Box<dyn Fn(String) -> Document>,
}

impl SelectionsParserUtilsTest {
    pub fn new() -> Self {
        Self { parse: todo!("translate LambdaExpression at Kotlin line 18") }
    }

    pub fn parse_operation_selections_composes_normalization_and_reachable_fragment_preparation(&self) {
        let parsed = SelectionsParserUtils::parse_operation_selections("ReadRoot".to_owned(), format!("query Q(\{}: ID!) { user(id: \{}) { ...A } }", id, id), known_fragments("fragment A on User { ...B }".to_owned(), "fragment B on User { id }".to_owned(), "fragment Unused on User { ...Missing }".to_owned()), self.parse);
        assert_eq!("ReadRoot".to_owned(), parsed.type_name);
        assert_eq!(set_of("Main".to_owned(), "A".to_owned(), "B".to_owned()), parsed.fragment_map.keys);
        assert_eq!(format!("{user(id:\{}){...A}}", id), AstPrinter::print_ast_compact(parsed.selections));
        assert_eq!(format!("fragment Main on ReadRoot {user(id:\{}){...A}} fragment A on User {...B} fragment B on User {id}", id), AstPrinter::print_ast_compact(parsed.to_document()));
    }

    pub fn parse_operation_selections_preserves_parser_failures(&self) {
        let failure = IllegalStateException::new("parser failure".to_owned());
        let thrown = todo!("translate CallExpression at Kotlin line 45");
        assert_same(failure, thrown);
    }

    fn normalized(&self, selections: String, type_name: String) -> String { AstPrinter::print_ast_compact(SelectionsParserUtils::normalize_to_fragment_document(selections, type_name, self.parse)) }

    pub fn normalize_to_fragment_document_wraps_shorthand(&self) {
        assert_eq!("fragment Main on User {id name}".to_owned(), normalized("id name".to_owned(), "User".to_owned()));
    }

    pub fn normalize_to_fragment_document_passes_fragment_documents_through(&self) {
        assert_eq!("fragment Main on User {id name}".to_owned(), normalized("fragment Main on User { id name }".to_owned(), "User".to_owned()));
    }

    pub fn normalize_to_fragment_document_reduces_an_anonymous_operation(&self) {
        assert_eq!("fragment Main on Query {user{id}}".to_owned(), normalized("{ user { id } }".to_owned(), "Query".to_owned()));
    }

    pub fn normalize_to_fragment_document_drops_variable_definitions_and_keeps_local_fragments(&self) {
        assert_eq!(format!("fragment Main on Query {user(id:\{}){...F}} fragment F on User {id}", id), normalized(format!("query Q(\{}: ID!) { user(id: \{}) { ...F } } fragment F on User { id }", id, id), "Query".to_owned()));
    }

    pub fn normalize_to_fragment_document_rejects_multiple_operations(&self) {
        let ex = todo!("translate CallExpression at Kotlin line 91");
        assert!(todo!("translate PostfixExpression at Kotlin line 94").contains("exactly one operation".to_owned()));
    }

    fn known_fragments(&self, defs: String) -> HashMap<String, FragmentDefinition> { defs.todo!("translate CallExpression at Kotlin line 97").todo!("translate CallExpression at Kotlin line 97") }

    fn inlined(&self, document: String, known: HashMap<String, FragmentDefinition>) -> String { AstPrinter::print_ast_compact(SelectionsParserUtils::inline_reachable_fragments(parse(document), known)) }

    pub fn inline_reachable_fragments_appends_a_reachable_named_fragment(&self) {
        assert_eq!("fragment Main on Query {user{...UserFields}} fragment UserFields on User {id name}".to_owned(), inlined("fragment Main on Query { user { ...UserFields } }".to_owned(), known_fragments("fragment UserFields on User { id name }".to_owned())));
    }

    pub fn inline_reachable_fragments_resolves_transitive_spreads(&self) {
        assert_eq!("fragment Main on Query {user{...A}} fragment A on User {...B} fragment B on User {id}".to_owned(), inlined("fragment Main on Query { user { ...A } }".to_owned(), known_fragments("fragment A on User { ...B }".to_owned(), "fragment B on User { id }".to_owned())));
    }

    pub fn inline_reachable_fragments_leaves_a_self_contained_document_unchanged(&self) {
        assert_eq!("fragment Main on Query {user{...Local}} fragment Local on User {id}".to_owned(), inlined("fragment Main on Query { user { ...Local } } fragment Local on User { id }".to_owned(), known_fragments("fragment Unused on User { name }".to_owned())));
    }

    pub fn inline_reachable_fragments_lets_a_local_fragment_shadow_a_same_named_known_fragment(&self) {
        assert_eq!("fragment Main on Query {user{...F}} fragment F on User {id}".to_owned(), inlined("fragment Main on Query { user { ...F } } fragment F on User { id }".to_owned(), known_fragments("fragment F on User { name }".to_owned())));
    }

    pub fn is_shorthand_form_returns_true_for_field_sets(&self) {
        assert!(SelectionsParserUtils::is_shorthand_form("id\nname\nemail".to_owned()));
        assert!(SelectionsParserUtils::is_shorthand_form("obj { field }".to_owned()));
        assert!(SelectionsParserUtils::is_shorthand_form("... on Fragment { x }".to_owned()));
    }

    pub fn is_shorthand_form_returns_false_for_fragment_definitions(&self) {
        assert_false(SelectionsParserUtils::is_shorthand_form("fragment _ on User { id }".to_owned()));
        assert_false(SelectionsParserUtils::is_shorthand_form(todo!("translate StringTemplateExpression at Kotlin line 161").trim_indent()));
        assert_false(SelectionsParserUtils::is_shorthand_form("\n fragment Main on User { id }".to_owned()));
    }

    pub fn classify_detects_shorthand_field_sets(&self) {
        assert_eq!(SelectionsParserUtils::selections_form::shorthand, SelectionsParserUtils::classify("id name".to_owned()));
        assert_eq!(SelectionsParserUtils::selections_form::shorthand, SelectionsParserUtils::classify("obj { field }".to_owned()));
        assert_eq!(SelectionsParserUtils::selections_form::shorthand, SelectionsParserUtils::classify("... on Fragment { x }".to_owned()));
    }

    pub fn classify_detects_fragment_documents(&self) {
        assert_eq!(SelectionsParserUtils::selections_form::fragments, SelectionsParserUtils::classify("fragment Main on User { id }".to_owned()));
        assert_eq!(SelectionsParserUtils::selections_form::fragments, SelectionsParserUtils::classify("# comment\nfragment Main on User { id }".to_owned()));
    }

    pub fn classify_detects_operation_documents(&self) {
        assert_eq!(SelectionsParserUtils::selections_form::operation, SelectionsParserUtils::classify("{ user { id } }".to_owned()));
        assert_eq!(SelectionsParserUtils::selections_form::operation, SelectionsParserUtils::classify(format!("query Q(\{}: ID!) { user(id: \{}) { id } }", id, id)));
        assert_eq!(SelectionsParserUtils::selections_form::operation, SelectionsParserUtils::classify("mutation { send { ok } }".to_owned()));
        assert_eq!(SelectionsParserUtils::selections_form::operation, SelectionsParserUtils::classify("# lead\nquery { ...F }\nfragment F on Query { x }".to_owned()));
    }

    pub fn wrap_shorthand_as_fragment_creates_valid_fragment_definition(&self) {
        let result = SelectionsParserUtils::wrap_shorthand_as_fragment("id name".to_owned(), "User".to_owned());
        assert_eq!(todo!("translate StringTemplateExpression at Kotlin line 203").trim_indent(), result);
    }

    pub fn find_entry_point_fragment_single_fragment(&self) {
        let fragment = FragmentDefinition::new_fragment_definition()::name("MyFragment".to_owned())::type_condition(TypeName::new("User".to_owned()))::selection_set(SelectionSet::new_selection_set()::build())::build();
        let result = SelectionsParserUtils::find_entry_point_fragment(vec![fragment]);
        assert_eq!("MyFragment".to_owned(), result.name);
    }

    pub fn find_entry_point_fragment_multiple_fragments(&self, secondary_type: String) {
        let fragment1 = FragmentDefinition::new_fragment_definition()::name("A".to_owned())::type_condition(TypeName::new("User".to_owned()))::selection_set(SelectionSet::new_selection_set()::build())::build();
        let main_fragment = FragmentDefinition::new_fragment_definition()::name("Main".to_owned())::type_condition(TypeName::new("User".to_owned()))::selection_set(SelectionSet::new_selection_set()::build())::build();
        let fragment2 = FragmentDefinition::new_fragment_definition()::name("B".to_owned())::type_condition(TypeName::new(secondary_type))::selection_set(SelectionSet::new_selection_set()::build())::build();
        let result = SelectionsParserUtils::find_entry_point_fragment(vec![fragment1, main_fragment, fragment2]);
        assert_eq!("Main".to_owned(), result.name);
    }

    pub fn find_entry_point_fragment_throws_when_multiple_fragments_exist_but_no_main(&self, secondary_type: String) {
        let fragment1 = FragmentDefinition::new_fragment_definition()::name("A".to_owned())::type_condition(TypeName::new("User".to_owned()))::selection_set(SelectionSet::new_selection_set()::build())::build();
        let fragment2 = FragmentDefinition::new_fragment_definition()::name("B".to_owned())::type_condition(TypeName::new(secondary_type))::selection_set(SelectionSet::new_selection_set()::build())::build();
        let exception = todo!("translate CallExpression at Kotlin line 261");
        assert!(todo!("translate PostfixExpression at Kotlin line 264").contains("Main".to_owned()));
    }
}
