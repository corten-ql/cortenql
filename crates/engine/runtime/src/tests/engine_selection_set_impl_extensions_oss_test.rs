// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/select/EngineSelectionSetImplExtensionsOSSTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::engine_selection_set::EngineSelection;
use vd_engine_api::fragment::Fragment;
use vd_engine_api::fragment::FragmentSource;
use vd_engine_api::fragment_variables::FragmentVariables;
use vd_engine_api::selections_parser::SelectionsParser;
use crate::constraints::Constraints;
use vd_shared_graphql::graph_ql_type_relations::GraphQLTypeRelation;

// Kotlin line 29
pub struct EngineSelectionSetImplExtensionsOSSTest {
    schema: Inferred,
}

impl EngineSelectionSetImplExtensionsOSSTest {
    pub fn new() -> Self {
        Self { schema: mk_schema(todo!("translate StringTemplateExpression at Kotlin line 32").trim_indent()) }
    }

    fn assert_equals(&self, a: Node<KotlinAny>, b: Node<KotlinAny>) {
        assert_eq!(AstPrinter::print_ast_compact(a), AstPrinter::print_ast_compact(b));
    }

    fn mk(&self, type_: String, selections: String, vars: HashMap<String, Option<KotlinAny>>, schema: GraphQLSchema) -> EngineSelectionSetImpl { EngineSelectionSetImpl::create(SelectionsParser::parse(type_, selections), vars, EngineSchema::new(schema)) }

