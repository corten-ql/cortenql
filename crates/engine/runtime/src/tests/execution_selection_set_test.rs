// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/ExecutionSelectionSetTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::coordinate::Coordinate;
use vd_engine_api::engine_selection_set::EngineSelection;
use vd_engine_api::engine_selection_set::EngineSelectionSet;
use vd_engine_api::resolver_metadata::ResolverType;
use vd_engine_api::tests::mocks::MockSchema;
use vd_engine_api::selections_parser::SelectionsParser;
use crate::dispatcher_registry::DispatcherRegistry;
use crate::field_resolver_dispatcher::FieldResolverDispatcher;
use crate::node_resolver_dispatcher::NodeResolverDispatcher;
use crate::resolver_selection_projector::ResolverSelectionProjector;

// Kotlin line 24
pub struct ExecutionSelectionSetTest {
    default_sdl: String,
}

impl ExecutionSelectionSetTest {
    pub fn new() -> Self {
        Self { default_sdl: todo!("translate StringTemplateExpression at Kotlin line 26") }
    }

    pub fn resolver_owned_projection_accepts_execution_backed_selections(&self) {
        let selections = mk("Foo".to_owned(), "int struct { int }".to_owned());
        let projected = ResolverSelectionProjector::new(selections.schema, DispatcherRegistry::empty)::project(selections, ResolverType::field);
        assert!(projected.contains_field("Foo".to_owned(), "int".to_owned()));
        assert!(projected.selection_set_for_field("Foo".to_owned(), "struct".to_owned()).contains_field("Struct".to_owned(), "int".to_owned()));
    }

