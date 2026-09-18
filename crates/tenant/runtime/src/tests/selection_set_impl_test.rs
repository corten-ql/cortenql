// Draft only. Source core/tenant/runtime/src/test/kotlin/viaduct/tenant/runtime/select/SelectionSetImplTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::internal_selection_set::internal_type;
use vd_tenant_api::type_::Type;
use vd_tenant_api::field_coordinate::FieldCoordinate;
use vd_tenant_api::selection_set::SelectionSet;
use vd_tenant_api::composite_output::CompositeOutput;
use vd_shared_apiannotations::experimental_api::ExperimentalApi;
use vd_engine_api::engine_selection_set::EngineSelectionSet;
use vd_engine_api::tests::mocks::create_engine_selection_set;
use vd_engine_api::selections_parser::SelectionsParser;
use crate::tests::execution_context_test_schema::ExecutionContextTestSchema;

// Kotlin line 29
pub struct SelectionSetImplTest {

}

impl SelectionSetImplTest {
    pub fn new() -> Self {
        Self {  }
    }

    fn mk<T>(&self, type_: Type<T>, selections: String, variables: HashMap<String, Option<KotlinAny>>) -> SelectionSetImpl<T> { SelectionSetImpl::new(type_, create_engine_selection_set(SelectionsParser::parse(type_.name, selections), ExecutionContextTestSchema::schema, variables)) }

    pub fn inspection_resolves_directive_variables_for_aliased_selections(&self) {
        let selections = mk(Foo::reflection, format!("alias: id @skip(if: \{}), fooSelf { id }", skip), map_of(todo!("translate BinaryExpression at Kotlin line 50")));
        assert_false(selections.contains(Foo::fields::id));
        assert!(selections.contains(Foo::fields::foo_self));
        assert_eq!(set_of(FieldCoordinate::new("Foo".to_owned(), "fooSelf".to_owned())), selections.selected_field_coordinates());
        assert!(selections.selection_set_for(Foo::fields::foo_self).contains(Foo::fields::id));
    }

    pub fn selected_field_coordinates_returns_unique_own_fields_independent_of_aliases_and_order(&self) {
        let fields = mk(Foo::reflection, "fooSelf { id }, id, alias: id".to_owned()).selected_field_coordinates();
        assert_eq!(2, fields.len());
        assert!(fields.contains(FieldCoordinate::new("Foo".to_owned(), "id".to_owned())));
        assert!(fields.contains(FieldCoordinate::new("Foo".to_owned(), "fooSelf".to_owned())));
    }

    pub fn selected_field_coordinates_preserves_interface_implementation_coordinates(&self) {
        let fields = mk(Node::reflection, "id, ... on Foo { fooSelf { id } }".to_owned()).selected_field_coordinates();
        assert_eq!(2, fields.len());
        assert!(fields.contains(FieldCoordinate::new("Node".to_owned(), "id".to_owned())));
        assert!(fields.contains(FieldCoordinate::new("Foo".to_owned(), "fooSelf".to_owned())));
    }

    pub fn selected_field_coordinates_excludes_fields_removed_by_directives(&self) {
        let fields = mk(Node::reflection, "id @skip(if: true), nodeSelf".to_owned()).selected_field_coordinates();
        assert_eq!(1, fields.len());
        assert!(fields.contains(FieldCoordinate::new("Node".to_owned(), "nodeSelf".to_owned())));
    }

    pub fn equality_compares_pure_selection_structure(&self) {
        let first = mk(Node::reflection, "id, nodeSelf { id }".to_owned());
        let equivalent = mk(Node::reflection, "nodeSelf { id }, alias: id, id".to_owned());
        let different_nested_selection = mk(Node::reflection, "id, nodeSelf { nodeSelf { id } }".to_owned());
        let requested_foo = mk(Node::reflection, "id, ... on Foo { id @skip(if: true) }".to_owned());
        let requested_bar = mk(Node::reflection, "id, ... on Bar { id @skip(if: true) }".to_owned());
        assert_eq!(first, equivalent);
        assert_eq!(first.hash_code(), equivalent.hash_code());
        assert_not_equals(first, different_nested_selection);
        assert_not_equals(requested_foo, requested_bar);
    }