    pub fn to_nodelike_selection_set_document(&self) {
        let node = mk("Foo".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 77").trim_indent());
        let query = node.to_nodelike_selection_set("node".to_owned(), vec![]);
        let node2 = query.selection_set_for_field("Query".to_owned(), "node".to_owned()).selection_set_for_type("Foo".to_owned());
        assert!(node2.selection_set_for_field("Foo".to_owned(), "node".to_owned()).selection_set_for_type("Bar".to_owned()).contains_field("Bar".to_owned(), "x".to_owned()));
        assert!(node2.selection_set_for_field("Foo".to_owned(), "node".to_owned()).selection_set_for_type("Foo".to_owned()).contains_field("Foo".to_owned(), "int".to_owned()));
    }

    pub fn to_nodelike_selection_set_does_not_throw_on_node_selectionsets(&self) {
        todo!("translate CallExpression at Kotlin line 111");
    }

    pub fn to_nodelike_selection_set_throws_on_non_node_selectionsets(&self) {
        let ss = mk("Query".to_owned(), "__typename".to_owned());
        todo!("translate CallExpression at Kotlin line 120");
    }

    pub fn to_selection_set_empty(&self) {
        let selections = mk("Node".to_owned(), "__typename @skip(if:true)".to_owned()).to_selection_set().selections;
        assert!(selections.is_empty());
    }

    pub fn to_selection_set_field(&self) {
        let selections = mk("Node".to_owned(), "id".to_owned()).to_selection_set();
        assert_eq!(SelectionSet::new(vec![InlineFragment::new(TypeName::new("Node".to_owned()), SelectionSet::new(vec![Field::new("id".to_owned())]))]), selections);
    }

    pub fn to_selection_set_inline_fragment(&self) {
        let selections = mk("Node".to_owned(), "... on Foo { int }".to_owned()).to_selection_set();
        assert_eq!(SelectionSet::new(vec![InlineFragment::new(TypeName::new("Foo".to_owned()), SelectionSet::new(vec![Field::new("int".to_owned())]))]), selections);
    }

    pub fn to_selection_set_fragment_spread(&self) {
        let selections = mk("Node".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 176").trim_indent()).to_selection_set();
        assert_eq!(SelectionSet::new(vec![InlineFragment::new(TypeName::new("Foo".to_owned()), SelectionSet::new(vec![Field::new("int".to_owned())]))]), selections);
    }

    pub fn to_fragment_definition_empty(&self) {
        let frag = mk("Node".to_owned(), "__typename @skip(if:true)".to_owned()).to_fragment_definition();
        assert_eq!(FragmentDefinition::new_fragment_definition()::name("Main".to_owned())::type_condition(TypeName::new("Node".to_owned()))::selection_set(SelectionSet::new(vec![]))::build(), frag);
    }

    pub fn to_fragment_definition_field(&self) {
        let raw = mk("Node".to_owned(), "id".to_owned());
        let frag = raw.to_fragment_definition();
        assert_eq!(FragmentDefinition::new_fragment_definition()::name("Main".to_owned())::type_condition(TypeName::new("Node".to_owned()))::selection_set(raw.to_selection_set())::build(), frag);
    }

    pub fn to_fragment_definition_inline_fragment(&self) {
        let raw = mk("Node".to_owned(), "... on Foo { int }".to_owned());
        let frag = raw.to_fragment_definition();
        assert_eq!(FragmentDefinition::new_fragment_definition()::name("Main".to_owned())::type_condition(TypeName::new("Node".to_owned()))::selection_set(raw.to_selection_set())::build(), frag);
    }

    pub fn to_fragment_definition_fragment_spread(&self) {
        let raw = mk("Node".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 247").trim_indent());
        let frag = raw.to_fragment_definition();
        assert_eq!(FragmentDefinition::new_fragment_definition()::name("Main".to_owned())::type_condition(TypeName::new("Node".to_owned()))::selection_set(raw.to_selection_set())::build(), frag);
    }

    pub fn to_document_empty(&self) {
        assert!(mk("Node".to_owned(), "__typename @skip(if:true)".to_owned()).to_document().definitions.is_empty());
    }

    pub fn to_document_field(&self) {
        assert_eq!(Parser::parse("fragment Main on Node { ... on Node { id } }".to_owned()), mk("Node".to_owned(), "id".to_owned()).to_document());
    }

    pub fn to_document_inline_fragment(&self) {
        assert_eq!(Parser::parse("fragment Main on Node { ... on Foo { int } }".to_owned()), mk("Node".to_owned(), "... on Foo { int }".to_owned()).to_document());
    }

    pub fn to_document_fragment_spread(&self) {
        assert_eq!(Parser::parse("fragment Main on Node { ... on Foo { int } }".to_owned()), mk("Node".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 296")).to_document());
    }

    fn test_print_as_field_set(&self, type_: String, selections: String, expected: String, vars: HashMap<String, Option<KotlinAny>>) {
        let result = mk(type_, selections, vars);
        assert_eq!(expected, result.print_as_field_set());
        assert_eq!(result.to_selection_set(), mk(type_, result.print_as_field_set()).to_selection_set());
    }

    pub fn print_as_field_set_fragment_spread(&self) {
        test_print_as_field_set("Node".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 324").trim_indent(), "...on Foo{int}".to_owned());
    }

    pub fn print_as_field_set_aliased_fields(&self) {
        test_print_as_field_set("Foo".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 336").trim_indent(), "...on Foo{anotherId:id}".to_owned());
    }

    pub fn print_as_field_set_field_with_args(&self) {
        test_print_as_field_set("Query".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 347").trim_indent(), todo!("translate StringTemplateExpression at Kotlin line 350"), map_of(todo!("translate BinaryExpression at Kotlin line 352")));
    }

    pub fn print_as_field_set_field_with_subselections(&self) {
        test_print_as_field_set("Foo".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 361").trim_indent(), "...on Foo{node{id}}".to_owned());
    }

    pub fn hash(&self) {
        let sss = (0 .. 500).todo!("translate CallExpression at Kotlin line 371");
        let hashes = sss.todo!("translate CallExpression at Kotlin line 374").to_set();
        assert_eq!(sss.len(), hashes.len());
    }

    fn mk_fragment(&self, type_: String, vars: HashMap<String, Option<KotlinAny>>) -> EngineSelectionSetImpl {
        let schema = mk_schema(todo!("translate StringTemplateExpression at Kotlin line 383").trim_indent());
        let type_def = schema.get_object_type(type_);
        let context = EngineSelectionSetContext::new(vars, HashMap::new(), EngineSchema::new(schema), GraphQLContext::get_default(), Locale::get_default());
        return EngineSelectionSetImpl::new(type_def, vec![], HashSet::new(), Constraints::unconstrained::narrow_to_impls(type_def, context.schema), context);
    }

    pub fn to_fragment_creates_fragment_with_correct_source_and_variables(&self) {
        let engine_selection_set = mk_fragment("Node".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 413")));
        let fragment = engine_selection_set.to_fragment();
        let expected_fragment = Fragment::new(FragmentSource::create(engine_selection_set.to_document()), FragmentVariables::from_map(map_of(todo!("translate BinaryExpression at Kotlin line 417"))));
        assert_eq!(expected_fragment.document, fragment.document);
        assert_eq!(expected_fragment.variables.as_map(), fragment.variables.as_map());
    }

    pub fn all_coords_leaf_fields_on_object_type(&self) {
        assert_eq!(set_of(todo!("translate BinaryExpression at Kotlin line 436"), todo!("translate BinaryExpression at Kotlin line 436")), mk("Foo".to_owned(), "id int".to_owned()).all_coords(EngineSchema::new(self.schema)));
    }

    pub fn all_coords_introspection_fields_are_included(&self) {
        assert_eq!(set_of(todo!("translate BinaryExpression at Kotlin line 446")), mk("Foo".to_owned(), "__typename".to_owned()).all_coords(EngineSchema::new(self.schema)));
    }

    pub fn all_coords_interface_type_condition_expands_to_all_concrete_types(&self) {
        assert_eq!(set_of(todo!("translate BinaryExpression at Kotlin line 454"), todo!("translate BinaryExpression at Kotlin line 454")), mk("Node".to_owned(), "id".to_owned()).all_coords(EngineSchema::new(self.schema)));
    }

    pub fn all_coords_traversable_field_recurses_into_nested_selections(&self) {
        assert_eq!(set_of(todo!("translate BinaryExpression at Kotlin line 463"), todo!("translate BinaryExpression at Kotlin line 464"), todo!("translate BinaryExpression at Kotlin line 465")), mk("Foo".to_owned(), "node { id }".to_owned()).all_coords(EngineSchema::new(self.schema)));
    }

    pub fn all_coords_empty_selection_returns_empty_set(&self) {
        assert_eq!(HashSet::new(), mk("Foo".to_owned(), "__typename @skip(if: true)".to_owned()).all_coords(EngineSchema::new(self.schema)));
    }

    pub fn all_coords_abstract_field_recursion_includes_all_concrete_branches(&self) {
        let polymorphic_schema = mk_schema(todo!("translate StringTemplateExpression at Kotlin line 483").trim_indent());
        assert_eq!(set_of(todo!("translate BinaryExpression at Kotlin line 494"), todo!("translate BinaryExpression at Kotlin line 495"), todo!("translate BinaryExpression at Kotlin line 496"), todo!("translate BinaryExpression at Kotlin line 497")), mk("I".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 501").trim_indent(), polymorphic_schema).all_coords(EngineSchema::new(polymorphic_schema)));
    }

    pub fn all_coords_concrete_parent_scope_ignores_sibling_object_from_interface_fragment(&self) {
        let schema = mk_schema(todo!("translate StringTemplateExpression at Kotlin line 515").trim_indent());
        assert_eq!(set_of(todo!("translate BinaryExpression at Kotlin line 524"), todo!("translate BinaryExpression at Kotlin line 524"), todo!("translate BinaryExpression at Kotlin line 524")), mk("Foo".to_owned(), "... on HasChild { child { __typename } }".to_owned(), schema).all_coords(EngineSchema::new(schema)));
    }

    pub fn reachable_objects_leaf_fields_return_empty_set(&self) {
        assert_eq!(HashSet::new(), mk("Foo".to_owned(), "id int".to_owned()).reachable_objects(EngineSchema::new(self.schema)));
    }

    pub fn reachable_objects_traversable_field_includes_nested_concrete_types(&self) {
        assert_eq!(set_of("Foo".to_owned(), "Bar".to_owned()), mk("Foo".to_owned(), "node { id }".to_owned()).reachable_objects(EngineSchema::new(self.schema)));
    }

    pub fn reachable_objects_empty_selection_returns_empty_set(&self) {
        assert_eq!(HashSet::new(), mk("Foo".to_owned(), "__typename @skip(if: true)".to_owned()).reachable_objects(EngineSchema::new(self.schema)));
    }

    pub fn reachable_objects_abstract_field_recursion_includes_all_concrete_branches(&self) {
        let polymorphic_schema = mk_schema(todo!("translate StringTemplateExpression at Kotlin line 560").trim_indent());
        assert_eq!(set_of("A".to_owned(), "B".to_owned()), mk("I".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 573").trim_indent(), polymorphic_schema).reachable_objects(EngineSchema::new(polymorphic_schema)));
    }

    pub fn reachable_objects_concrete_parent_scope_ignores_sibling_object_from_interface_fragment(&self) {
        let schema = mk_schema(todo!("translate StringTemplateExpression at Kotlin line 587").trim_indent());
        assert_eq!(set_of("Foo".to_owned(), "Bar".to_owned()), mk("Foo".to_owned(), "... on HasChild { child { __typename } }".to_owned(), schema).reachable_objects(EngineSchema::new(schema)));
    }

    pub fn coord_returns_type_condition_to_field_name(&self) {
        let sel = EngineSelection::new("Foo".to_owned(), "id".to_owned(), "id".to_owned());
        assert_eq!(todo!("translate BinaryExpression at Kotlin line 610"), sel.coord);
    }

    pub fn coord_uses_field_name_not_selection_name_for_aliases(&self) {
        let sel = EngineSelection::new("Foo".to_owned(), "id".to_owned(), "myAlias".to_owned());
        assert_eq!(todo!("translate BinaryExpression at Kotlin line 616"), sel.coord);
    }

    pub fn coordinates_leaf_fields(&self) {
        assert_eq!(set_of(todo!("translate BinaryExpression at Kotlin line 624"), todo!("translate BinaryExpression at Kotlin line 624")), mk("Foo".to_owned(), "id int".to_owned()).coordinates);
    }

    pub fn coordinates_aliased_field_uses_field_name(&self) {
        assert_eq!(set_of(todo!("translate BinaryExpression at Kotlin line 632")), mk("Foo".to_owned(), "myId: id".to_owned()).coordinates);
    }

    pub fn coordinates_inline_fragment_preserves_type_condition(&self) {
        assert_eq!(set_of(todo!("translate BinaryExpression at Kotlin line 640")), mk("Node".to_owned(), "... on Foo { int }".to_owned()).coordinates);
    }

    pub fn coordinates_empty_selection_set(&self) {
        assert_eq!(HashSet::new(), mk("Foo".to_owned(), "__typename @skip(if: true)".to_owned()).coordinates);
    }

    pub fn relation_same_type_returns_same(&self) {
        let ess = mk("Foo".to_owned(), "id".to_owned());
        let sel = EngineSelection::new("Foo".to_owned(), "id".to_owned(), "id".to_owned());
        assert_eq!(GraphQLTypeRelation::same, ess.relation(EngineSchema::new(self.schema), sel));
    }

    pub fn relation_interface_condition_on_concrete_ess_returns_narrower_than(&self) {
        let ess = mk("Foo".to_owned(), "id".to_owned());
        let sel = EngineSelection::new("Node".to_owned(), "id".to_owned(), "id".to_owned());
        assert_eq!(GraphQLTypeRelation::narrower_than, ess.relation(EngineSchema::new(self.schema), sel));
    }

    pub fn relation_concrete_condition_on_interface_ess_returns_wider_than(&self) {
        let ess = mk("Node".to_owned(), "id".to_owned());
        let sel = EngineSelection::new("Foo".to_owned(), "id".to_owned(), "id".to_owned());
        assert_eq!(GraphQLTypeRelation::wider_than, ess.relation(EngineSchema::new(self.schema), sel));
    }

    pub fn mk_schema(&self, sdl: String) -> GraphQLSchema {
        let tdr = SchemaParser::new()::parse(sdl);
        return SchemaGenerator::new()::make_executable_schema(tdr, RuntimeWiring::mocked_wiring);
    }
}
