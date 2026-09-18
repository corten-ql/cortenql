// Draft only. Source core/engine/api/src/test/kotlin/viaduct/engine/api/select/SelectionsParserTest.kt
use std::collections::{HashMap, HashSet};
use crate::engine_execution_context::EngineExecutionContext;
use crate::fragment::Fragment;
use crate::viaduct_data_fetching_environment::ViaductDataFetchingEnvironment;

// Kotlin line 22
pub struct SelectionsParserTest {

}

impl SelectionsParserTest {
    pub fn new() -> Self {
        Self {  }
    }

    fn mk_env(&self, merge_fields: Field, fragment_map: HashMap<String, FragmentDefinition>) -> DataFetchingEnvironment {
        let field_scope = mockk();
        todo!("translate BinaryExpression at Kotlin line 28");
        let engine_execution_context: EngineExecutionContext = mockk();
        todo!("translate BinaryExpression at Kotlin line 30");
        let env: ViaductDataFetchingEnvironment = mockk();
        let merged_field = MergedField::new_merged_field(merge_fields.to_list())::build();
        todo!("translate BinaryExpression at Kotlin line 33");
        todo!("translate BinaryExpression at Kotlin line 34");
        todo!("translate BinaryExpression at Kotlin line 35");
        return env;
    }

    pub fn throws_on_empty_selections(&self) {
        todo!("translate CallExpression at Kotlin line 41");
    }

    pub fn throws_on_empty_type_name(&self) {
        todo!("translate CallExpression at Kotlin line 48");
    }