    pub fn equality_builds_and_caches_pure_structure_for_equality_and_hashing(&self) {
        let first_engine_selection_set = mockk();
        let second_engine_selection_set = mockk();
        vec![first_engine_selection_set, second_engine_selection_set].todo!("translate CallExpression at Kotlin line 103");
        let first = SelectionSetImpl::new(Foo::reflection, first_engine_selection_set);
        let second = SelectionSetImpl::new(Foo::reflection, second_engine_selection_set);
        assert_not_equals(first_engine_selection_set, second_engine_selection_set);
        assert_eq!(first.hash_code(), second.hash_code());
        assert_eq!(first, second);
        assert_eq!(first, second);
        todo!("translate CallExpression at Kotlin line 117");
    }

    pub fn contains_field_object_own_fields(&self) {
        let ss = mk(Foo::reflection, "id".to_owned());
        assert!(ss.contains(Foo::fields::id));
        assert_false(ss.contains(Foo::fields::foo_self));
    }

    pub fn contains_field_interface_own_fields(&self) {
        let ss = mk(Node::reflection, "id".to_owned());
        assert!(ss.contains(Node::fields::id));
        assert_false(ss.contains(Node::fields::node_self));
    }

    pub fn contains_field_interface_impl_fields(&self) {
        let ss = mk(Node::reflection, "id, ... on Foo { nodeSelf }".to_owned());
        assert!(ss.contains(Node::fields::id));
        assert_false(ss.contains(Node::fields::node_self));
        assert!(ss.contains(Foo::fields::id));
        assert!(ss.contains(Foo::fields::node_self));
    }

    pub fn requests_type_object(&self) {
        let mut ss: SelectionSetImpl<Foo> = mk(Foo::reflection, "__typename @skip(if:true)".to_owned());
        assert!(ss.requests_type(Foo::reflection));
        ss = mk(Foo::reflection, "__typename".to_owned());
        assert!(ss.requests_type(Foo::reflection));
        ss = mk(Foo::reflection, "... { id }".to_owned());
        assert!(ss.requests_type(Foo::reflection));
        ss = mk(Foo::reflection, "... on Foo { id }".to_owned());
        assert!(ss.requests_type(Foo::reflection));
        ss = mk(Foo::reflection, "... on Node { id }".to_owned());
        assert!(ss.requests_type(Foo::reflection));
        ss = mk(Foo::reflection, "... on Foo @skip(if:true) { id }".to_owned());
        assert!(ss.requests_type(Foo::reflection));
        ss = mk(Foo::reflection, "... on Foo { id @skip(if:true) }".to_owned());
        assert!(ss.requests_type(Foo::reflection));
        ss = mk(Foo::reflection, todo!("translate StringTemplateExpression at Kotlin line 190").trim_indent());
        assert!(ss.requests_type(Foo::reflection));
    }

    pub fn requests_type_union(&self) {
        let mut ss: SelectionSetImpl<FooOrBar> = mk(FooOrBar::reflection, "__typename @skip(if:true)".to_owned());
        assert!(ss.requests_type(FooOrBar::reflection));
        assert_false(ss.requests_type(Foo::reflection));
        assert_false(ss.requests_type(Bar::reflection));
        ss = mk(FooOrBar::reflection, "... on Foo { id }".to_owned());
        assert!(ss.requests_type(FooOrBar::reflection));
        assert!(ss.requests_type(Foo::reflection));
        assert_false(ss.requests_type(Bar::reflection));
        ss = mk(FooOrBar::reflection, "__typename, ... on Foo { __typename }".to_owned());
        assert!(ss.requests_type(FooOrBar::reflection));
        assert!(ss.requests_type(Foo::reflection));
        assert_false(ss.requests_type(Bar::reflection));
        ss = mk(FooOrBar::reflection, todo!("translate StringTemplateExpression at Kotlin line 223").trim_indent());
        assert!(ss.requests_type(Foo::reflection));
    }

    pub fn requests_type_interface(&self) {
        let mut ss: SelectionSetImpl<Node> = mk(Node::reflection, "__typename @skip(if:true)".to_owned());
        assert!(ss.requests_type(Node::reflection));
        assert_false(ss.requests_type(Foo::reflection));
        ss = mk(Node::reflection, "... on Foo { __typename }".to_owned());
        assert!(ss.requests_type(Node::reflection));
        assert!(ss.requests_type(Foo::reflection));
        ss = mk(Node::reflection, "id".to_owned());
        assert!(ss.requests_type(Node::reflection));
        assert_false(ss.requests_type(Foo::reflection));
        ss = mk(Node::reflection, todo!("translate StringTemplateExpression at Kotlin line 253").trim_indent());
        assert!(ss.requests_type(Foo::reflection));
    }

