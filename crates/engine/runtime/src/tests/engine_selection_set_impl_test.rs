// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/select/EngineSelectionSetImplTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::coordinate::Coordinate;
use vd_engine_api::engine_selection_set::EngineSelection;
use vd_engine_api::engine_selection_set::EngineSelectionSet;
use vd_engine_api::tests::mocks::MockSchema;
use vd_engine_api::selections_parser::SelectionsParser;
use vd_shared_graphql::parsed_selections::ParsedSelections;

// Kotlin line 23
pub struct EngineSelectionSetImplTest {
    default_sdl: String,
}

impl EngineSelectionSetImplTest {
    pub fn new() -> Self {
        Self { default_sdl: todo!("translate StringTemplateExpression at Kotlin line 25") }
    }

    fn mk(&self, typename: String, selections: String, sdl: String, vars: HashMap<String, Option<KotlinAny>>) -> EngineSelectionSetImpl { MockSchema::mk(sdl)::todo!("translate CallExpression at Kotlin line 50") }

    fn mk_with_pruned_fragments(&self, typename: String, selections: String, sdl: String, vars: HashMap<String, Option<KotlinAny>>) -> EngineSelectionSetImpl { MockSchema::mk(sdl)::todo!("translate CallExpression at Kotlin line 64") }

    pub fn create_simple_fieldset(&self) {
        let ss = mk("Foo".to_owned(), "id".to_owned());
        assert_eq!(set_of("id".to_owned()), ss.type_fields.keys);
    }

    pub fn create_nested_fieldset(&self) {
        let ss = mk("Foo".to_owned(), "id foo { int }".to_owned());
        assert_eq!(set_of("id".to_owned(), "foo".to_owned()), ss.type_fields.keys);
    }

    pub fn create_aliased_fields(&self) {
        let ss = mk("Foo".to_owned(), "a: id, b: id".to_owned());
        assert_eq!(set_of("id".to_owned()), ss.type_fields.keys);
    }

    pub fn create_conditional_field(&self) {
        let ss = mk("Node".to_owned(), "id @skip(if:true)".to_owned());
        assert!(ss.type_fields.is_empty());
    }