    pub fn resolver_owned_projection_preserves_accumulated_abstract_constraints(&self) {
        let selections = mk("B".to_owned(), "... on A { ... on B { value } }".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 71").trim_indent());
        let projected = project_owned(selections);
        assert!(projected.selection_set_for_type("Both".to_owned()).contains_field("Both".to_owned(), "value".to_owned()));
        assert!(projected.selection_set_for_type("BOnly".to_owned()).is_empty());
    }

    pub fn resolver_owned_projection_preserves_conditional_exclusions(&self) {
        let selections = mk("Foo".to_owned(), "id @skip(if: true) int".to_owned());
        let projected = project_owned(selections);
        assert_eq!(set_of("id".to_owned()), projected.conditionally_excluded_result_keys());
        assert_eq!(vec!["int".to_owned()], projected.selections().todo!("translate CallExpression at Kotlin line 93"));
    }

    pub fn resolver_owned_projection_preserves_interleaved_source_order(&self) {
        let selections = mk("Ordered".to_owned(), "first ... on ConcreteOrdered { middle } last".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 101").trim_indent());
        let projected = project_owned(selections).selection_set_for_type("ConcreteOrdered".to_owned());
        assert_eq!(vec!["first".to_owned(), "middle".to_owned(), "last".to_owned()], projected.selections().todo!("translate CallExpression at Kotlin line 117"));
    }

    pub fn resolver_owned_projection_preserves_first_occurrence_order_across_merged_parents(&self) {
        let selections = mk("Root".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 125").trim_indent(), todo!("translate StringTemplateExpression at Kotlin line 134").trim_indent());
        let projected = project_owned(selections).selection_set_for_field("Root".to_owned(), "item".to_owned());
        assert_eq!(vec!["nested".to_owned(), "middle".to_owned()], projected.selections().todo!("translate CallExpression at Kotlin line 147").distinct());
    }

    pub fn resolver_owned_projection_distinguishes_field_and_node_roots(&self) {
        let selections = mk("Foo".to_owned(), "id int".to_owned());
        let registry = FakeDispatcherRegistry::new(set_of("Foo".to_owned()));
        let field_projection = project_owned(selections, registry, ResolverType::field);
        let node_projection = project_owned(selections, registry, ResolverType::node);
        assert!(field_projection.is_empty());
        assert_eq!(vec!["int".to_owned()], node_projection.selections().todo!("translate CallExpression at Kotlin line 160"));
    }

    pub fn resolver_owned_projection_keeps_empty_embedded_object_valid(&self) {
        let selections = mk("Foo".to_owned(), "struct { int }".to_owned());
        let registry = FakeDispatcherRegistry::new(set_of(todo!("translate BinaryExpression at Kotlin line 167")));
        let projected = project_owned(selections, registry);
        let struct_ = projected.selection_set_for_field("Foo".to_owned(), "struct".to_owned());
        assert_eq!(vec!["struct".to_owned()], projected.selections().todo!("translate CallExpression at Kotlin line 173"));
        assert_eq!(vec!["__typename".to_owned()], struct_.selections().todo!("translate CallExpression at Kotlin line 174"));
    }

    pub fn resolver_owned_projection_keeps_empty_abstract_branches_concrete(&self) {
        let selections = mk("Wrapper".to_owned(), "contact { label }".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 182").trim_indent());
        let registry = FakeDispatcherRegistry::new(set_of(todo!("translate BinaryExpression at Kotlin line 194")), set_of("User".to_owned()));
        let projected = project_owned(selections, registry).selection_set_for_field("Wrapper".to_owned(), "contact".to_owned());
        assert!(projected.selection_set_for_type("User".to_owned()).is_empty());
        assert_eq!(vec!["__typename".to_owned()], projected.selection_set_for_type("LocalContact".to_owned()).selections().todo!("translate CallExpression at Kotlin line 204"));
    }

    pub fn resolver_owned_projection_keeps_abstract_field_when_runtime_directives_remove_every_child(&self) {
        let selections = mk("Wrapper".to_owned(), format!("contact { label @skip(if: \{}) }", skip_label), todo!("translate StringTemplateExpression at Kotlin line 213").trim_indent(), map_of(todo!("translate BinaryExpression at Kotlin line 223")));
        let projected = project_owned(selections, FakeDispatcherRegistry::new(set_of("User".to_owned())));
        let contact = projected.selection_set_for_field("Wrapper".to_owned(), "contact".to_owned());
        assert!(projected.contains_field("Wrapper".to_owned(), "contact".to_owned()));
        assert!(contact.selection_set_for_type("User".to_owned()).is_empty());
        assert_eq!(vec!["__typename".to_owned()], contact.selection_set_for_type("LocalContact".to_owned()).selections().todo!("translate CallExpression at Kotlin line 235"));
    }

    pub fn resolver_owned_projection_retains_only_the_narrowed_abstract_branch_emptied_by_directives(&self) {
        let selections = mk("Wrapper".to_owned(), "contact { ... on LocalContact { label @skip(if: true) } }".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 244").trim_indent());
        let contact = project_owned(selections).selection_set_for_field("Wrapper".to_owned(), "contact".to_owned());
        assert_eq!(vec!["__typename".to_owned()], contact.selection_set_for_type("LocalContact".to_owned()).selections().todo!("translate CallExpression at Kotlin line 257"));
        assert_eq!(vec![], contact.selection_set_for_type("OtherContact".to_owned()).selections());
    }

    pub fn resolver_owned_projection_preserves_aliases_and_argument_variants(&self) {
        let selections = mk("Item".to_owned(), "one: value(size: 1) two: value(size: 2)".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 386").trim_indent());
        let projected = project_owned(selections);
        assert_eq!(vec!["one".to_owned(), "two".to_owned()], projected.selections().todo!("translate CallExpression at Kotlin line 394"));
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 395")), projected.arguments_of_selection("Item".to_owned(), "one".to_owned()));
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 396")), projected.arguments_of_selection("Item".to_owned(), "two".to_owned()));
    }

    fn project_owned(&self, selections: EngineSelectionSet, dispatcher_registry: DispatcherRegistry, resolver_type: ResolverType) -> EngineSelectionSet { ResolverSelectionProjector::new(selections.schema, dispatcher_registry)::project(selections, resolver_type) }

    fn mk(&self, type_name: String, selections: String, sdl: String, vars: HashMap<String, Option<KotlinAny>>) -> EngineSelectionSet {
        let schema = MockSchema::mk(sdl);
        let doc_string = AstPrinter::print_ast(SelectionsParser::parse(type_name, selections)::to_document());
        return ExecutionSelectionSet::create(schema, build_plan(doc_string, schema), vars);
    }

    fn mk_with_pruned_fragments(&self, type_name: String, selections: String, sdl: String, vars: HashMap<String, Option<KotlinAny>>) -> EngineSelectionSet {
        let schema = MockSchema::mk(sdl);
        let doc_string = AstPrinter::print_ast(SelectionsParser::parse(type_name, selections)::to_document());
        let query_plan = build_plan(doc_string, schema);
        return ExecutionSelectionSet::create(schema, query_plan.copy(QueryPlan::fragments::empty), vars);
    }
}

pub struct ExecutionSelectionSetTest_ConditionalExclusionAttribution {

}

impl ExecutionSelectionSetTest_ConditionalExclusionAttribution {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn resolver_owned_projection_retains_a_sibling_branch_emptied_by_directives(&self) {
        let selections = mk("Wrapper".to_owned(), "i { ... on A { x } ... on B { x @skip(if: true) } }".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 272").trim_indent());
        assert_eq!(set_of("x".to_owned()), selections.excluded_keys_of("i".to_owned(), "B".to_owned()));
        let i = project_owned(selections).selection_set_for_field("Wrapper".to_owned(), "i".to_owned());
        assert_eq!(vec!["x".to_owned()], i.selection_set_for_type("A".to_owned()).selections().todo!("translate CallExpression at Kotlin line 284"));
        assert_eq!(vec!["__typename".to_owned()], i.selection_set_for_type("B".to_owned()).selections().todo!("translate CallExpression at Kotlin line 285"));
    }

    pub fn resolver_owned_projection_drops_a_branch_a_widening_type_condition_never_reached(&self) {
        let selections = mk("Wrapper".to_owned(), "u { ... on A { ... on U { __typename @skip(if: true) } x } }".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 293").trim_indent());
        let u = selections.selection_set_for_field("Wrapper".to_owned(), "u".to_owned());
        assert_eq!(set_of("__typename".to_owned()), u.selection_set_for_type("A".to_owned()).conditionally_excluded_result_keys());
        assert_eq!(HashSet::new(), u.selection_set_for_type("B".to_owned()).conditionally_excluded_result_keys());
        let projected = project_owned(selections).selection_set_for_field("Wrapper".to_owned(), "u".to_owned());
        assert_eq!(vec!["x".to_owned()], projected.selection_set_for_type("A".to_owned()).selections().todo!("translate CallExpression at Kotlin line 307"));
        assert_eq!(vec![], projected.selection_set_for_type("B".to_owned()).selections());
    }

    pub fn conditionally_excluded_keys_are_attributed_to_the_types_a_selection_reached(&self) {
        let selections = mk("Wrapper".to_owned(), "i { ... on A { ... on I { x @skip(if: true) } y } }".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 316").trim_indent());
        assert_eq!(set_of("x".to_owned()), selections.excluded_keys_of("i".to_owned(), "A".to_owned()));
        assert_eq!(HashSet::new(), selections.excluded_keys_of("i".to_owned(), "B".to_owned()));
    }

    pub fn variable_driven_exclusions_are_attributed_to_the_types_a_selection_reached(&self) {
        let selections = mk("Wrapper".to_owned(), format!("i { ... on A { ... on I { x @skip(if: \{}) } y } }", s), todo!("translate StringTemplateExpression at Kotlin line 334").trim_indent(), map_of(todo!("translate BinaryExpression at Kotlin line 341")));
        assert_eq!(set_of("x".to_owned()), selections.excluded_keys_of("i".to_owned(), "A".to_owned()));
        assert_eq!(HashSet::new(), selections.excluded_keys_of("i".to_owned(), "B".to_owned()));
        let i = project_owned(selections).selection_set_for_field("Wrapper".to_owned(), "i".to_owned());
        assert_eq!(vec![], i.selection_set_for_type("B".to_owned()).selections());
    }

    pub fn an_exclusion_on_the_abstract_type_is_attributed_to_every_member(&self) {
        let selections = mk("Wrapper".to_owned(), "i { x @skip(if: true) ... on A { y } }".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 356").trim_indent());
        assert_eq!(set_of("x".to_owned()), selections.excluded_keys_of("i".to_owned(), "A".to_owned()));
        assert_eq!(set_of("x".to_owned()), selections.excluded_keys_of("i".to_owned(), "B".to_owned()));
        let i = project_owned(selections).selection_set_for_field("Wrapper".to_owned(), "i".to_owned());
        assert_eq!(vec!["__typename".to_owned()], i.selection_set_for_type("B".to_owned()).selections().todo!("translate CallExpression at Kotlin line 369"));
    }

    fn excluded_keys_of(&self, field: String, branch: String) -> HashSet<String> { selection_set_for_field("Wrapper".to_owned(), field).selection_set_for_type(branch).conditionally_excluded_result_keys() }
}

pub struct ExecutionSelectionSetTest_Creation {

}

impl ExecutionSelectionSetTest_Creation {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn conditional_fields_with_unbound_include_remain(&self) {
        let selections = mk("Foo".to_owned(), format!("id @include(if: \{})", include_field));
        assert!(selections.contains_field("Foo".to_owned(), "id".to_owned()));
    }

    pub fn contradictory_skip_and_include_with_same_variable_are_pruned(&self) {
        let selections = mk("Foo".to_owned(), format!("... @skip(if: \{}) { ... @include(if: \{}) { id } }", condition, condition));
        assert_false(selections.contains_field("Foo".to_owned(), "id".to_owned()));
    }

    pub fn unsatisfiable_type_condition_is_pruned(&self) {
        let selections = mk("Foo".to_owned(), "... on Node { ... on Baz { id } }".to_owned());
        assert_false(selections.contains_field("Foo".to_owned(), "id".to_owned()));
    }

    pub fn cyclic_fragment_spreads_terminate(&self) {
        let selections = mk("Node".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 426").trim_indent());
        assert!(selections.is_empty());
    }

    pub fn missing_fragment_definition_throws(&self) {
        let selections = mk_with_pruned_fragments("Foo".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 440").trim_indent());
        todo!("translate CallExpression at Kotlin line 446");
    }

    pub fn skipped_inline_fragment_tolerates_pruned_nested_fragment_definition(&self) {
        let selections = mk_with_pruned_fragments("Foo".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 455").trim_indent(), map_of(todo!("translate BinaryExpression at Kotlin line 464")));
        assert!(selections.contains_field("Foo".to_owned(), "id".to_owned()));
        assert_false(selections.contains_field("Foo".to_owned(), "int".to_owned()));
    }

    pub fn skipped_fragment_spread_tolerates_pruned_fragment_definition(&self) {
        let selections = mk_with_pruned_fragments("Foo".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 475").trim_indent(), map_of(todo!("translate BinaryExpression at Kotlin line 482")));
        assert!(selections.contains_field("Foo".to_owned(), "id".to_owned()));
        assert_false(selections.contains_field("Foo".to_owned(), "int".to_owned()));
    }

    pub fn active_fragment_spread_requires_pruned_fragment_definition(&self) {
        let selections = mk_with_pruned_fragments("Foo".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 493").trim_indent(), map_of(todo!("translate BinaryExpression at Kotlin line 497")));
        todo!("translate CallExpression at Kotlin line 500");
    }
}

pub struct ExecutionSelectionSetTest_Selections {

}

impl ExecutionSelectionSetTest_Selections {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn simple(&self) {
        let ss = mk("Node".to_owned(), "id".to_owned());
        assert_eq!(vec![EngineSelection::new("Node".to_owned(), "id".to_owned(), "id".to_owned())], ss.selections());
    }

    pub fn merged(&self) {
        let ss = mk("Node".to_owned(), "id ... on Node { id }".to_owned());
        assert_eq!(vec![EngineSelection::new("Node".to_owned(), "id".to_owned(), "id".to_owned()), EngineSelection::new("Node".to_owned(), "id".to_owned(), "id".to_owned())], ss.selections());
    }

    pub fn aliased(&self) {
        let ss = mk("Node".to_owned(), "alias: id".to_owned());
        assert_eq!(vec![EngineSelection::new("Node".to_owned(), "id".to_owned(), "alias".to_owned())], ss.selections());
    }

    pub fn skip_and_include(&self) {
        mk("Node".to_owned(), "id @skip(if:true)".to_owned()).todo!("translate CallExpression at Kotlin line 540");
        mk("Node".to_owned(), "id @include(if:false)".to_owned()).todo!("translate CallExpression at Kotlin line 543");
    }

    pub fn interface(&self) {
        let ss = mk("Node".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 552").trim_indent());
        assert_eq!(set_of(EngineSelection::new("Foo".to_owned(), "int".to_owned(), "int".to_owned()), EngineSelection::new("Baz".to_owned(), "id".to_owned(), "id".to_owned())), ss.selections().to_set());
    }

    pub fn abstract_and_concrete_fields(&self) {
        let ss = mk("Node".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 570").trim_indent());
        assert_eq!(set_of(EngineSelection::new("Node".to_owned(), "id".to_owned(), "id".to_owned()), EngineSelection::new("Foo".to_owned(), "id".to_owned(), "id".to_owned())), ss.selections().to_set());
    }
}

pub struct ExecutionSelectionSetTest_TraversableSelections {

}

impl ExecutionSelectionSetTest_TraversableSelections {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn excludes_simple_scalar_fields(&self) {
        let ss = mk("Query".to_owned(), "__typename, x, e".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 592").trim_indent());
        assert_eq!(vec![], ss.traversable_selections());
    }

    pub fn excludes_non_spreadable_reprojections(&self) {
        let ss = mk("Foo".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 604").trim_indent(), todo!("translate StringTemplateExpression at Kotlin line 611").trim_indent());
        assert_eq!(vec![], ss.traversable_selections());
    }

    pub fn includes_spreadable_reprojections(&self) {
        let ss = mk("Foo".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 625").trim_indent());
        assert_eq!(vec![EngineSelection::new("Foo".to_owned(), "foo".to_owned(), "foo".to_owned())], ss.traversable_selections());
    }

    pub fn includes_wrapped_composite_types(&self) {
        let ss = mk("Query".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 641").trim_indent(), todo!("translate StringTemplateExpression at Kotlin line 650").trim_indent());
        assert_eq!(set_of(EngineSelection::new("Query".to_owned(), "o1".to_owned(), "o1".to_owned()), EngineSelection::new("Query".to_owned(), "o2".to_owned(), "o2".to_owned()), EngineSelection::new("Query".to_owned(), "o3".to_owned(), "o3".to_owned()), EngineSelection::new("Query".to_owned(), "o4".to_owned(), "o4".to_owned())), ss.traversable_selections().to_set());
    }

    pub fn self_spreads(&self) {
        let ss = mk("Foo".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 680").trim_indent());
        assert_eq!(vec![EngineSelection::new("Foo".to_owned(), "foo".to_owned(), "foo".to_owned())], ss.traversable_selections());
    }

    pub fn narrowing_spreads(&self) {
        let ss = mk("FooUnion".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 696").trim_indent());
        assert_eq!(vec![EngineSelection::new("Foo".to_owned(), "foo".to_owned(), "foo".to_owned())], ss.traversable_selections());
    }
}

pub struct ExecutionSelectionSetTest_ArgumentsOfSelection {

}

impl ExecutionSelectionSetTest_ArgumentsOfSelection {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn empty(&self) {
        let ss = mk("Query".to_owned(), "x @skip(if:true)".to_owned(), "extend type Query { x: Int }".to_owned());
        assert_eq!(None, ss.arguments_of_selection("Query".to_owned(), "x".to_owned()));
    }

    pub fn no_args(&self) {
        let ss = mk("Query".to_owned(), "x".to_owned(), "extend type Query { x: Int }".to_owned());
        assert_eq!(HashMap::new(), ss.arguments_of_selection("Query".to_owned(), "x".to_owned()));
    }

    pub fn args_without_defaults(&self) {
        let ss = mk("Query".to_owned(), "x(y:2)".to_owned(), "extend type Query { x(y:Int):Int }".to_owned());
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 724")), ss.arguments_of_selection("Query".to_owned(), "x".to_owned()));
    }

    pub fn args_with_variable(&self) {
        let ss = mk("Query".to_owned(), format!("x(y:\{})", yvar), "extend type Query { x(y:Int):Int }".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 729")));
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 730")), ss.arguments_of_selection("Query".to_owned(), "x".to_owned()));
    }

    pub fn args_with_default_value(&self) {
        let sdl = "extend type Query { x(y:Int = 2): Int }".to_owned();
        mk("Query".to_owned(), "x".to_owned(), sdl).todo!("translate CallExpression at Kotlin line 738");
        mk("Query".to_owned(), "x(y:null)".to_owned(), sdl).todo!("translate CallExpression at Kotlin line 742");
        mk("Query".to_owned(), "x(y:3)".to_owned(), sdl).todo!("translate CallExpression at Kotlin line 746");
        mk("Query".to_owned(), format!("x(y:\{})", yvar), sdl, map_of(todo!("translate BinaryExpression at Kotlin line 750"))).todo!("translate CallExpression at Kotlin line 750");
    }

    pub fn arg_of_input_object(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 757").trim_indent();
        mk("Query".to_owned(), "x(y:null)".to_owned(), sdl).todo!("translate CallExpression at Kotlin line 763");
        mk("Query".to_owned(), "x(y:{z:1, input:{z:2}})".to_owned(), sdl).todo!("translate CallExpression at Kotlin line 767");
        mk("Query".to_owned(), format!("x(y:{z:1, input:{z:\{}}})", varz), map_of(todo!("translate BinaryExpression at Kotlin line 772")), sdl).todo!("translate CallExpression at Kotlin line 772");
    }

    pub fn arg_of_input_object_with_defaults(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 780").trim_indent();
        mk("Query".to_owned(), "x".to_owned(), sdl).todo!("translate CallExpression at Kotlin line 786");
        mk("Query".to_owned(), "x(y:{})".to_owned(), sdl).todo!("translate CallExpression at Kotlin line 790");
    }

    pub fn arg_of_list(&self) {
        mk("Query".to_owned(), "x(y: [[1], [2, 3]])".to_owned(), "extend type Query { x(y: [[Int]]): Int }".to_owned()).todo!("translate CallExpression at Kotlin line 797");
    }

    pub fn arg_of_list_with_defaults(&self) {
        let sdl = "extend type Query { x(y: [[Int]] = [[1], [2,3]]): Int }".to_owned();
        mk("Query".to_owned(), "x".to_owned(), sdl).todo!("translate CallExpression at Kotlin line 806");
        mk("Query".to_owned(), "x(y:null)".to_owned(), sdl).todo!("translate CallExpression at Kotlin line 810");
        mk("Query".to_owned(), "x(y:[null])".to_owned(), sdl).todo!("translate CallExpression at Kotlin line 813");
        mk("Query".to_owned(), "x(y:[[null]])".to_owned(), sdl).todo!("translate CallExpression at Kotlin line 816");
        mk("Query".to_owned(), "x(y:[[-1]])".to_owned(), sdl).todo!("translate CallExpression at Kotlin line 820");
    }

    pub fn type_conditions(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 827").trim_indent();
        mk("Iface".to_owned(), "a:x(z:1), ... on Foo { b:x(z:2), c:y(z:3) }".to_owned(), sdl).todo!("translate CallExpression at Kotlin line 837");
    }

    pub fn projected_defaults(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 847").trim_indent();
        mk("Iface".to_owned(), "x".to_owned(), sdl).todo!("translate CallExpression at Kotlin line 853");
    }

    pub fn arg_of_list_of_object_with_defaults(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 861").trim_indent();
        mk("Query".to_owned(), "x".to_owned(), sdl).todo!("translate CallExpression at Kotlin line 867");
    }
}

pub struct ExecutionSelectionSetTest_ResolveSelection {

}

impl ExecutionSelectionSetTest_ResolveSelection {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn unaliased(&self) {
        mk("Query".to_owned(), "x".to_owned(), "extend type Query { x: Int }".to_owned()).todo!("translate CallExpression at Kotlin line 877");
    }

    pub fn aliased(&self) {
        mk("Query".to_owned(), "y:x".to_owned(), "extend type Query { x: Int }".to_owned()).todo!("translate CallExpression at Kotlin line 887");
    }

    pub fn type_conditions(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 897").trim_indent();
        mk("Iface".to_owned(), "x, ...on Foo {y, a:x}".to_owned(), sdl).todo!("translate CallExpression at Kotlin line 903");
    }
}

pub struct ExecutionSelectionSetTest_ToSelectionSet {

}

impl ExecutionSelectionSetTest_ToSelectionSet {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn empty(&self) {
        mk("Query".to_owned(), "x @skip(if:true)".to_owned(), "extend type Query { x:Int }".to_owned()).todo!("translate CallExpression at Kotlin line 930");
    }

    pub fn cull_empty_selections(&self) {
        mk("Query".to_owned(), "x q { x @skip(if:true) }".to_owned(), "extend type Query { x:Int q:Query }".to_owned()).todo!("translate CallExpression at Kotlin line 937");
    }

    pub fn unbound_variables(&self) {
        mk("Query".to_owned(), format!("x @skip(if:\{})", skip_if), "extend type Query {x:Int}".to_owned()).todo!("translate CallExpression at Kotlin line 953");
    }

    pub fn fragment_spreads(&self) {
        let sdl = "extend type Query { x:Int, q:Query }".to_owned();
        let ss = todo!("translate StringTemplateExpression at Kotlin line 970").trim_indent();
        mk("Query".to_owned(), ss, sdl).todo!("translate CallExpression at Kotlin line 981");
    }

    pub fn culls_unreachable_subselections_with_unbound_contradictory_variables(&self) {
        let selections = mk("Query".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 1006").trim_indent(), "extend type Query { x: Int q: Query }".to_owned());
        assert_eq!(todo!("translate StringTemplateExpression at Kotlin line 1016").trim_indent(), AstPrinter::print_ast(selections.to_selection_set()));
    }
}

pub struct ExecutionSelectionSetTest_PrintAsFieldSet {

}

impl ExecutionSelectionSetTest_PrintAsFieldSet {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn empty(&self) {
        mk("Query".to_owned(), "x @skip(if:true)".to_owned(), "extend type Query {x:Int}".to_owned()).todo!("translate CallExpression at Kotlin line 1036");
    }

    pub fn bound_variables(&self) {
        mk("Query".to_owned(), format!("x @skip(if:\{})", var), "extend type Query {x:Int}".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 1043"))).todo!("translate CallExpression at Kotlin line 1043");
    }

    pub fn unbound_variables(&self) {
        mk("Query".to_owned(), format!("x @skip(if:\{})", var), "extend type Query {x:Int}".to_owned()).todo!("translate CallExpression at Kotlin line 1050");
    }

    pub fn fragment_spreads(&self) {
        let sdl = "extend type Query { x:Int, q:Query }".to_owned();
        let ss = todo!("translate StringTemplateExpression at Kotlin line 1058").trim_indent();
        mk("Query".to_owned(), ss, sdl).todo!("translate CallExpression at Kotlin line 1068");
    }
}

pub struct ExecutionSelectionSetTest_ConditionallyExcludedResultKeys {

}

impl ExecutionSelectionSetTest_ConditionallyExcludedResultKeys {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn empty_when_no_fields_are_skipped(&self) {
        let ss = mk("Foo".to_owned(), "id int".to_owned());
        assert!(ss.conditionally_excluded_result_keys().is_empty());
    }

    pub fn includes_field_dropped_by_static_skip_directive(&self) {
        let ss = mk("Foo".to_owned(), "id @skip(if:true) int".to_owned());
        assert_eq!(set_of("id".to_owned()), ss.conditionally_excluded_result_keys());
        assert_eq!(set_of(EngineSelection::new("Foo".to_owned(), "int".to_owned(), "int".to_owned())), ss.selections().to_set());
    }

    pub fn includes_field_dropped_by_static_include_directive(&self) {
        let ss = mk("Foo".to_owned(), "id @include(if:false) int".to_owned());
        assert_eq!(set_of("id".to_owned()), ss.conditionally_excluded_result_keys());
    }

    pub fn alias_is_used_as_result_key(&self) {
        let ss = mk("Foo".to_owned(), "aliasedId: id @skip(if:true) int".to_owned());
        assert_eq!(set_of("aliasedId".to_owned()), ss.conditionally_excluded_result_keys());
    }

    pub fn unbound_variable_does_not_exclude_field(&self) {
        let mut ss = mk("Foo".to_owned(), format!("id @skip(if:\{})", var));
        assert!(ss.conditionally_excluded_result_keys().is_empty());
        assert_eq!(vec![EngineSelection::new("Foo".to_owned(), "id".to_owned(), "id".to_owned())], ss.selections());
    }

    pub fn add_variables_excludes_field_when_variable_drops_it(&self) {
        let mut ss = mk("Foo".to_owned(), format!("id @skip(if:\{})", var));
        let mut with_var = ss.add_variables(map_of(todo!("translate BinaryExpression at Kotlin line 1114")));
        assert_eq!(set_of("id".to_owned()), with_var.conditionally_excluded_result_keys());
        assert!(with_var.selections().is_empty());
    }

    pub fn add_variables_does_not_exclude_field_when_variable_keeps_it(&self) {
        let mut ss = mk("Foo".to_owned(), format!("id @skip(if:\{})", var));
        let mut with_var = ss.add_variables(map_of(todo!("translate BinaryExpression at Kotlin line 1122")));
        assert!(with_var.conditionally_excluded_result_keys().is_empty());
        assert_eq!(vec![EngineSelection::new("Foo".to_owned(), "id".to_owned(), "id".to_owned())], with_var.selections());
    }

    pub fn add_variables_accumulates_with_pre_existing_excluded_keys(&self) {
        let mut ss = mk("Foo".to_owned(), format!("id @skip(if:true) int @skip(if:\{})", var));
        assert_eq!(set_of("id".to_owned()), ss.conditionally_excluded_result_keys());
        let mut with_var = ss.add_variables(map_of(todo!("translate BinaryExpression at Kotlin line 1131")));
        assert_eq!(set_of("id".to_owned(), "int".to_owned()), with_var.conditionally_excluded_result_keys());
    }

    pub fn inline_fragment_skip_tracks_child_fields_as_excluded(&self) {
        let ss = mk("Foo".to_owned(), "id ... on Foo @skip(if:true) { int }".to_owned());
        assert_false(ss.contains_field("Foo".to_owned(), "int".to_owned()));
        assert!(ss.conditionally_excluded_result_keys().contains("int".to_owned()));
    }

    pub fn fragment_spread_skip_tracks_child_fields_as_excluded(&self) {
        let ss = mk("Foo".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 1147").trim_indent());
        assert_false(ss.contains_field("Foo".to_owned(), "int".to_owned()));
        assert!(ss.conditionally_excluded_result_keys().contains("int".to_owned()));
    }

    pub fn type_specific_exclusion_does_not_leak_across_projection(&self) {
        let ss = mk("ForkIface".to_owned(), "... on ForkFoo { id @skip(if:true) int } ... on ForkBar { id int }".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 1162").trim_indent());
        let foo_projection = ss.selection_set_for_type("ForkFoo".to_owned());
        assert_eq!(set_of("id".to_owned()), foo_projection.conditionally_excluded_result_keys());
        let bar_projection = ss.selection_set_for_type("ForkBar".to_owned());
        assert!(bar_projection.conditionally_excluded_result_keys().is_empty());
    }

    pub fn same_result_key_dropped_under_two_type_conditions_both_tracked(&self) {
        let ss = mk("ForkIface".to_owned(), "... on ForkFoo { id @skip(if:true) int } ... on ForkBar { id @skip(if:true) int }".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 1181").trim_indent());
        let foo_projection = ss.selection_set_for_type("ForkFoo".to_owned());
        assert_eq!(set_of("id".to_owned()), foo_projection.conditionally_excluded_result_keys());
        let bar_projection = ss.selection_set_for_type("ForkBar".to_owned());
        assert_eq!(set_of("id".to_owned()), bar_projection.conditionally_excluded_result_keys());
    }
}

pub struct ExecutionSelectionSetTest_AddVariables {

}

impl ExecutionSelectionSetTest_AddVariables {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn unused_variables_preserve_selections(&self) {
        let selections = mk("Foo".to_owned(), "id".to_owned());
        let with_variables = selections.add_variables(map_of(todo!("translate BinaryExpression at Kotlin line 1201")));
        assert_eq!(selections.selections(), with_variables.selections());
    }

    pub fn recomputes_directive_pruning(&self) {
        let selections = mk("Foo".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 1210").trim_indent());
        let with_variables = selections.add_variables(map_of(todo!("translate BinaryExpression at Kotlin line 1218"), todo!("translate BinaryExpression at Kotlin line 1219")));
        assert!(selections.contains_field("Foo".to_owned(), "id".to_owned()));
        assert!(selections.contains_field("Foo".to_owned(), "int".to_owned()));
        assert!(with_variables.selections().is_empty());
        assert_eq!(set_of("id".to_owned(), "int".to_owned()), with_variables.conditionally_excluded_result_keys());
    }

    pub fn recomputes_directive_pruning_for_inline_fragments(&self) {
        let selections = mk("Foo".to_owned(), format!("... @skip(if: \{}) { id }", skip_fragment));
        let with_variables = selections.add_variables(map_of(todo!("translate BinaryExpression at Kotlin line 1233")));
        assert!(selections.contains_field("Foo".to_owned(), "id".to_owned()));
        assert!(with_variables.is_empty());
        assert_eq!(set_of("id".to_owned()), with_variables.conditionally_excluded_result_keys());
    }

    pub fn recomputes_directive_pruning_for_fragment_spreads(&self) {
        let selections = mk("Foo".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 1244").trim_indent());
        let with_variables = selections.add_variables(map_of(todo!("translate BinaryExpression at Kotlin line 1250")));
        assert!(selections.contains_field("Foo".to_owned(), "id".to_owned()));
        assert!(with_variables.is_empty());
        assert_eq!(set_of("id".to_owned()), with_variables.conditionally_excluded_result_keys());
    }

    pub fn rejects_rebinding(&self) {
        let selections = mk("Foo".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 1261"), map_of(todo!("translate BinaryExpression at Kotlin line 1262")));
        todo!("translate CallExpression at Kotlin line 1265");
    }
}

pub struct ExecutionSelectionSetTest_ToNodelikeSelectionSet {

}

impl ExecutionSelectionSetTest_ToNodelikeSelectionSet {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn preserves_type_conditions(&self) {
        let node_selections = mk("Foo".to_owned(), "int".to_owned()).to_nodelike_selection_set("node".to_owned(), vec![]).selection_set_for_field("Query".to_owned(), "node".to_owned()).selection_set_for_type("Foo".to_owned());
        assert!(node_selections.contains_field("Foo".to_owned(), "int".to_owned()));
        assert_false(node_selections.contains_field("Node".to_owned(), "int".to_owned()));
        assert!(AstPrinter::print_ast_compact(node_selections.to_selection_set())::contains("...on Foo{int}".to_owned()));
    }

    pub fn preserves_conditionally_excluded_result_keys(&self) {
        let node_selections = mk("Foo".to_owned(), "id int @skip(if: true)".to_owned()).to_nodelike_selection_set("node".to_owned(), vec![]).selection_set_for_field("Query".to_owned(), "node".to_owned()).selection_set_for_type("Foo".to_owned());
        assert_eq!(set_of("int".to_owned()), node_selections.conditionally_excluded_result_keys());
    }
}

pub struct ExecutionSelectionSetTest_ToFragment {

}

impl ExecutionSelectionSetTest_ToFragment {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn applies_variables(&self) {
        let selections = mk("Foo".to_owned(), format!("id int @skip(if: \{})", skip_int), map_of(todo!("translate BinaryExpression at Kotlin line 1306")));
        let fragment = selections.to_fragment();
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 1311")), fragment.variables.as_map());
        assert_eq!("fragment Main on Foo {...on Foo{id}}".to_owned(), fragment.document);
    }
}

pub struct ExecutionSelectionSetTest_ContainsField {

}

impl ExecutionSelectionSetTest_ContainsField {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn simple(&self) {
        let ss = mk("Foo".to_owned(), "id".to_owned());
        assert!(ss.contains_field("Foo".to_owned(), "id".to_owned()));
        assert_false(ss.contains_field("Foo".to_owned(), "int".to_owned()));
    }

    pub fn union(&self) {
        let ss = mk("FooOrStruct".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 1332"));
        assert!(ss.contains_field("FooOrStruct".to_owned(), "__typename".to_owned()));
        assert!(ss.contains_field("Foo".to_owned(), "id".to_owned()));
        assert_false(ss.contains_field("Foo".to_owned(), "int".to_owned()));
        assert!(ss.contains_field("Foo".to_owned(), "__typename".to_owned()));
        assert!(ss.contains_field("Struct".to_owned(), "int".to_owned()));
        assert!(ss.contains_field("Struct".to_owned(), "__typename".to_owned()));
    }

    pub fn interface(&self) {
        let ss = mk("Node".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 1354"));
        assert!(ss.contains_field("Node".to_owned(), "id".to_owned()));
        assert!(ss.contains_field("Foo".to_owned(), "bar".to_owned()));
        assert!(ss.contains_field("Foo".to_owned(), "id".to_owned()));
        assert!(ss.contains_field("Baz".to_owned(), "__typename".to_owned()));
        assert!(ss.contains_field("Baz".to_owned(), "id".to_owned()));
    }

    pub fn untyped_inline_fragment_inherits_enclosing_type_condition(&self) {
        let ss = mk("Node".to_owned(), "... on Foo { ... { int } }".to_owned());
        assert!(ss.contains_field("Foo".to_owned(), "int".to_owned()));
        assert_false(ss.contains_field("Node".to_owned(), "int".to_owned()));
    }

    pub fn widening_inline_fragment_inherits_enclosing_type_constraint(&self) {
        let ss = mk("Node".to_owned(), "... on Baz { ... on Node { id } }".to_owned());
        assert!(ss.contains_field("Node".to_owned(), "id".to_owned()));
        assert!(ss.contains_field("Baz".to_owned(), "id".to_owned()));
        assert_false(ss.contains_field("Foo".to_owned(), "id".to_owned()));
    }

    pub fn simple_type_projections_do_not_change_contained_fields(&self) {
        let ss = mk("Node".to_owned(), "id ... on Foo { bar }".to_owned());
        todo!("translate NamedFunction at Kotlin line 1392");
        ss.also(todo!("translate CallableReferenceExpression at Kotlin line 1399")).selection_set_for_type("Foo".to_owned()).also(todo!("translate CallableReferenceExpression at Kotlin line 1400")).selection_set_for_type("Node".to_owned()).also(todo!("translate CallableReferenceExpression at Kotlin line 1401"));
    }

    pub fn projecting_into_sibling_types_prunes_fields(&self) {
        let ss = mk("Foo".to_owned(), "id bar".to_owned()).selection_set_for_type("Node".to_owned()).selection_set_for_type("Baz".to_owned());
        assert(ss.is_empty());
    }
}

pub struct ExecutionSelectionSetTest_ContainsSelection {

}

impl ExecutionSelectionSetTest_ContainsSelection {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn empty(&self) {
        mk("Query".to_owned(), "__typename @skip(if:true)".to_owned(), "extend type Query { x: Int }".to_owned()).todo!("translate CallExpression at Kotlin line 1418");
    }

    pub fn fields_and_aliases(&self) {
        let sdl = "extend type Query { x: Int }".to_owned();
        mk("Query".to_owned(), "x".to_owned(), sdl).todo!("translate CallExpression at Kotlin line 1432");
        mk("Query".to_owned(), "a:x".to_owned(), sdl).todo!("translate CallExpression at Kotlin line 1437");
    }

    pub fn type_conditions(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 1445").trim_indent();
        mk("Iface".to_owned(), "a:x, ... on Foo {b:y}".to_owned(), sdl).todo!("translate CallExpression at Kotlin line 1452");
    }
}

pub struct ExecutionSelectionSetTest_RequestsType {

}

impl ExecutionSelectionSetTest_RequestsType {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn simple_object(&self) {
        let ss = mk("Foo".to_owned(), "int".to_owned());
        assert!(ss.requests_type("Foo".to_owned()));
    }

    pub fn empty_object(&self) {
        let ss = mk("Foo".to_owned(), "__typename @skip(if:true)".to_owned());
        assert!(ss.requests_type("Foo".to_owned()));
        assert!(ss.requests_type("Node".to_owned()));
    }

    pub fn union_narrowing(&self) {
        let ss = mk("FooOrStruct".to_owned(), "... on Foo { int }".to_owned());
        assert!(ss.requests_type("Foo".to_owned()));
        assert!(ss.requests_type("Foo".to_owned()));
        assert_false(ss.requests_type("Struct".to_owned()));
    }

    pub fn union_widening(&self) {
        let ss = mk("Foo".to_owned(), "int".to_owned());
        assert!(ss.requests_type("FooUnion".to_owned()));
        assert!(ss.requests_type("FooOrStruct".to_owned()));
        assert_false(ss.requests_type("Struct".to_owned()));
    }

    pub fn interface(&self) {
        let ss = mk("Node".to_owned(), "... on Foo { int }".to_owned());
        assert!(ss.requests_type("Node".to_owned()));
        assert!(ss.requests_type("Foo".to_owned()));
        assert_false(ss.requests_type("Baz".to_owned()));
    }

    pub fn interface_widening(&self) {
        let ss = mk("Foo".to_owned(), "int".to_owned());
        assert!(ss.requests_type("Foo".to_owned()));
        assert!(ss.requests_type("Node".to_owned()));
        assert_false(ss.requests_type("Baz".to_owned()));
    }

    pub fn simple_type_projections_do_not_change_requested_types(&self) {
        let ss = mk("Foo".to_owned(), "__typename".to_owned());
        todo!("translate NamedFunction at Kotlin line 1525");
        ss.also(todo!("translate CallableReferenceExpression at Kotlin line 1531")).selection_set_for_type("Node".to_owned()).also(todo!("translate CallableReferenceExpression at Kotlin line 1532")).selection_set_for_type("Foo".to_owned()).also(todo!("translate CallableReferenceExpression at Kotlin line 1533"));
    }

    pub fn deeply_nested_type_condition(&self) {
        todo!("translate NamedFunction at Kotlin line 1538");
        let skip = todo!("translate StringTemplateExpression at Kotlin line 1548");
        test(todo!("translate StringTemplateExpression at Kotlin line 1551").trim_indent());
    }

    pub fn empty_type_projection(&self) {
        let ss = mk("Node".to_owned(), "__typename @skip(if:true)".to_owned()).selection_set_for_type("Foo".to_owned());
        assert!(ss.requests_type("Node".to_owned()));
        assert_false(ss.requests_type("Foo".to_owned()));
    }

    pub fn subselecting_an_empty_field(&self) {
        let ss = mk("Foo".to_owned(), "__typename @skip(if:true)".to_owned()).selection_set_for_field("Foo".to_owned(), "struct".to_owned());
        assert_false(ss.requests_type("Foo".to_owned()));
        assert_false(ss.requests_type("Struct".to_owned()));
    }
}

pub struct ExecutionSelectionSetTest_SelectionSetForField {

}

impl ExecutionSelectionSetTest_SelectionSetForField {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn empty_object(&self) {
        assert!(mk("Foo".to_owned(), "__typename @skip(if:true)".to_owned()).selection_set_for_field("Foo".to_owned(), "foo".to_owned()).is_empty());
    }

    pub fn simple_object(&self) {
        let ss = mk("Foo".to_owned(), "foo { int }".to_owned()).selection_set_for_field("Foo".to_owned(), "foo".to_owned());
        assert_eq!(set_of("int".to_owned()), ss.type_fields.keys);
    }

    pub fn merged_selections(&self) {
        let ss = mk("Foo".to_owned(), "s1:foo { int } s2:foo { id }".to_owned()).selection_set_for_field("Foo".to_owned(), "foo".to_owned());
        assert_eq!(set_of("int".to_owned(), "id".to_owned()), ss.type_fields.keys);
    }

    pub fn throws_for_non_composite_field_type(&self) {
        todo!("translate NamedFunction at Kotlin line 1613");
        test("__typename".to_owned());
        test("int".to_owned());
        test("bar".to_owned());
        test("unknown".to_owned());
    }

    pub fn throws_for_unknown_field(&self) {
        let ss = mk("Foo".to_owned(), "__typename @skip(if:true)".to_owned());
        todo!("translate CallExpression at Kotlin line 1629");
    }

    pub fn unrelated_type_with_same_field_names(&self) {
        let ss = mk("Foo".to_owned(), "bar { x }".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 1639"));
        todo!("translate CallExpression at Kotlin line 1646");
    }

    pub fn union_member(&self) {
        let ss = mk("FooOrStruct".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 1655")).selection_set_for_field("Foo".to_owned(), "struct".to_owned());
        assert_eq!(set_of("int".to_owned()), ss.type_fields.keys);
    }

    pub fn interface_impl(&self) {
        let ss = mk("Node".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 1672")).selection_set_for_field("Foo".to_owned(), "struct".to_owned());
        assert_eq!(set_of("int".to_owned()), ss.type_fields.keys);
    }

    pub fn multiple_fragments(&self) {
        let ss = mk("Node".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 1688")).selection_set_for_field("Foo".to_owned(), "foo".to_owned());
        assert_eq!(set_of("id".to_owned(), "int".to_owned(), "bar".to_owned()), ss.type_fields.keys);
    }

    pub fn interface_widening(&self) {
        let ss = mk("Foo".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 1709"), todo!("translate StringTemplateExpression at Kotlin line 1714"));
        assert!(ss.selection_set_for_field("Node".to_owned(), "bar".to_owned()).is_empty());
    }

    pub fn interface_field_merging(&self) {
        let ss = mk("Node".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 1729"), todo!("translate StringTemplateExpression at Kotlin line 1737"));
        assert_eq!(set_of("x".to_owned()), ss.selection_set_for_field("Node".to_owned(), "bar".to_owned()).type_fields.keys);
        assert_eq!(set_of("x".to_owned(), "y".to_owned()), ss.selection_set_for_field("Foo".to_owned(), "bar".to_owned()).type_fields.keys);
    }

    pub fn abstract_abstract_interface_spreads(&self) {
        let ss = mk("Node".to_owned(), "... on HasBar { bar { int } }".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 1765"));
        assert_eq!(set_of("int".to_owned()), ss.selection_set_for_field("Foo".to_owned(), "bar".to_owned()).type_fields.keys);
        assert_eq!(set_of("int".to_owned()), ss.selection_set_for_field("HasBar".to_owned(), "bar".to_owned()).type_fields.keys);
    }

    pub fn recursive_field_traversal(&self) {
        let mut ss = mk("Foo".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 1783").trim_indent());
        assert_eq!(set_of("id".to_owned(), "foo".to_owned()), ss.type_fields.keys);
        ss = ss.selection_set_for_field("Foo".to_owned(), "foo".to_owned());
        assert_eq!(set_of("int".to_owned(), "foo".to_owned()), ss.type_fields.keys);
        ss = ss.selection_set_for_field("Foo".to_owned(), "foo".to_owned());
        assert_eq!(set_of("bar".to_owned()), ss.type_fields.keys);
    }

    pub fn deeply_nested_field(&self) {
        let ss = mk("Node".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 1805"));
        assert_eq!(set_of("bar".to_owned()), ss.selection_set_for_field("Foo".to_owned(), "foo".to_owned()).type_fields.keys);
    }

    pub fn composite_introspection_fields(&self) {
        let ss = mk("Query".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 1828"));
        assert_eq!(set_of("__typename".to_owned()), ss.selection_set_for_field("Query".to_owned(), "__type".to_owned()).type_fields.keys);
    }
}

pub struct ExecutionSelectionSetTest_SelectionSetForSelection {

}

impl ExecutionSelectionSetTest_SelectionSetForSelection {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn empty(&self) {
        mk("Query".to_owned(), "__typename @skip(if:true)".to_owned(), "extend type Query { x: Query }".to_owned()).todo!("translate CallExpression at Kotlin line 1844");
    }

    pub fn invalid(&self) {
        mk("Query".to_owned(), "x".to_owned(), "extend type Query { x: Int }".to_owned()).todo!("translate CallExpression at Kotlin line 1853");
    }

    pub fn subselect_field(&self) {
        let sdl = "extend type Query { x: Int, y: Int, q: Query }".to_owned();
        mk("Query".to_owned(), "q { x }, u:q { y }".to_owned(), sdl).selection_set_for_selection("Query".to_owned(), "q".to_owned()).todo!("translate CallExpression at Kotlin line 1865");
    }

    pub fn subselect_alias(&self) {
        let sdl = "extend type Query { x: Int, y: Int, q: Query }".to_owned();
        mk("Query".to_owned(), "a:q { x }, b:q { y }".to_owned(), sdl).todo!("translate CallExpression at Kotlin line 1875").todo!("translate CallExpression at Kotlin line 1883");
    }

    pub fn type_conditions(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 1895").trim_indent();
        mk("Iface".to_owned(), "a:x { aa:__typename }, ... on Foo { b:y { bb:__typename } }".to_owned(), sdl).todo!("translate CallExpression at Kotlin line 1901");
        mk("Iface".to_owned(), "x {a: __typename}, ... on Foo { x {b: __typename }}".to_owned(), sdl).todo!("translate CallExpression at Kotlin line 1913");
    }

    pub fn composite_introspection_fields(&self) {
        let ss = mk("Query".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 1932"));
        assert_eq!(set_of("__typename".to_owned()), ss.selection_set_for_selection("Query".to_owned(), "a".to_owned()).type_fields.keys);
    }

    pub fn widening_inline_fragment_keeps_enclosing_type_constraint(&self) {
        let ss = mk("Foo".to_owned(), "foo { ... on Node { id } }".to_owned()).selection_set_for_selection("Foo".to_owned(), "foo".to_owned());
        assert!(ss.contains_field("Node".to_owned(), "id".to_owned()));
        assert!(ss.contains_field("Foo".to_owned(), "id".to_owned()));
        assert_false(ss.contains_field("Baz".to_owned(), "id".to_owned()));
    }
}

pub struct ExecutionSelectionSetTest_SelectionSetForType {

}

impl ExecutionSelectionSetTest_SelectionSetForType {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn simple_object(&self) {
        let ss = mk("Foo".to_owned(), "int".to_owned()).selection_set_for_type("Foo".to_owned());
        assert_eq!(set_of("int".to_owned()), ss.type_fields.keys);
    }

    pub fn narrowing_union(&self) {
        let ss = mk("FooOrStruct".to_owned(), "__typename ... on Foo { id }".to_owned());
        assert_eq!(ss, ss.selection_set_for_type("FooOrStruct".to_owned()));
        assert_eq!(set_of("__typename".to_owned(), "id".to_owned()), ss.selection_set_for_type("Foo".to_owned()).type_fields.keys);
        assert_eq!(set_of("__typename".to_owned()), ss.selection_set_for_type("Struct".to_owned()).type_fields.keys);
    }

    pub fn narrowing_interface(&self) {
        let ss = mk("Node".to_owned(), "id ... on Foo { int }".to_owned());
        assert_eq!(ss, ss.selection_set_for_type("Node".to_owned()));
        assert_eq!(set_of("id".to_owned(), "int".to_owned()), ss.selection_set_for_type("Foo".to_owned()).type_fields.keys);
        assert_eq!(set_of("id".to_owned()), ss.selection_set_for_type("Baz".to_owned()).type_fields.keys);
    }

    pub fn widening_inline_fragment_keeps_enclosing_type_constraint(&self) {
        let ss = mk("Node".to_owned(), "... on Baz { ... on Node { id } }".to_owned());
        assert_eq!(set_of("id".to_owned()), ss.selection_set_for_type("Node".to_owned()).type_fields.keys);
        assert_eq!(set_of("id".to_owned()), ss.selection_set_for_type("Baz".to_owned()).type_fields.keys);
        assert_eq!(HashSet::new(), ss.selection_set_for_type("Foo".to_owned()).type_fields.keys);
    }

    pub fn widening_fragment_spread_keeps_enclosing_type_constraint(&self) {
        let ss = mk("Node".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 1999").trim_indent());
        assert_eq!(set_of("id".to_owned()), ss.selection_set_for_type("Node".to_owned()).type_fields.keys);
        assert_eq!(set_of("id".to_owned()), ss.selection_set_for_type("Baz".to_owned()).type_fields.keys);
        assert_eq!(HashSet::new(), ss.selection_set_for_type("Foo".to_owned()).type_fields.keys);
    }

    pub fn widen_to_interface(&self) {
        let ss = mk("Foo".to_owned(), "int ... on Node { id }".to_owned());
        assert_eq!(set_of("id".to_owned()), ss.selection_set_for_type("Node".to_owned()).type_fields.keys);
    }

    pub fn widen_to_union(&self) {
        let ss = mk("Foo".to_owned(), "int ... on FooOrStruct { __typename }".to_owned());
        assert_eq!(set_of("__typename".to_owned()), ss.selection_set_for_type("FooOrStruct".to_owned()).type_fields.keys);
    }

    pub fn abstract_abstract_interface_spreads(&self) {
        let ss = mk("Node".to_owned(), "... on AbstractFoo { x }".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 2040"));
        assert_eq!(set_of("x".to_owned()), ss.selection_set_for_type("Foo".to_owned()).type_fields.keys);
        assert_eq!(set_of("x".to_owned()), ss.selection_set_for_type("AbstractFoo".to_owned()).type_fields.keys);
    }

    pub fn throws_for_unrelated_type(&self) {
        let ss = mk("Foo".to_owned(), "__typename".to_owned());
        todo!("translate CallExpression at Kotlin line 2055");
    }

    pub fn throws_for_non_composite_type(&self) {
        let ss = mk("Foo".to_owned(), "__typename".to_owned());
        todo!("translate CallExpression at Kotlin line 2063");
    }

    pub fn deeply_nested_type_condition(&self) {
        let ss = mk("Node".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 2072").trim_indent());
        assert_eq!(set_of("id".to_owned(), "__typename".to_owned()), ss.selection_set_for_type("Foo".to_owned()).type_fields.keys);
    }

    pub fn identity_optimization_returns_same_object_for_same_concrete_type(&self) {
        let ss = mk("Foo".to_owned(), "id".to_owned());
        assert_same(ss, ss.selection_set_for_type("Foo".to_owned()));
    }
}

pub struct ExecutionSelectionSetTest_IsEmpty {

}

impl ExecutionSelectionSetTest_IsEmpty {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn follows_runtime_directives(&self) {
        let selections = mk("Foo".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 2107"), map_of(todo!("translate BinaryExpression at Kotlin line 2108")));
        assert!(selections.is_empty());
    }

    pub fn follows_runtime_directives_inside_inline_fragments(&self) {
        let selections = mk("Node".to_owned(), format!("... on Node { __typename @skip(if: \{}) }", skip_field), map_of(todo!("translate BinaryExpression at Kotlin line 2119")));
        assert!(selections.is_empty());
    }

    pub fn follows_runtime_directives_inside_fragment_definitions(&self) {
        let selections = mk("Node".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 2129").trim_indent(), map_of(todo!("translate BinaryExpression at Kotlin line 2133")));
        assert!(selections.is_empty());
    }
}

pub struct ExecutionSelectionSetTest_IsTransitivelyEmpty {

}

impl ExecutionSelectionSetTest_IsTransitivelyEmpty {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn follows_nested_runtime_directives(&self) {
        let selections = todo!("translate StringTemplateExpression at Kotlin line 2144");
        assert_false(mk("Foo".to_owned(), selections, map_of(todo!("translate BinaryExpression at Kotlin line 2146"))).is_transitively_empty());
        assert!(mk("Foo".to_owned(), selections, map_of(todo!("translate BinaryExpression at Kotlin line 2147"))).is_transitively_empty());
    }

    pub fn follows_runtime_directives_on_nested_inline_fragments(&self) {
        let selections = todo!("translate StringTemplateExpression at Kotlin line 2152");
        assert_false(mk("Foo".to_owned(), selections, map_of(todo!("translate BinaryExpression at Kotlin line 2154"))).is_transitively_empty());
        assert!(mk("Foo".to_owned(), selections, map_of(todo!("translate BinaryExpression at Kotlin line 2155"))).is_transitively_empty());
    }

    pub fn follows_runtime_directives_on_nested_fragment_spreads(&self) {
        let selections = todo!("translate StringTemplateExpression at Kotlin line 2160").trim_indent();
        assert_false(mk("Foo".to_owned(), selections, map_of(todo!("translate BinaryExpression at Kotlin line 2167"))).is_transitively_empty());
        assert!(mk("Foo".to_owned(), selections, map_of(todo!("translate BinaryExpression at Kotlin line 2168"))).is_transitively_empty());
    }

    pub fn follows_runtime_directives_inside_nested_fragment_definitions(&self) {
        let selections = todo!("translate StringTemplateExpression at Kotlin line 2173").trim_indent();
        assert_false(mk("Foo".to_owned(), selections, map_of(todo!("translate BinaryExpression at Kotlin line 2178"))).is_transitively_empty());
        assert!(mk("Foo".to_owned(), selections, map_of(todo!("translate BinaryExpression at Kotlin line 2179"))).is_transitively_empty());
    }

    pub fn follows_runtime_directives_through_widening_and_narrowing_fragments(&self) {
        let selections = todo!("translate StringTemplateExpression at Kotlin line 2184").trim_indent();
        assert_false(mk("Foo".to_owned(), selections, map_of(todo!("translate BinaryExpression at Kotlin line 2192"))).is_transitively_empty());
        assert!(mk("Foo".to_owned(), selections, map_of(todo!("translate BinaryExpression at Kotlin line 2193"))).is_transitively_empty());
    }

    pub fn handles_composite_introspection_fields(&self) {
        assert_false(mk("Query".to_owned(), "__type(name: \"Foo\") { __typename }".to_owned()).is_transitively_empty());
        assert!(mk("Query".to_owned(), "__type(name: \"Foo\") { __typename @skip(if: true) }".to_owned()).is_transitively_empty());
    }

    pub fn handles_non_null_wrapped_composite_fields(&self) {
        let selections = mk("Node".to_owned(), "... on Container { struct { int @skip(if: true) } }".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 2207").trim_indent());
        assert!(selections.is_transitively_empty());
        assert!(selections.selection_set_for_type("Container".to_owned()).is_transitively_empty());
    }
}

pub struct ExecutionSelectionSetTest_FieldDirectivesOfSelection {

}

impl ExecutionSelectionSetTest_FieldDirectivesOfSelection {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn detects_directive_and_coerces_arguments(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 2222").trim_indent();
        let ss = mk("Query".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 2228"), sdl, map_of(todo!("translate BinaryExpression at Kotlin line 2230")));
        let directives = todo!("translate PostfixExpression at Kotlin line 2233");
        assert!(directives.has_directive("testDirective".to_owned()));
        assert!(directives.todo!("translate CallExpression at Kotlin line 2237"));
        assert_false(directives.has_directive("missingDirective".to_owned()));
    }
}

pub struct ExecutionSelectionSetTest_FakeDispatcherRegistry {
    field_boundaries: HashSet<Coordinate>,
    node_boundaries: HashSet<String>,
    field_dispatcher: Inferred,
    node_dispatcher: Inferred,
}

impl ExecutionSelectionSetTest_FakeDispatcherRegistry {
    pub fn new(field_boundaries: HashSet<Coordinate>, node_boundaries: HashSet<String>) -> Self {
        Self { field_boundaries, node_boundaries, field_dispatcher: mockk(), node_dispatcher: mockk() }
    }

    pub fn get_field_resolver_dispatcher(&self, type_name: String, field_name: String) -> Option<FieldResolverDispatcher> { self.field_dispatcher.todo!("translate CallExpression at Kotlin line 2294") }

    pub fn get_node_resolver_dispatcher(&self, type_name: String) -> Option<NodeResolverDispatcher> { self.node_dispatcher.todo!("translate CallExpression at Kotlin line 2296") }
}