    pub fn selection_set_for_field_object(&self) {
        let mut ss: SelectionSetImpl<Foo> = mk(Foo::reflection, "__typename @skip(if:true)".to_owned());
        assert!(ss.selection_set_for(Foo::fields::foo_self).engine_selections().is_transitively_empty());
        ss = mk(Foo::reflection, "fooSelf { id }".to_owned());
        assert!(ss.selection_set_for(Foo::fields::foo_self).contains(Foo::fields::id));
    }

    pub fn selection_set_for_field_interface(&self) {
        let mut ss: SelectionSetImpl<Node> = mk(Node::reflection, "__typename @skip(if:true)".to_owned());
        assert!(ss.selection_set_for(Node::fields::node_self).engine_selections().is_transitively_empty());
        ss = mk(Node::reflection, "nodeSelf { id }".to_owned());
        assert!(ss.selection_set_for(Node::fields::node_self).contains(Node::fields::id));
        ss = mk(Node::reflection, "... on Foo { nodeSelf { id } }".to_owned());
        assert!(ss.selection_set_for(Foo::fields::node_self).contains(Node::fields::id));
        assert!(ss.selection_set_for(Node::fields::node_self).engine_selections().is_transitively_empty());
        ss = mk(Node::reflection, "nodeSelf { nodeSelf { id } } ... on Foo { nodeSelf { id } }".to_owned());
        ss.selection_set_for(Foo::fields::node_self).todo!("translate CallExpression at Kotlin line 289");
        ss.selection_set_for(Node::fields::node_self).todo!("translate CallExpression at Kotlin line 293");
    }

    pub fn selection_set_for_field_merges_repeated_aliased_subtype_fields(&self) {
        let ss = mk(Node::reflection, "... on Foo { first: fooSelf { id } } ... on Foo { second: fooSelf { __typename } }".to_owned());
        let child = ss.selection_set_for(Foo::fields::foo_self);
        assert_eq!(set_of(FieldCoordinate::new("Foo".to_owned(), "id".to_owned()), FieldCoordinate::new("Foo".to_owned(), "__typename".to_owned())), child.selected_field_coordinates());
        assert!(child.selection_set_for(Foo::fields::foo_self).selection_set_for(Foo::fields::foo_self).engine_selections().is_transitively_empty());
    }

    pub fn selection_set_for_field_union(&self) {
        let mut ss: SelectionSetImpl<FooOrBar> = mk(FooOrBar::reflection, "__typename @skip(if:true)".to_owned());
        assert!(ss.selection_set_for(Foo::fields::foo_self).engine_selections().is_transitively_empty());
        ss = mk(FooOrBar::reflection, "... on Foo { fooSelf { id @skip(if:true) } }".to_owned());
        assert!(ss.selection_set_for(Foo::fields::foo_self).engine_selections().is_transitively_empty());
        ss = mk(FooOrBar::reflection, "... on Foo { fooSelf { id } }".to_owned());
        assert!(ss.selection_set_for(Foo::fields::foo_self).contains(Foo::fields::id));
    }

    pub fn engine_selections_retain_transitive_emptiness_semantics(&self) {
        assert!(mk(Node::reflection, "__typename @skip(if:true)".to_owned()).engine_selections().is_transitively_empty());
        assert!(mk(Node::reflection, "... @skip(if:true) { id }".to_owned()).engine_selections().is_transitively_empty());
        assert!(mk(Node::reflection, "... { id @skip(if:true) }".to_owned()).engine_selections().is_transitively_empty());
        assert!(mk(Node::reflection, todo!("translate StringTemplateExpression at Kotlin line 342")).engine_selections().is_transitively_empty());
        assert_false(mk(Node::reflection, "__typename".to_owned()).engine_selections().is_transitively_empty());
        assert_false(mk(Node::reflection, "... { id }".to_owned()).engine_selections().is_transitively_empty());
        assert_false(mk(Node::reflection, "... { id }".to_owned()).engine_selections().is_transitively_empty());
        assert_false(mk(Node::reflection, todo!("translate StringTemplateExpression at Kotlin line 362")).engine_selections().is_transitively_empty());
    }

    fn engine_selections(&self) -> Inferred { (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 370")).engine_selection_set }

    pub fn internal_type_metadata_follows_field_navigation(&self) {
        mk(Node::reflection, "__typename".to_owned()).todo!("translate CallExpression at Kotlin line 374");
    }
}