    pub fn create_conditional_fields_with_bound_variables(&self) {
        let mut ss = mk("Foo".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 99"), map_of(todo!("translate BinaryExpression at Kotlin line 99")));
        assert_eq!(set_of(), ss.type_fields.keys);
        ss = mk("Foo".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 102"), map_of(todo!("translate BinaryExpression at Kotlin line 102")));
        assert_eq!(set_of("id".to_owned()), ss.type_fields.keys);
        ss = mk("Foo".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 105"), map_of(todo!("translate BinaryExpression at Kotlin line 105")));
        assert_eq!(set_of("id".to_owned()), ss.type_fields.keys);
        ss = mk("Foo".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 108"), map_of(todo!("translate BinaryExpression at Kotlin line 108")));
        assert_eq!(set_of(), ss.type_fields.keys);
    }

    pub fn create_conditional_fields_with_unbound_variables(&self) {
        let mut ss = mk("Foo".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 114"));
        assert_eq!(set_of("id".to_owned()), ss.type_fields.keys);
        ss = mk("Foo".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 117"));
        assert_eq!(set_of("id".to_owned()), ss.type_fields.keys);
        ss = mk("Foo".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 120"));
        assert_eq!(set_of("id".to_owned()), ss.type_fields.keys);
        ss = mk("Foo".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 123"));
        assert_eq!(set_of("id".to_owned()), ss.type_fields.keys);
    }

    pub fn create_contradictory_skip_and_include_with_same_variable_are_pruned(&self) {
        let ss = mk("Foo".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 129"));
        assert_false(ss.contains_selection("Foo".to_owned(), "id".to_owned()));
    }

    pub fn create_unsatisfiable_type_condition_is_pruned(&self) {
        let ss = mk("Foo".to_owned(), "... on Node { ... on Baz { id } }".to_owned());
        assert_false(ss.contains_field("Foo".to_owned(), "id".to_owned()));
    }

    pub fn add_variables_unused_variables(&self) {
        let ss1 = mk("Foo".to_owned(), "id".to_owned());
        let mut ss2 = ss1.add_variables(map_of(todo!("translate BinaryExpression at Kotlin line 146")));
        assert_eq!(ss1.selections(), ss2.selections());
    }

    pub fn add_variables_re_evaluates_constraints_for_fields(&self) {
        let mut ss = mk("Foo".to_owned(), format!("id @skip(if:\{})", var));
        assert!(ss.add_variables(map_of(todo!("translate BinaryExpression at Kotlin line 153"))).is_empty());
    }

    pub fn add_variables_re_evaluates_constraints_for_inline_fragments(&self) {
        let mut ss = mk("Foo".to_owned(), format!("... @skip(if:\{}) { id }", var));
        assert!(ss.add_variables(map_of(todo!("translate BinaryExpression at Kotlin line 159"))).is_empty());
    }

    pub fn add_variables_re_evaluates_constraints_for_fragment_spreads(&self) {
        let mut ss = mk("Foo".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 166").trim_indent());
        assert!(ss.add_variables(map_of(todo!("translate BinaryExpression at Kotlin line 171"))).is_empty());
    }

    pub fn to_selection_set_culls_fields_whose_subselections_are_entirely_pruned(&self) {
        mk("Query".to_owned(), "x q { x @skip(if:true) }".to_owned(), "extend type Query { x:Int q:Query }".to_owned()).todo!("translate CallExpression at Kotlin line 176");
    }

    pub fn to_selection_set_culls_unreachable_subselections_with_unbound_contradictory_variables(&self) {
        let mut ss = mk("Query".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 194").trim_indent(), "extend type Query { x:Int q:Query }".to_owned());
        assert_eq!(todo!("translate StringTemplateExpression at Kotlin line 203").trim_indent(), AstPrinter::print_ast(ss.to_selection_set()));
    }

    pub fn create_pivots(&self) {
        let ss = mk("Node".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 220"));
        assert_eq!(set_of("id".to_owned()), ss.type_fields.keys);
    }

    pub fn create_nested_same_or_wider_inline_fragments(&self) {
        let ss = mk("Foo".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 233"));
        assert_eq!(set_of("id".to_owned(), "int".to_owned()), ss.type_fields.keys);
    }

    pub fn create_self_fragment(&self) {
        let ss = mk("Node".to_owned(), "... on Node { id }".to_owned());
        assert_eq!(set_of("id".to_owned()), ss.type_fields.keys);
    }

    pub fn create_conditional_self_fragment(&self) {
        let ss = mk("Node".to_owned(), "... on Node @skip(if:true) { id }".to_owned());
        assert!(ss.type_fields.is_empty());
    }

    pub fn create_conditionless_fragment(&self) {
        let ss = mk("Node".to_owned(), "... { id }".to_owned());
        assert_eq!(set_of("id".to_owned()), ss.type_fields.keys);
    }

    pub fn create_conditional_conditionless_fragment(&self) {
        let ss = mk("Node".to_owned(), "... @skip(if:true) { id }".to_owned());
        assert_eq!(set_of(), ss.type_fields.keys);
    }

    pub fn create_cyclic_fragment_spreads(&self) {
        todo!("translate CallExpression at Kotlin line 273");
    }

    pub fn create_missing_fragment_definition(&self) {
        todo!("translate CallExpression at Kotlin line 287");
    }

    pub fn create_skipped_inline_fragment_tolerates_pruned_nested_fragment_definition(&self) {
        let ss = mk_with_pruned_fragments("Foo".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 296").trim_indent());
        assert!(ss.contains_field("Foo".to_owned(), "id".to_owned()));
        assert_false(ss.contains_field("Foo".to_owned(), "int".to_owned()));
    }

    pub fn create_skipped_fragment_spread_tolerates_pruned_fragment_definition(&self) {
        let ss = mk_with_pruned_fragments("Foo".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 315").trim_indent());
        assert!(ss.contains_field("Foo".to_owned(), "id".to_owned()));
        assert_false(ss.contains_field("Foo".to_owned(), "int".to_owned()));
    }

    pub fn create_active_fragment_spread_still_requires_fragment_definition(&self) {
        todo!("translate CallExpression at Kotlin line 330");
    }

    pub fn contains_field_simple(&self) {
        let ss = mk("Foo".to_owned(), "id".to_owned());
        assert!(ss.contains_field("Foo".to_owned(), "id".to_owned()));
        assert_false(ss.contains_field("Foo".to_owned(), "int".to_owned()));
    }

    pub fn contains_field_union(&self) {
        let ss = mk("FooOrStruct".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 355"));
        assert!(ss.contains_field("FooOrStruct".to_owned(), "__typename".to_owned()));
        assert!(ss.contains_field("Foo".to_owned(), "id".to_owned()));
        assert_false(ss.contains_field("Foo".to_owned(), "int".to_owned()));
        assert!(ss.contains_field("Foo".to_owned(), "__typename".to_owned()));
        assert!(ss.contains_field("Struct".to_owned(), "int".to_owned()));
        assert!(ss.contains_field("Struct".to_owned(), "__typename".to_owned()));
    }

    pub fn contains_field_interface(&self) {
        let ss = mk("Node".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 377"));
        assert!(ss.contains_field("Node".to_owned(), "id".to_owned()));
        assert!(ss.contains_field("Foo".to_owned(), "bar".to_owned()));
        assert!(ss.contains_field("Foo".to_owned(), "id".to_owned()));
        assert!(ss.contains_field("Baz".to_owned(), "__typename".to_owned()));
        assert!(ss.contains_field("Baz".to_owned(), "id".to_owned()));
    }

    pub fn contains_field_untyped_inline_fragment_inherits_enclosing_type_condition(&self) {
        let ss = mk("Node".to_owned(), "... on Foo { ... { int } }".to_owned());
        assert!(ss.contains_field("Foo".to_owned(), "int".to_owned()));
        assert_false(ss.contains_field("Node".to_owned(), "int".to_owned()));
    }

    pub fn contains_field_widening_inline_fragment_inherits_enclosing_type_constraint(&self) {
        let ss = mk("Node".to_owned(), "... on Baz { ... on Node { id } }".to_owned());
        assert!(ss.contains_field("Node".to_owned(), "id".to_owned()));
        assert!(ss.contains_field("Baz".to_owned(), "id".to_owned()));
        assert_false(ss.contains_field("Foo".to_owned(), "id".to_owned()));
    }

    pub fn contains_field_simple_type_projections_do_not_change_contained_fields(&self) {
        let ss = mk("Node".to_owned(), "id ... on Foo { bar }".to_owned());
        todo!("translate NamedFunction at Kotlin line 415");
        ss.also(todo!("translate CallableReferenceExpression at Kotlin line 422")).selection_set_for_type("Foo".to_owned()).also(todo!("translate CallableReferenceExpression at Kotlin line 423")).selection_set_for_type("Node".to_owned()).also(todo!("translate CallableReferenceExpression at Kotlin line 424"));
    }

    pub fn contains_field_projecting_into_sibling_types_prunes_fields(&self) {
        let ss = mk("Foo".to_owned(), "id bar".to_owned()).selection_set_for_type("Node".to_owned()).selection_set_for_type("Baz".to_owned());
        assert(ss.is_empty());
    }

    pub fn contains_selection_empty(&self) {
        mk("Query".to_owned(), "__typename @skip(if:true)".to_owned(), "extend type Query { x: Int }".to_owned()).todo!("translate CallExpression at Kotlin line 438");
    }

    pub fn contains_selection_fields_and_aliases(&self) {
        let sdl = "extend type Query { x: Int }".to_owned();
        mk("Query".to_owned(), "x".to_owned(), sdl).todo!("translate CallExpression at Kotlin line 452");
        mk("Query".to_owned(), "a:x".to_owned(), sdl).todo!("translate CallExpression at Kotlin line 457");
    }

    pub fn contains_selection_type_conditions(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 465").trim_indent();
        mk("Iface".to_owned(), "a:x, ... on Foo {b:y}".to_owned(), sdl).todo!("translate CallExpression at Kotlin line 472");
    }

    pub fn field_directives_of_selection_detects_directive_and_coerces_arguments(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 480").trim_indent();
        let ss = mk("Query".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 486"), sdl, map_of(todo!("translate BinaryExpression at Kotlin line 488")));
        let directives = todo!("translate PostfixExpression at Kotlin line 491");
        assert!(directives.has_directive("testDirective".to_owned()));
        assert!(directives.todo!("translate CallExpression at Kotlin line 495"));
        assert_false(directives.has_directive("missingDirective".to_owned()));
    }

    pub fn plus_selection_set_empty(&self) {
        let ss = mk("Node".to_owned(), "__typename @skip(if:true)".to_owned());
        assert_eq!(ss, ss + GJSelectionSet::new(vec![]));
    }

    pub fn plus_selection_set_field(&self) {
        let ss = mk("Node".to_owned(), "__typename @skip(if:true)".to_owned()) + GJSelectionSet::new(vec![Field::new("id".to_owned())]);
        assert_eq!(set_of("id".to_owned()), ss.type_fields.keys);
    }

    pub fn plus_selection_set_self_inline_fragment(&self) {
        let ss = mk("Node".to_owned(), "__typename @skip(if:true)".to_owned()) + GJSelectionSet::new(vec![InlineFragment::new(TypeName::new("Node".to_owned()), GJSelectionSet::new(vec![Field::new("id".to_owned())]))]);
        assert_eq!(set_of("id".to_owned()), ss.type_fields.keys);
    }

    pub fn plus_selection_set_conditionless_inline_fragment(&self) {
        let ss = mk("Node".to_owned(), "__typename @skip(if:true)".to_owned()) + GJSelectionSet::new(vec![InlineFragment::new(None, GJSelectionSet::new(vec![Field::new("id".to_owned())]))]);
        assert_eq!(set_of("id".to_owned()), ss.type_fields.keys);
    }

    pub fn plus_selection_set_wider_interface_inline_fragment(&self) {
        let ss = mk("Foo".to_owned(), "__typename @skip(if:true)".to_owned()) + GJSelectionSet::new(vec![InlineFragment::new(TypeName::new("Node".to_owned()), GJSelectionSet::new(vec![Field::new("id".to_owned())]))]);
        assert_eq!(set_of("id".to_owned()), ss.type_fields.keys);
    }

    pub fn plus_selection_set_wider_union_inline_fragment(&self) {
        let ss = mk("Foo".to_owned(), "__typename @skip(if:true)".to_owned()) + GJSelectionSet::new(vec![InlineFragment::new(TypeName::new("FooOrStruct".to_owned()), GJSelectionSet::new(vec![Field::new("__typename".to_owned())]))]);
        assert_eq!(set_of("__typename".to_owned()), ss.type_fields.keys);
    }

    pub fn plus_selection_set_union_member_inline_fragment(&self) {
        let ss = mk("FooOrStruct".to_owned(), "__typename @skip(if:true)".to_owned()) + GJSelectionSet::new(vec![InlineFragment::new(TypeName::new("Foo".to_owned()), GJSelectionSet::new(vec![Field::new("id".to_owned())]))]);
        assert_eq!(set_of("id".to_owned()), ss.selection_set_for_type("Foo".to_owned()).type_fields.keys);
    }

    pub fn plus_selection_set_interface_impl_inline_fragment(&self) {
        let ss = mk("Node".to_owned(), "__typename @skip(if:true)".to_owned()) + GJSelectionSet::new(vec![InlineFragment::new(TypeName::new("Foo".to_owned()), GJSelectionSet::new(vec![Field::new("id".to_owned())]))]);
        assert_eq!(set_of("id".to_owned()), ss.selection_set_for_type("Foo".to_owned()).type_fields.keys);
    }

    pub fn plus_selection_set_self_fragment_spread(&self) {
        let ss = mk("Node".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 610")) + GJSelectionSet::new(vec![FragmentSpread::new("Frag".to_owned())]);
        assert_eq!(set_of("id".to_owned()), ss.type_fields.keys);
    }

    pub fn plus_selection_set_parent_interface_fragment_spread(&self) {
        let ss = mk("Foo".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 623")) + GJSelectionSet::new(vec![FragmentSpread::new("Frag".to_owned())]);
        assert_eq!(set_of("id".to_owned()), ss.type_fields.keys);
    }

    pub fn plus_selection_set_union_member_fragment_spread(&self) {
        let ss = mk("FooOrStruct".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 636")) + GJSelectionSet::new(vec![FragmentSpread::new("Frag".to_owned())]);
        assert_eq!(HashSet::new(), ss.type_fields.keys);
        assert_eq!(set_of("id".to_owned()), ss.selection_set_for_type("Foo".to_owned()).type_fields.keys);
    }

    pub fn plus_selection_set_interface_impl_fragment_spread(&self) {
        let ss = mk("Node".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 650")) + GJSelectionSet::new(vec![FragmentSpread::new("Frag".to_owned())]);
        assert_eq!(HashSet::new(), ss.type_fields.keys);
        assert_eq!(set_of("id".to_owned()), ss.selection_set_for_type("Foo".to_owned()).type_fields.keys);
    }

    pub fn requests_type_simple_object(&self) {
        let ss = mk("Foo".to_owned(), "int".to_owned());
        assert!(ss.requests_type("Foo".to_owned()));
    }

    pub fn requests_type_empty_object(&self) {
        let ss = mk("Foo".to_owned(), "__typename @skip(if:true)".to_owned());
        assert!(ss.requests_type("Foo".to_owned()));
        assert!(ss.requests_type("Node".to_owned()));
    }

    pub fn requests_type_union_narrowing(&self) {
        let ss = mk("FooOrStruct".to_owned(), "... on Foo { int }".to_owned());
        assert!(ss.requests_type("Foo".to_owned()));
        assert!(ss.requests_type("Foo".to_owned()));
        assert_false(ss.requests_type("Struct".to_owned()));
    }

    pub fn requests_type_union_widening(&self) {
        let ss = mk("Foo".to_owned(), "int".to_owned());
        assert!(ss.requests_type("FooUnion".to_owned()));
        assert!(ss.requests_type("FooOrStruct".to_owned()));
        assert_false(ss.requests_type("Struct".to_owned()));
    }

    pub fn requests_type_interface(&self) {
        let ss = mk("Node".to_owned(), "... on Foo { int }".to_owned());
        assert!(ss.requests_type("Node".to_owned()));
        assert!(ss.requests_type("Foo".to_owned()));
        assert_false(ss.requests_type("Baz".to_owned()));
    }

    pub fn requests_type_interface_widening(&self) {
        let ss = mk("Foo".to_owned(), "int".to_owned());
        assert!(ss.requests_type("Foo".to_owned()));
        assert!(ss.requests_type("Node".to_owned()));
        assert_false(ss.requests_type("Baz".to_owned()));
    }

    pub fn requests_type_simple_type_projections_do_not_change_requested_types(&self) {
        let ss = mk("Foo".to_owned(), "__typename".to_owned());
        todo!("translate NamedFunction at Kotlin line 724");
        ss.also(todo!("translate CallableReferenceExpression at Kotlin line 730")).selection_set_for_type("Node".to_owned()).also(todo!("translate CallableReferenceExpression at Kotlin line 731")).selection_set_for_type("Foo".to_owned()).also(todo!("translate CallableReferenceExpression at Kotlin line 732"));
    }

    pub fn requests_type_deeply_nested_type_condition(&self) {
        todo!("translate NamedFunction at Kotlin line 737");
        let skip = todo!("translate StringTemplateExpression at Kotlin line 747");
        test(todo!("translate StringTemplateExpression at Kotlin line 750").trim_indent());
    }

    pub fn requests_type_empty_type_projection(&self) {
        let ss = mk("Node".to_owned(), "__typename @skip(if:true)".to_owned()).selection_set_for_type("Foo".to_owned());
        assert!(ss.requests_type("Node".to_owned()));
        assert_false(ss.requests_type("Foo".to_owned()));
    }

    pub fn requests_type_subselecting_an_empty_field(&self) {
        let ss = mk("Foo".to_owned(), "__typename @skip(if:true)".to_owned()).selection_set_for_field("Foo".to_owned(), "struct".to_owned());
        assert_false(ss.requests_type("Foo".to_owned()));
        assert_false(ss.requests_type("Struct".to_owned()));
    }

    pub fn is_empty(&self) {
        todo!("translate NamedFunction at Kotlin line 784");
        let skip = todo!("translate StringTemplateExpression at Kotlin line 795");
        test(format!("id {}", skip));
        test(format!("... on Node {} { __typename }", skip));
        test(format!("... on Node { __typename {} }", skip));
        test(todo!("translate StringTemplateExpression at Kotlin line 801").trim_indent());
        test(todo!("translate StringTemplateExpression at Kotlin line 807").trim_indent());
    }

    pub fn is_transitively_empty(&self) {
        todo!("translate NamedFunction at Kotlin line 816");
        let skip = todo!("translate StringTemplateExpression at Kotlin line 827");
        test(todo!("translate StringTemplateExpression at Kotlin line 831").trim_indent());
        test(todo!("translate StringTemplateExpression at Kotlin line 840").trim_indent());
        test(todo!("translate StringTemplateExpression at Kotlin line 849").trim_indent());
        test(todo!("translate StringTemplateExpression at Kotlin line 861").trim_indent());
        test(todo!("translate StringTemplateExpression at Kotlin line 873").trim_indent());
        assert_false(mk("Query".to_owned(), "__type(name:\"Foo\") { __typename }".to_owned()).is_transitively_empty());
        assert!(mk("Query".to_owned(), "__type(name:\"Foo\") { __typename @skip(if:true)}".to_owned()).is_transitively_empty());
    }

    pub fn is_transitively_empty_non_null_wrapped_composite_type(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 895").trim_indent();
        let ss = mk("Node".to_owned(), format!("... on Container { bar { x @skip(if:\{}) } }", skip_if), sdl, map_of(todo!("translate BinaryExpression at Kotlin line 900")));
        assert!(ss.is_transitively_empty());
        let projected = ss.selection_set_for_type("Container".to_owned());
        assert!(todo!("translate IsExpression at Kotlin line 904"));
        assert!(projected.is_transitively_empty());
    }

    pub fn selection_set_for_field_empty_object(&self) {
        assert!(mk("Foo".to_owned(), "__typename @skip(if:true)".to_owned()).selection_set_for_field("Foo".to_owned(), "foo".to_owned()).is_empty());
    }

    pub fn selection_set_for_field_simple_object(&self) {
        let ss = mk("Foo".to_owned(), "foo { int }".to_owned()).selection_set_for_field("Foo".to_owned(), "foo".to_owned());
        assert_eq!(set_of("int".to_owned()), ss.type_fields.keys);
    }

    pub fn selection_set_for_field_merged_selections(&self) {
        let ss = mk("Foo".to_owned(), "s1:foo { int } s2:foo { id }".to_owned()).selection_set_for_field("Foo".to_owned(), "foo".to_owned());
        assert_eq!(set_of("int".to_owned(), "id".to_owned()), ss.type_fields.keys);
    }

    pub fn selection_set_for_field_throws_for_non_composite_field_type(&self) {
        todo!("translate NamedFunction at Kotlin line 935");
        test("__typename".to_owned());
        test("int".to_owned());
        test("bar".to_owned());
        test("unknown".to_owned());
    }

    pub fn selection_set_for_field_throws_for_unknown_field(&self) {
        let ss = mk("Foo".to_owned(), "__typename @skip(if:true)".to_owned());
        todo!("translate CallExpression at Kotlin line 951");
    }

    pub fn selection_set_for_field_unrelated_type_with_same_field_names(&self) {
        let ss = mk("Foo".to_owned(), "bar { x }".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 961"));
        todo!("translate CallExpression at Kotlin line 968");
    }

    pub fn selection_set_for_field_union_member(&self) {
        let ss = mk("FooOrStruct".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 977")).selection_set_for_field("Foo".to_owned(), "struct".to_owned());
        assert_eq!(set_of("int".to_owned()), ss.type_fields.keys);
    }

    pub fn selection_set_for_field_interface_impl(&self) {
        let ss = mk("Node".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 994")).selection_set_for_field("Foo".to_owned(), "struct".to_owned());
        assert_eq!(set_of("int".to_owned()), ss.type_fields.keys);
    }

    pub fn selection_set_for_field_multiple_fragments(&self) {
        let ss = mk("Node".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 1010")).selection_set_for_field("Foo".to_owned(), "foo".to_owned());
        assert_eq!(set_of("id".to_owned(), "int".to_owned(), "bar".to_owned()), ss.type_fields.keys);
    }

    pub fn selection_set_for_field_interface_widening(&self) {
        let ss = mk("Foo".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 1031"), todo!("translate StringTemplateExpression at Kotlin line 1036"));
        assert!(ss.selection_set_for_field("Node".to_owned(), "bar".to_owned()).is_empty());
    }

    pub fn selection_set_for_field_interface_field_merging(&self) {
        let ss = mk("Node".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 1051"), todo!("translate StringTemplateExpression at Kotlin line 1059"));
        assert_eq!(set_of("x".to_owned()), ss.selection_set_for_field("Node".to_owned(), "bar".to_owned()).type_fields.keys);
        assert_eq!(set_of("x".to_owned(), "y".to_owned()), ss.selection_set_for_field("Foo".to_owned(), "bar".to_owned()).type_fields.keys);
    }

    pub fn selection_set_for_field_abstract_abstract_interface_spreads(&self) {
        let ss = mk("Node".to_owned(), "... on HasBar { bar { int } }".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 1087"));
        assert_eq!(set_of("int".to_owned()), ss.selection_set_for_field("Foo".to_owned(), "bar".to_owned()).type_fields.keys);
        assert_eq!(set_of("int".to_owned()), ss.selection_set_for_field("HasBar".to_owned(), "bar".to_owned()).type_fields.keys);
    }

    pub fn selection_set_for_field_recursive_field_traversal(&self) {
        let mut ss = mk("Foo".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 1105").trim_indent());
        assert_eq!(set_of("id".to_owned(), "foo".to_owned()), ss.type_fields.keys);
        ss = ss.selection_set_for_field("Foo".to_owned(), "foo".to_owned());
        assert_eq!(set_of("int".to_owned(), "foo".to_owned()), ss.type_fields.keys);
        ss = ss.selection_set_for_field("Foo".to_owned(), "foo".to_owned());
        assert_eq!(set_of("bar".to_owned()), ss.type_fields.keys);
    }

    pub fn selection_set_for_field_deeply_nested_field(&self) {
        let ss = mk("Node".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 1127"));
        assert_eq!(set_of("bar".to_owned()), ss.selection_set_for_field("Foo".to_owned(), "foo".to_owned()).type_fields.keys);
    }

    pub fn selection_set_for_field_composite_introspection_fields(&self) {
        let ss = mk("Query".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 1150"));
        assert_eq!(set_of("__typename".to_owned()), ss.selection_set_for_field("Query".to_owned(), "__type".to_owned()).type_fields.keys);
    }

    pub fn selection_set_for_selection_empty(&self) {
        mk("Query".to_owned(), "__typename @skip(if:true)".to_owned(), "extend type Query { x: Query }".to_owned()).todo!("translate CallExpression at Kotlin line 1163");
    }

    pub fn selection_set_for_selection_invalid(&self) {
        mk("Query".to_owned(), "x".to_owned(), "extend type Query { x: Int }".to_owned()).todo!("translate CallExpression at Kotlin line 1172");
    }

    pub fn selection_set_for_selection_subselect_field(&self) {
        let sdl = "extend type Query { x: Int, y: Int, q: Query }".to_owned();
        mk("Query".to_owned(), "q { x }, u:q { y }".to_owned(), sdl).selection_set_for_selection("Query".to_owned(), "q".to_owned()).todo!("translate CallExpression at Kotlin line 1184");
    }

    pub fn selection_set_for_selection_subselect_alias(&self) {
        let sdl = "extend type Query { x: Int, y: Int, q: Query }".to_owned();
        mk("Query".to_owned(), "a:q { x }, b:q { y }".to_owned(), sdl).todo!("translate CallExpression at Kotlin line 1194").todo!("translate CallExpression at Kotlin line 1202");
    }

    pub fn selection_set_for_selection_type_conditions(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 1214").trim_indent();
        mk("Iface".to_owned(), "a:x { aa:__typename }, ... on Foo { b:y { bb:__typename } }".to_owned(), sdl).todo!("translate CallExpression at Kotlin line 1220");
        mk("Iface".to_owned(), "x {a: __typename}, ... on Foo { x {b: __typename }}".to_owned(), sdl).todo!("translate CallExpression at Kotlin line 1232");
    }

    pub fn selection_set_for_selection_composite_introspection_fields(&self) {
        let ss = mk("Query".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 1251"));
        assert_eq!(set_of("__typename".to_owned()), ss.selection_set_for_selection("Query".to_owned(), "a".to_owned()).type_fields.keys);
    }

    pub fn selection_set_for_selection_widening_inline_fragment_keeps_enclosing_type_constraint(&self) {
        let ss = mk("Foo".to_owned(), "foo { ... on Node { id } }".to_owned()).selection_set_for_selection("Foo".to_owned(), "foo".to_owned());
        assert!(ss.contains_field("Node".to_owned(), "id".to_owned()));
        assert!(ss.contains_field("Foo".to_owned(), "id".to_owned()));
        assert_false(ss.contains_field("Baz".to_owned(), "id".to_owned()));
    }

    pub fn selection_set_for_type_simple_object(&self) {
        let ss = mk("Foo".to_owned(), "int".to_owned()).selection_set_for_type("Foo".to_owned());
        assert_eq!(set_of("int".to_owned()), ss.type_fields.keys);
    }

    pub fn selection_set_for_type_narrowing_union(&self) {
        let ss = mk("FooOrStruct".to_owned(), "__typename ... on Foo { id }".to_owned());
        assert_eq!(ss, ss.selection_set_for_type("FooOrStruct".to_owned()));
        assert_eq!(set_of("__typename".to_owned(), "id".to_owned()), ss.selection_set_for_type("Foo".to_owned()).type_fields.keys);
        assert_eq!(set_of("__typename".to_owned()), ss.selection_set_for_type("Struct".to_owned()).type_fields.keys);
    }

    pub fn selection_set_for_type_narrowing_interface(&self) {
        let ss = mk("Node".to_owned(), "id ... on Foo { int }".to_owned());
        assert_eq!(ss, ss.selection_set_for_type("Node".to_owned()));
        assert_eq!(set_of("id".to_owned(), "int".to_owned()), ss.selection_set_for_type("Foo".to_owned()).type_fields.keys);
        assert_eq!(set_of("id".to_owned()), ss.selection_set_for_type("Baz".to_owned()).type_fields.keys);
    }

    pub fn selection_set_for_type_widening_inline_fragment_keeps_enclosing_type_constraint(&self) {
        let ss = mk("Node".to_owned(), "... on Baz { ... on Node { id } }".to_owned());
        assert_eq!(set_of("id".to_owned()), ss.selection_set_for_type("Node".to_owned()).type_fields.keys);
        assert_eq!(set_of("id".to_owned()), ss.selection_set_for_type("Baz".to_owned()).type_fields.keys);
        assert_eq!(HashSet::new(), ss.selection_set_for_type("Foo".to_owned()).type_fields.keys);
    }

    pub fn selection_set_for_type_widening_fragment_spread_keeps_enclosing_type_constraint(&self) {
        let ss = mk("Node".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 1315").trim_indent());
        assert_eq!(set_of("id".to_owned()), ss.selection_set_for_type("Node".to_owned()).type_fields.keys);
        assert_eq!(set_of("id".to_owned()), ss.selection_set_for_type("Baz".to_owned()).type_fields.keys);
        assert_eq!(HashSet::new(), ss.selection_set_for_type("Foo".to_owned()).type_fields.keys);
    }

    pub fn selection_set_for_type_widen_to_interface(&self) {
        let ss = mk("Foo".to_owned(), "int ... on Node { id }".to_owned());
        assert_eq!(set_of("id".to_owned()), ss.selection_set_for_type("Node".to_owned()).type_fields.keys);
    }

    pub fn selection_set_for_type_widen_to_union(&self) {
        let ss = mk("Foo".to_owned(), "int ... on FooOrStruct { __typename }".to_owned());
        assert_eq!(set_of("__typename".to_owned()), ss.selection_set_for_type("FooOrStruct".to_owned()).type_fields.keys);
    }

    pub fn selection_set_for_type_abstract_abstract_interface_spreads(&self) {
        let ss = mk("Node".to_owned(), "... on AbstractFoo { x }".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 1356"));
        assert_eq!(set_of("x".to_owned()), ss.selection_set_for_type("Foo".to_owned()).type_fields.keys);
        assert_eq!(set_of("x".to_owned()), ss.selection_set_for_type("AbstractFoo".to_owned()).type_fields.keys);
    }

    pub fn selection_set_for_type_throws_for_unrelated_type(&self) {
        let ss = mk("Foo".to_owned(), "__typename".to_owned());
        todo!("translate CallExpression at Kotlin line 1371");
    }

    pub fn selection_set_for_type_throws_for_non_composite_type(&self) {
        let ss = mk("Foo".to_owned(), "__typename".to_owned());
        todo!("translate CallExpression at Kotlin line 1379");
    }

    pub fn selection_set_for_type_deeply_nested_type_condition(&self) {
        let ss = mk("Node".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 1388").trim_indent());
        assert_eq!(set_of("id".to_owned(), "__typename".to_owned()), ss.selection_set_for_type("Foo".to_owned()).type_fields.keys);
    }

    pub fn selection_set_for_type_returns_projected_engine_selection_set_for_concrete_types(&self) {
        let projected = mk("Node".to_owned(), "id ... on Foo { int }".to_owned()).selection_set_for_type("Foo".to_owned());
        assert!(todo!("translate IsExpression at Kotlin line 1413"), todo!("translate StringTemplateExpression at Kotlin line 1413"));
        assert_eq!("Foo".to_owned(), projected.type_);
    }

    pub fn selection_set_for_type_identity_optimization_returns_engine_selection_set_impl_for_same_concrete_type(&self) {
        let ss = mk("Foo".to_owned(), "id".to_owned());
        assert_same(ss, ss.selection_set_for_type("Foo".to_owned()));
    }

    pub fn selection_set_for_type_abstract_types_return_engine_selection_set_impl(&self) {
        let result = mk("Foo".to_owned(), "id ... on Node { __typename }".to_owned()).selection_set_for_type("Node".to_owned());
        assert!(todo!("translate IsExpression at Kotlin line 1426"), todo!("translate StringTemplateExpression at Kotlin line 1426"));
    }

    pub fn equals_equivalent_impls_compare_equal_when_built_from_same_schema_instance(&self) {
        let schema = MockSchema::mk(self.default_sdl);
        let parsed_selections = SelectionsParser::parse("Node".to_owned(), "id ... on Foo { int }".to_owned());
        let first = EngineSelectionSetImpl::create(parsed_selections, HashMap::new(), schema);
        let second = EngineSelectionSetImpl::create(parsed_selections, HashMap::new(), schema);
        assert_eq!(first, second);
        assert_eq!(first.hash_code(), second.hash_code());
    }

    pub fn equals_equivalent_impls_from_different_schema_instances_are_not_equal(&self) {
        let parsed_selections = SelectionsParser::parse("Node".to_owned(), "id ... on Foo { int }".to_owned());
        let first = EngineSelectionSetImpl::create(parsed_selections, HashMap::new(), MockSchema::mk(self.default_sdl));
        let second = EngineSelectionSetImpl::create(parsed_selections, HashMap::new(), MockSchema::mk(self.default_sdl));
        assert_not_equals(first, second);
    }

    pub fn selections_simple(&self) {
        let ss = mk("Node".to_owned(), "id".to_owned());
        assert_eq!(vec![EngineSelection::new("Node".to_owned(), "id".to_owned(), "id".to_owned())], ss.selections());
    }

    pub fn selections_merged(&self) {
        let ss = mk("Node".to_owned(), "id ... on Node { id }".to_owned());
        assert_eq!(vec![EngineSelection::new("Node".to_owned(), "id".to_owned(), "id".to_owned()), EngineSelection::new("Node".to_owned(), "id".to_owned(), "id".to_owned())], ss.selections());
    }

    pub fn selections_aliased(&self) {
        let ss = mk("Node".to_owned(), "alias: id".to_owned());
        assert_eq!(vec![EngineSelection::new("Node".to_owned(), "id".to_owned(), "alias".to_owned())], ss.selections());
    }

    pub fn selections_skip_and_include(&self) {
        mk("Node".to_owned(), "id @skip(if:true)".to_owned()).todo!("translate CallExpression at Kotlin line 1483");
        mk("Node".to_owned(), "id @include(if:false)".to_owned()).todo!("translate CallExpression at Kotlin line 1486");
    }

    pub fn selections_interface(&self) {
        let ss = mk("Node".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 1495").trim_indent());
        assert_eq!(set_of(EngineSelection::new("Foo".to_owned(), "int".to_owned(), "int".to_owned()), EngineSelection::new("Baz".to_owned(), "id".to_owned(), "id".to_owned())), ss.selections().to_set());
    }

    pub fn selections_abstract_and_concrete_fields(&self) {
        let ss = mk("Node".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 1513").trim_indent());
        assert_eq!(set_of(EngineSelection::new("Node".to_owned(), "id".to_owned(), "id".to_owned()), EngineSelection::new("Foo".to_owned(), "id".to_owned(), "id".to_owned())), ss.selections().to_set());
    }

    pub fn traversable_selections_excludes_simple_scalar_fields(&self) {
        let ss = mk("Query".to_owned(), "__typename, x, e".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 1532").trim_indent());
        assert_eq!(vec![], ss.traversable_selections());
    }

    pub fn traversable_selections_excludes_non_spreadable_reprojections(&self) {
        let ss = mk("Foo".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 1544").trim_indent(), todo!("translate StringTemplateExpression at Kotlin line 1551").trim_indent());
        assert_eq!(vec![], ss.traversable_selections());
    }

    pub fn traversable_selections_includes_spreadable_reprojections(&self) {
        let ss = mk("Foo".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 1565").trim_indent());
        assert_eq!(vec![EngineSelection::new("Foo".to_owned(), "foo".to_owned(), "foo".to_owned())], ss.traversable_selections());
    }

    pub fn traversable_selections_includes_wrapped_composite_types(&self) {
        let ss = mk("Query".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 1581").trim_indent(), todo!("translate StringTemplateExpression at Kotlin line 1590").trim_indent());
        assert_eq!(set_of(EngineSelection::new("Query".to_owned(), "o1".to_owned(), "o1".to_owned()), EngineSelection::new("Query".to_owned(), "o2".to_owned(), "o2".to_owned()), EngineSelection::new("Query".to_owned(), "o3".to_owned(), "o3".to_owned()), EngineSelection::new("Query".to_owned(), "o4".to_owned(), "o4".to_owned())), ss.traversable_selections().to_set());
    }

    pub fn traversable_selections_self_spreads(&self) {
        let ss = mk("Foo".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 1620").trim_indent());
        assert_eq!(vec![EngineSelection::new("Foo".to_owned(), "foo".to_owned(), "foo".to_owned())], ss.traversable_selections());
    }

    pub fn traversable_selections_narrowing_spreads(&self) {
        let ss = mk("FooUnion".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 1636").trim_indent());
        assert_eq!(vec![EngineSelection::new("Foo".to_owned(), "foo".to_owned(), "foo".to_owned())], ss.traversable_selections());
    }

    pub fn arguments_of_selection_empty(&self) {
        let ss = mk("Query".to_owned(), "x @skip(if:true)".to_owned(), "extend type Query { x: Int }".to_owned());
        assert_eq!(None, ss.arguments_of_selection("Query".to_owned(), "x".to_owned()));
    }

    pub fn arguments_of_selection_no_args(&self) {
        let ss = mk("Query".to_owned(), "x".to_owned(), "extend type Query { x: Int }".to_owned());
        assert_eq!(HashMap::new(), ss.arguments_of_selection("Query".to_owned(), "x".to_owned()));
    }

    pub fn arguments_of_selection_args_without_defaults(&self) {
        let ss = mk("Query".to_owned(), "x(y:2)".to_owned(), "extend type Query { x(y:Int):Int }".to_owned());
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 1661")), ss.arguments_of_selection("Query".to_owned(), "x".to_owned()));
    }

    pub fn arguments_of_selection_args_with_variable(&self) {
        let ss = mk("Query".to_owned(), format!("x(y:\{})", yvar), "extend type Query { x(y:Int):Int }".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 1666")));
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 1667")), ss.arguments_of_selection("Query".to_owned(), "x".to_owned()));
    }

    pub fn arguments_of_selection_args_with_default_value(&self) {
        let sdl = "extend type Query { x(y:Int = 2): Int }".to_owned();
        mk("Query".to_owned(), "x".to_owned(), sdl).todo!("translate CallExpression at Kotlin line 1675");
        mk("Query".to_owned(), "x(y:null)".to_owned(), sdl).todo!("translate CallExpression at Kotlin line 1679");
        mk("Query".to_owned(), "x(y:3)".to_owned(), sdl).todo!("translate CallExpression at Kotlin line 1683");
        mk("Query".to_owned(), format!("x(y:\{})", yvar), sdl, map_of(todo!("translate BinaryExpression at Kotlin line 1687"))).todo!("translate CallExpression at Kotlin line 1687");
    }

    pub fn arguments_of_selection_arg_of_input_object(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 1694").trim_indent();
        mk("Query".to_owned(), "x(y:null)".to_owned(), sdl).todo!("translate CallExpression at Kotlin line 1700");
        mk("Query".to_owned(), "x(y:{z:1, input:{z:2}})".to_owned(), sdl).todo!("translate CallExpression at Kotlin line 1704");
        mk("Query".to_owned(), format!("x(y:{z:1, input:{z:\{}}})", varz), map_of(todo!("translate BinaryExpression at Kotlin line 1709")), sdl).todo!("translate CallExpression at Kotlin line 1709");
    }

    pub fn arguments_of_selection_arg_of_input_object_with_defaults(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 1717").trim_indent();
        mk("Query".to_owned(), "x".to_owned(), sdl).todo!("translate CallExpression at Kotlin line 1723");
        mk("Query".to_owned(), "x(y:{})".to_owned(), sdl).todo!("translate CallExpression at Kotlin line 1727");
    }

    pub fn arguments_of_selection_arg_of_list(&self) {
        mk("Query".to_owned(), "x(y: [[1], [2, 3]])".to_owned(), "extend type Query { x(y: [[Int]]): Int }".to_owned()).todo!("translate CallExpression at Kotlin line 1734");
    }

    pub fn arguments_of_selection_arg_of_list_with_defaults(&self) {
        let sdl = "extend type Query { x(y: [[Int]] = [[1], [2,3]]): Int }".to_owned();
        mk("Query".to_owned(), "x".to_owned(), sdl).todo!("translate CallExpression at Kotlin line 1743");
        mk("Query".to_owned(), "x(y:null)".to_owned(), sdl).todo!("translate CallExpression at Kotlin line 1747");
        mk("Query".to_owned(), "x(y:[null])".to_owned(), sdl).todo!("translate CallExpression at Kotlin line 1750");
        mk("Query".to_owned(), "x(y:[[null]])".to_owned(), sdl).todo!("translate CallExpression at Kotlin line 1753");
        mk("Query".to_owned(), "x(y:[[-1]])".to_owned(), sdl).todo!("translate CallExpression at Kotlin line 1757");
    }

    pub fn arguments_of_selection_type_conditions(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 1764").trim_indent();
        mk("Iface".to_owned(), "a:x(z:1), ... on Foo { b:x(z:2), c:y(z:3) }".to_owned(), sdl).todo!("translate CallExpression at Kotlin line 1774");
    }

    pub fn arguments_of_selection_projected_defaults(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 1784").trim_indent();
        mk("Iface".to_owned(), "x".to_owned(), sdl).todo!("translate CallExpression at Kotlin line 1790");
    }

    pub fn arguments_of_selection_arg_of_list_of_object_with_defaults(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 1798").trim_indent();
        mk("Query".to_owned(), "x".to_owned(), sdl).todo!("translate CallExpression at Kotlin line 1804");
    }

    pub fn resolve_selection_unaliased(&self) {
        mk("Query".to_owned(), "x".to_owned(), "extend type Query { x: Int }".to_owned()).todo!("translate CallExpression at Kotlin line 1811");
    }

    pub fn resolve_selection_aliased(&self) {
        mk("Query".to_owned(), "y:x".to_owned(), "extend type Query { x: Int }".to_owned()).todo!("translate CallExpression at Kotlin line 1821");
    }

    pub fn resolve_selection_type_conditions(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 1831").trim_indent();
        mk("Iface".to_owned(), "x, ...on Foo {y, a:x}".to_owned(), sdl).todo!("translate CallExpression at Kotlin line 1837");
    }

    pub fn to_selection_set_empty(&self) {
        mk("Query".to_owned(), "x @skip(if:true)".to_owned(), "extend type Query { x:Int }".to_owned()).todo!("translate CallExpression at Kotlin line 1861");
    }

    pub fn to_selection_set_cull_empty_selections(&self) {
        mk("Query".to_owned(), "x q { x @skip(if:true) }".to_owned(), "extend type Query { x:Int q:Query }".to_owned()).todo!("translate CallExpression at Kotlin line 1868");
    }

    pub fn to_selection_set_unbound_variables(&self) {
        mk("Query".to_owned(), format!("x @skip(if:\{})", skip_if), "extend type Query {x:Int}".to_owned()).todo!("translate CallExpression at Kotlin line 1884");
    }

    pub fn to_selection_set_fragment_spreads(&self) {
        let sdl = "extend type Query { x:Int, q:Query }".to_owned();
        let ss = todo!("translate StringTemplateExpression at Kotlin line 1901").trim_indent();
        mk("Query".to_owned(), ss, sdl).todo!("translate CallExpression at Kotlin line 1912");
    }

    pub fn print_as_field_set_empty(&self) {
        mk("Query".to_owned(), "x @skip(if:true)".to_owned(), "extend type Query {x:Int}".to_owned()).todo!("translate CallExpression at Kotlin line 1937");
    }

    pub fn print_as_field_set_bound_variables(&self) {
        mk("Query".to_owned(), format!("x @skip(if:\{})", var), "extend type Query {x:Int}".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 1944"))).todo!("translate CallExpression at Kotlin line 1944");
    }

    pub fn print_as_field_set_unbound_variables(&self) {
        mk("Query".to_owned(), format!("x @skip(if:\{})", var), "extend type Query {x:Int}".to_owned()).todo!("translate CallExpression at Kotlin line 1951");
    }

    pub fn print_as_field_set_fragment_spreads(&self) {
        let sdl = "extend type Query { x:Int, q:Query }".to_owned();
        let ss = todo!("translate StringTemplateExpression at Kotlin line 1959").trim_indent();
        mk("Query".to_owned(), ss, sdl).todo!("translate CallExpression at Kotlin line 1970");
    }

    pub fn use_case_chained_type_projection(&self) {
        let ss = mk("Int1".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 1982"), todo!("translate StringTemplateExpression at Kotlin line 1993"));
        ss.todo!("translate CallExpression at Kotlin line 2003").selection_set_for_type("Int2".to_owned()).todo!("translate CallExpression at Kotlin line 2005").selection_set_for_type("Obj".to_owned()).todo!("translate CallExpression at Kotlin line 2007");
    }

    pub fn use_case_chained_field_traversal(&self) {
        let ss = mk("Foo".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 2014"), todo!("translate StringTemplateExpression at Kotlin line 2026"));
        ss.todo!("translate CallExpression at Kotlin line 2036").selection_set_for_field("Foo".to_owned(), "bar".to_owned()).todo!("translate CallExpression at Kotlin line 2038").selection_set_for_field("Bar".to_owned(), "baz".to_owned()).todo!("translate CallExpression at Kotlin line 2040").selection_set_for_field("Baz".to_owned(), "foo".to_owned()).todo!("translate CallExpression at Kotlin line 2042").selection_set_for_field("Foo".to_owned(), "bar".to_owned()).todo!("translate CallExpression at Kotlin line 2044");
    }

    pub fn use_case_mixed_projections_and_traversal(&self) {
        let ss = mk("Fork".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 2061"), todo!("translate StringTemplateExpression at Kotlin line 2080"));
        ss.todo!("translate CallExpression at Kotlin line 2091").todo!("translate CallExpression at Kotlin line 2097").todo!("translate CallExpression at Kotlin line 2121");
    }

    pub fn conditionally_excluded_result_keys_empty_when_no_fields_are_skipped(&self) {
        let ss = mk("Foo".to_owned(), "id int".to_owned());
        assert!(ss.conditionally_excluded_result_keys().is_empty());
    }

    pub fn conditionally_excluded_result_keys_includes_field_dropped_by_static_skip_directive(&self) {
        let ss = mk("Foo".to_owned(), "id @skip(if:true) int".to_owned());
        assert_eq!(set_of("id".to_owned()), ss.conditionally_excluded_result_keys());
        assert_eq!(set_of(EngineSelection::new("Foo".to_owned(), "int".to_owned(), "int".to_owned())), ss.selections().to_set());
    }

    pub fn conditionally_excluded_result_keys_includes_field_dropped_by_static_include_directive(&self) {
        let ss = mk("Foo".to_owned(), "id @include(if:false) int".to_owned());
        assert_eq!(set_of("id".to_owned()), ss.conditionally_excluded_result_keys());
    }

    pub fn conditionally_excluded_result_keys_alias_is_used_as_result_key(&self) {
        let ss = mk("Foo".to_owned(), "aliasedId: id @skip(if:true) int".to_owned());
        assert_eq!(set_of("aliasedId".to_owned()), ss.conditionally_excluded_result_keys());
    }

    pub fn conditionally_excluded_result_keys_unbound_variable_does_not_exclude_field(&self) {
        let mut ss = mk("Foo".to_owned(), format!("id @skip(if:\{})", var));
        assert!(ss.conditionally_excluded_result_keys().is_empty());
        assert_eq!(vec![EngineSelection::new("Foo".to_owned(), "id".to_owned(), "id".to_owned())], ss.selections());
    }

    pub fn conditionally_excluded_result_keys_add_variables_excludes_field_when_variable_drops_it(&self) {
        let mut ss = mk("Foo".to_owned(), format!("id @skip(if:\{})", var));
        let mut with_var = ss.add_variables(map_of(todo!("translate BinaryExpression at Kotlin line 2182")));
        assert_eq!(set_of("id".to_owned()), with_var.conditionally_excluded_result_keys());
        assert!(with_var.selections().is_empty());
    }

    pub fn conditionally_excluded_result_keys_add_variables_does_not_exclude_field_when_variable_keeps_it(&self) {
        let mut ss = mk("Foo".to_owned(), format!("id @skip(if:\{})", var));
        let mut with_var = ss.add_variables(map_of(todo!("translate BinaryExpression at Kotlin line 2190")));
        assert!(with_var.conditionally_excluded_result_keys().is_empty());
        assert_eq!(vec![EngineSelection::new("Foo".to_owned(), "id".to_owned(), "id".to_owned())], with_var.selections());
    }

    pub fn conditionally_excluded_result_keys_add_variables_accumulates_with_pre_existing_excluded_keys(&self) {
        let mut ss = mk("Foo".to_owned(), format!("id @skip(if:true) int @skip(if:\{})", var));
        assert_eq!(set_of("id".to_owned()), ss.conditionally_excluded_result_keys());
        let mut with_var = ss.add_variables(map_of(todo!("translate BinaryExpression at Kotlin line 2199")));
        assert_eq!(set_of("id".to_owned(), "int".to_owned()), with_var.conditionally_excluded_result_keys());
    }

    pub fn conditionally_excluded_result_keys_inline_fragment_skip_tracks_child_fields_as_excluded(&self) {
        let ss = mk("Foo".to_owned(), "id ... on Foo @skip(if:true) { int }".to_owned());
        assert_false(ss.contains_field("Foo".to_owned(), "int".to_owned()));
        assert!(ss.conditionally_excluded_result_keys().contains("int".to_owned()));
    }

    pub fn conditionally_excluded_result_keys_fragment_spread_skip_tracks_child_fields_as_excluded(&self) {
        let ss = mk("Foo".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 2215").trim_indent());
        assert_false(ss.contains_field("Foo".to_owned(), "int".to_owned()));
        assert!(ss.conditionally_excluded_result_keys().contains("int".to_owned()));
    }

    pub fn conditionally_excluded_result_keys_projected_engine_selection_set_delegates_to_source(&self) {
        let ss = mk("FooOrStruct".to_owned(), "... on Foo { id @skip(if:true) int }".to_owned());
        let projected = ss.selection_set_for_type("Foo".to_owned());
        assert!(todo!("translate IsExpression at Kotlin line 2232"));
        assert_eq!(set_of("id".to_owned()), projected.conditionally_excluded_result_keys());
    }

    pub fn conditionally_excluded_result_keys_type_specific_exclusion_does_not_leak_across_projection(&self) {
        let ss = mk("ForkIface".to_owned(), "... on ForkFoo { id @skip(if:true) int } ... on ForkBar { id int }".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 2242").trim_indent());
        let foo_projection = ss.selection_set_for_type("ForkFoo".to_owned());
        assert_eq!(set_of("id".to_owned()), foo_projection.conditionally_excluded_result_keys());
        let bar_projection = ss.selection_set_for_type("ForkBar".to_owned());
        assert!(bar_projection.conditionally_excluded_result_keys().is_empty());
    }

    pub fn conditionally_excluded_result_keys_same_result_key_dropped_under_two_type_conditions_both_tracked(&self) {
        let ss = mk("ForkIface".to_owned(), "... on ForkFoo { id @skip(if:true) int } ... on ForkBar { id @skip(if:true) int }".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 2261").trim_indent());
        let foo_projection = ss.selection_set_for_type("ForkFoo".to_owned());
        assert_eq!(set_of("id".to_owned()), foo_projection.conditionally_excluded_result_keys());
        let bar_projection = ss.selection_set_for_type("ForkBar".to_owned());
        assert_eq!(set_of("id".to_owned()), bar_projection.conditionally_excluded_result_keys());
    }
}