    pub fn parses_fieldsets(&self) {
        let parsed = SelectionsParser::parse("Foo".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 58").trim_indent());
        assert_nodes_equal(GJSelectionSet::new(vec![Field::new("id".to_owned()), Field::new("obj".to_owned(), GJSelectionSet::new(vec![Field::new("field".to_owned())])), InlineFragment::new(TypeName::new("Fragment".to_owned()), GJSelectionSet::new(vec![Field::new("x".to_owned())]))]), parsed.selections);
        assert_eq!(1, parsed.fragment_map.len());
        assert!(parsed.fragment_map.contains("Main".to_owned()));
    }

    pub fn parses_fieldsets_with_comments(&self) {
        let parsed = SelectionsParser::parse("Foo".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 87").trim_indent());
        assert_nodes_equal(GJSelectionSet::new(vec![Field::new("id".to_owned())]), parsed.selections);
    }

    pub fn parses_documents(&self) {
        let doc_string = todo!("translate StringTemplateExpression at Kotlin line 99").trim_indent();
        let doc = Parser::parse(doc_string);
        let parsed = SelectionsParser::parse("Foo".to_owned(), doc_string);
        assert_eq!("Foo".to_owned(), parsed.type_name);
        assert_nodes_equal(todo!("translate PostfixExpression at Kotlin line 114").selection_set, parsed.selections);
        assert_eq!(set_of("Fragment".to_owned(), "Main".to_owned()), parsed.fragment_map.keys);
    }

    pub fn parses_documents_without_a_main_fragment_but_with_an_unambiguous_fragment_on_the_requested_type(&self) {
        let doc_string = "fragment X on Foo { x }".to_owned();
        let doc = Parser::parse(doc_string);
        let parsed = SelectionsParser::parse("Foo".to_owned(), doc_string);
        assert_eq!("Foo".to_owned(), parsed.type_name);
        assert_nodes_equal(todo!("translate PostfixExpression at Kotlin line 133").selection_set, parsed.selections);
        assert_eq!(set_of("X".to_owned()), parsed.fragment_map.keys);
    }

    pub fn throws_on_documents_with_ambiguous_entrypoint_fragments(&self) {
        todo!("translate CallExpression at Kotlin line 145");
    }

    pub fn creates_successfully_from_data_fetching_env_single_field(&self) {
        let env = mk_env(Field::new("field".to_owned(), SelectionSet::new(vec![Field::new("x".to_owned())])));
        let parsed = SelectionsParser::from_data_fetching_environment("Foo".to_owned(), env);
        assert_eq!("Foo".to_owned(), parsed.type_name);
        assert_eq!("{x}".to_owned(), AstPrinter::print_ast_compact(parsed.selections));
    }

    pub fn creates_successfully_from_data_fetching_env_single_field_with_subselections(&self) {
        let env = mk_env(Field::new("field".to_owned(), SelectionSet::new(vec![Field::new("x".to_owned(), SelectionSet::new(vec![Field::new("y".to_owned())]))])));
        let parsed = SelectionsParser::from_data_fetching_environment("Foo".to_owned(), env);
        assert_eq!("Foo".to_owned(), parsed.type_name);
        assert_eq!("{x{y}}".to_owned(), AstPrinter::print_ast_compact(parsed.selections));
    }

    pub fn creates_successfully_from_data_fetching_env_multiple_fields_in_merge_group(&self) {
        let env = mk_env(Field::new("field".to_owned(), SelectionSet::new(vec![Field::new("f1".to_owned())])), Field::new("field".to_owned(), SelectionSet::new(vec![Field::new("f2".to_owned())])), Field::new("field".to_owned(), SelectionSet::new(vec![Field::new("f1".to_owned())])));
        let parsed = SelectionsParser::from_data_fetching_environment("Foo".to_owned(), env);
        assert_eq!("Foo".to_owned(), parsed.type_name);
        assert_eq!("{f1 f2 f1}".to_owned(), AstPrinter::print_ast_compact(parsed.selections));
    }

    pub fn creates_successfully_from_data_fetching_env_multiple_fields_with_subselections(&self) {
        let env = mk_env(Field::new("field".to_owned(), SelectionSet::new(vec![Field::new("f1".to_owned(), SelectionSet::new(vec![Field::new("sub1".to_owned())]))])), Field::new("field".to_owned(), SelectionSet::new(vec![Field::new("f2".to_owned(), SelectionSet::new(vec![Field::new("sub2".to_owned())]))])), Field::new("field".to_owned(), SelectionSet::new(vec![Field::new("f1".to_owned(), SelectionSet::new(vec![Field::new("sub3".to_owned())]))])));
        let parsed = SelectionsParser::from_data_fetching_environment("Foo".to_owned(), env);
        assert_eq!("Foo".to_owned(), parsed.type_name);
        assert_eq!("{f1{sub1}f2{sub2}f1{sub3}}".to_owned(), AstPrinter::print_ast_compact(parsed.selections));
    }

    pub fn parses_from_fragment_with_single_definition(&self) {
        let fragment_string = todo!("translate StringTemplateExpression at Kotlin line 239").trim_indent();
        let fragment = Fragment::new(fragment_string);
        let parsed = SelectionsParser::parse(fragment);
        assert_eq!("User".to_owned(), parsed.type_name);
        assert_eq!("{id name profile{bio __typename}__typename}".to_owned(), AstPrinter::print_ast_compact(parsed.selections));
        assert_eq!(set_of("TestFragment".to_owned()), parsed.fragment_map.keys);
    }

    pub fn parses_from_fragment_and_extracts_correct_type_name_and_selections(&self) {
        let fragment_string = todo!("translate StringTemplateExpression at Kotlin line 260").trim_indent();
        let fragment = Fragment::new(fragment_string);
        let parsed = SelectionsParser::parse(fragment);
        assert_eq!("Post".to_owned(), parsed.type_name);
        assert_eq!(1, parsed.fragment_map.len());
        assert_eq!(set_of("PostFragment".to_owned()), parsed.fragment_map.keys);
        let fragment_def = todo!("translate PostfixExpression at Kotlin line 276");
        assert_eq!("Post".to_owned(), fragment_def.type_condition.name);
    }
}
