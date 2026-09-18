// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/select/ProjectedEngineSelectionSetTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_selection_set::EngineSelection;
use vd_engine_api::tests::mocks::MockSchema;
use vd_engine_api::selections_parser::SelectionsParser;

// Kotlin line 13
pub struct ProjectedEngineSelectionSetTest {
    default_sdl: String,
}

impl ProjectedEngineSelectionSetTest {
    pub fn new() -> Self {
        Self { default_sdl: todo!("translate StringTemplateExpression at Kotlin line 15") }
    }

    fn mk(&self, typename: String, selections: String, sdl: String, vars: HashMap<String, Option<KotlinAny>>) -> EngineSelectionSetImpl { MockSchema::mk(sdl)::todo!("translate CallExpression at Kotlin line 40") }

    pub fn projected_engine_selection_set_contains_field(&self) {
        let projected = mk("Node".to_owned(), "id ... on Foo { int bar }".to_owned()).selection_set_for_type("Foo".to_owned());
        assert!(projected.contains_field("Foo".to_owned(), "id".to_owned()));
        assert!(projected.contains_field("Foo".to_owned(), "int".to_owned()));
        assert!(projected.contains_field("Foo".to_owned(), "bar".to_owned()));
        assert_false(projected.contains_field("Foo".to_owned(), "foo".to_owned()));
        assert!(projected.contains_field("Node".to_owned(), "id".to_owned()));
    }

    pub fn projected_engine_selection_set_contains_selection(&self) {
        let projected = mk("Node".to_owned(), "id aliased:id ... on Foo { int }".to_owned()).selection_set_for_type("Foo".to_owned());
        assert!(projected.contains_selection("Foo".to_owned(), "id".to_owned()));
        assert!(projected.contains_selection("Foo".to_owned(), "aliased".to_owned()));
        assert!(projected.contains_selection("Foo".to_owned(), "int".to_owned()));
        assert_false(projected.contains_selection("Foo".to_owned(), "bar".to_owned()));
        assert_false(projected.contains_selection("Foo".to_owned(), "aliased2".to_owned()));
    }

    pub fn projected_engine_selection_set_resolve_selection(&self) {
        let projected = mk("Node".to_owned(), "id aliased:id ... on Foo { int }".to_owned()).selection_set_for_type("Foo".to_owned());
        assert_eq!(EngineSelection::new("Node".to_owned(), "id".to_owned(), "id".to_owned()), projected.resolve_selection("Foo".to_owned(), "id".to_owned()));
        assert_eq!(EngineSelection::new("Node".to_owned(), "id".to_owned(), "aliased".to_owned()), projected.resolve_selection("Foo".to_owned(), "aliased".to_owned()));
        assert_eq!(EngineSelection::new("Foo".to_owned(), "int".to_owned(), "int".to_owned()), projected.resolve_selection("Foo".to_owned(), "int".to_owned()));
        todo!("translate CallExpression at Kotlin line 85");
    }

    pub fn projected_engine_selection_set_field_directives_of_selection(&self) {
        let sdl = self.default_sdl + "\ndirective @testDirective(flag: Boolean!) on FIELD".to_owned();
        let projected = mk("Node".to_owned(), "... on Foo { aliased: int @testDirective(flag: true) }".to_owned(), sdl).selection_set_for_type("Foo".to_owned());
        let directives = todo!("translate PostfixExpression at Kotlin line 99");
        assert!(directives.todo!("translate CallExpression at Kotlin line 101"));
        assert_false(directives.has_directive("missingDirective".to_owned()));
    }

    pub fn projected_engine_selection_set_selections(&self) {
        let projected = mk("Node".to_owned(), "id ... on Foo { int }".to_owned()).selection_set_for_type("Foo".to_owned());
        let selected_fields = projected.selections().todo!("translate CallExpression at Kotlin line 108").to_set();
        assert_eq!(set_of("id".to_owned(), "int".to_owned()), selected_fields);
    }

    pub fn projected_engine_selection_set_is_empty(&self) {
        let projected = mk("Node".to_owned(), "__typename @skip(if:true)".to_owned()).selection_set_for_type("Foo".to_owned());
        assert!(projected.is_empty());
    }

    pub fn projected_engine_selection_set_traversable_selections(&self) {
        let projected = mk("Node".to_owned(), "id ... on Foo { foo { int } }".to_owned()).selection_set_for_type("Foo".to_owned());
        let traversable = projected.traversable_selections();
        assert_eq!(vec![EngineSelection::new("Foo".to_owned(), "foo".to_owned(), "foo".to_owned())], traversable);
    }

    pub fn projected_engine_selection_set_does_not_return_selections_for_foreign_type_conditions(&self) {
        let projected = mk("FooOrStruct".to_owned(), "__typename ... on Foo { id } ... on Struct { int }".to_owned()).selection_set_for_type("Foo".to_owned());
        assert_false(projected.contains_field("Struct".to_owned(), "int".to_owned()));
        assert_false(projected.contains_selection("Struct".to_owned(), "int".to_owned()));
    }

    pub fn projected_engine_selection_set_duplicate_result_keys_from_overlapping_fragments(&self) {
        let projected = mk("Node".to_owned(), "id ... on Foo { id }".to_owned()).selection_set_for_type("Foo".to_owned());
        assert!(projected.contains_selection("Foo".to_owned(), "id".to_owned()));
        assert_eq!(EngineSelection::new("Node".to_owned(), "id".to_owned(), "id".to_owned()), projected.resolve_selection("Foo".to_owned(), "id".to_owned()));
    }

    pub fn projected_engine_selection_set_consistency_with_engine_selection_set_impl(&self) {
        let impl_ = mk("Node".to_owned(), "id ... on Foo { int bar }".to_owned());
        let projected = impl_.selection_set_for_type("Foo".to_owned());
        todo!("translate ForExpression at Kotlin line 146");
        todo!("translate ForExpression at Kotlin line 153");
    }

    pub fn projected_engine_selection_set_resolve_selection_for_duplicate_result_keys_matches_engine_selection_set_impl(&self) {
        let impl_ = mk("Node".to_owned(), "id ... on Foo { id }".to_owned());
        let projected = impl_.selection_set_for_type("Foo".to_owned());
        assert!(todo!("translate IsExpression at Kotlin line 166"));
        assert_eq!(impl_.resolve_selection("Foo".to_owned(), "id".to_owned()), projected.resolve_selection("Foo".to_owned(), "id".to_owned()));
    }

    pub fn projected_engine_selection_set_equality_is_symmetric_with_source_impl(&self) {
        let projected = mk("Node".to_owned(), "id ... on Foo { int }".to_owned()).selection_set_for_type("Foo".to_owned());
        assert!(todo!("translate IsExpression at Kotlin line 174"));
        let projected_impl = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 176");
        let source_impl = projected_impl.source_impl;
        assert_eq!(source_impl, projected_impl);
        assert_eq!(projected_impl, source_impl);
        assert_eq!(source_impl.hash_code(), projected.hash_code());
    }

    pub fn projected_engine_selection_set_equivalent_projections_compare_equal(&self) {
        let impl_ = mk("Node".to_owned(), "id ... on Foo { int }".to_owned());
        let projected1 = impl_.selection_set_for_type("Foo".to_owned());
        let projected2 = impl_.selection_set_for_type("Foo".to_owned());
        assert!(todo!("translate IsExpression at Kotlin line 189"));
        assert!(todo!("translate IsExpression at Kotlin line 190"));
        assert_eq!(projected1, projected2);
        assert_eq!(projected1.hash_code(), projected2.hash_code());
    }

    pub fn projected_engine_selection_set_different_concrete_projections_from_same_abstract_source_are_not_equal(&self) {
        let impl_ = mk("Node".to_owned(), "id ... on Foo { int }".to_owned());
        let projected_foo = impl_.selection_set_for_type("Foo".to_owned());
        let projected_baz = impl_.selection_set_for_type("Baz".to_owned());
        assert!(todo!("translate IsExpression at Kotlin line 201"));
        assert!(todo!("translate IsExpression at Kotlin line 202"));
        let projected_foo_impl = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 204");
        let projected_baz_impl = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 205");
        assert_not_equals(projected_foo_impl, projected_baz_impl);
        assert_not_equals(projected_foo_impl, impl_);
        assert_not_equals(projected_baz_impl, impl_);
        assert_not_equals(projected_foo_impl.source_impl, projected_baz_impl.source_impl);
        assert_not_equals(projected_foo_impl, projected_baz_impl.source_impl);
        assert_not_equals(projected_baz_impl, projected_foo_impl.source_impl);
    }

    pub fn projected_engine_selection_set_resolve_selection_falls_back_to_source_impl_for_non_concrete_type(&self) {
        let projected = mk("Node".to_owned(), "id ... on Foo { int }".to_owned()).selection_set_for_type("Foo".to_owned());
        assert!(todo!("translate IsExpression at Kotlin line 218"));
        assert_eq!(EngineSelection::new("Node".to_owned(), "id".to_owned(), "id".to_owned()), projected.resolve_selection("Node".to_owned(), "id".to_owned()));
    }

    pub fn projected_engine_selection_set_field_directives_of_selection_falls_back_to_source_impl_for_non_concrete_type(&self) {
        let sdl = self.default_sdl + "\ndirective @testDirective on FIELD".to_owned();
        let projected = mk("Node".to_owned(), "id @testDirective ... on Foo { int }".to_owned(), sdl).selection_set_for_type("Foo".to_owned());
        assert!(todo!("translate IsExpression at Kotlin line 228"));
        let directives = todo!("translate PostfixExpression at Kotlin line 230");
        assert!(directives.has_directive("testDirective".to_owned()));
        assert_false(directives.has_directive("missingDirective".to_owned()));
    }

    pub fn projected_engine_selection_set_selection_set_for_type_throws_for_unknown_type(&self) {
        let projected = mk("Node".to_owned(), "id".to_owned()).selection_set_for_type("Foo".to_owned());
        assert!(todo!("translate IsExpression at Kotlin line 239"));
        todo!("translate CallExpression at Kotlin line 241");
    }

    pub fn projected_engine_selection_set_selection_set_for_type_throws_for_non_composite_type(&self) {
        let projected = mk("Node".to_owned(), "id".to_owned()).selection_set_for_type("Foo".to_owned());
        assert!(todo!("translate IsExpression at Kotlin line 249"));
        todo!("translate CallExpression at Kotlin line 251");
    }

    pub fn projected_engine_selection_set_selection_set_for_field_delegates_correctly(&self) {
        let projected = mk("Node".to_owned(), "... on Foo { foo { int } }".to_owned()).selection_set_for_type("Foo".to_owned());
        assert!(todo!("translate IsExpression at Kotlin line 259"));
        let sub_ss = projected.selection_set_for_field("Foo".to_owned(), "foo".to_owned());
        assert!(sub_ss.contains_field("Foo".to_owned(), "int".to_owned()));
        assert_false(sub_ss.contains_field("Foo".to_owned(), "id".to_owned()));
    }

    pub fn projected_engine_selection_set_field_merging(&self) {
        let projected = mk("Node".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 274").trim_indent()).selection_set_for_type("Foo".to_owned());
        let struct_ = projected.selection_set_for_field("Foo".to_owned(), "struct".to_owned());
        assert!(struct_.contains_field("Struct".to_owned(), "__typename".to_owned()));
        assert!(struct_.contains_field("Struct".to_owned(), "int".to_owned()));
    }

    pub fn projected_engine_selection_set_selection_set_for_selection_delegates_for_field_name_and_alias(&self) {
        let projected = mk("Node".to_owned(), "... on Foo { a:foo { int } foo { id } }".to_owned()).selection_set_for_type("Foo".to_owned());
        assert!(todo!("translate IsExpression at Kotlin line 289"));
        let alias_sub_ss = projected.selection_set_for_selection("Foo".to_owned(), "a".to_owned());
        assert!(alias_sub_ss.contains_field("Foo".to_owned(), "int".to_owned()));
        assert_false(alias_sub_ss.contains_field("Foo".to_owned(), "id".to_owned()));
        let field_sub_ss = projected.selection_set_for_selection("Foo".to_owned(), "foo".to_owned());
        assert!(field_sub_ss.contains_field("Foo".to_owned(), "id".to_owned()));
        assert_false(field_sub_ss.contains_field("Foo".to_owned(), "int".to_owned()));
    }

    pub fn projected_engine_selection_set_arguments_of_selection_delegates_correctly(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 302").trim_indent();
        let projected = mk("Node".to_owned(), "... on Widget { total(limit: 10) }".to_owned(), sdl).selection_set_for_type("Widget".to_owned());
        assert!(todo!("translate IsExpression at Kotlin line 307"));
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 309")), projected.arguments_of_selection("Widget".to_owned(), "total".to_owned()));
    }

    pub fn projected_engine_selection_set_requests_type_delegates_correctly(&self) {
        let impl_ = mk("Node".to_owned(), "id ... on Foo { int }".to_owned());
        let projected = impl_.selection_set_for_type("Foo".to_owned());
        assert!(todo!("translate IsExpression at Kotlin line 316"));
        assert_eq!(impl_.requests_type("Foo".to_owned()), projected.requests_type("Foo".to_owned()));
        assert_eq!(impl_.requests_type("Node".to_owned()), projected.requests_type("Node".to_owned()));
        assert_eq!(impl_.requests_type("Baz".to_owned()), projected.requests_type("Baz".to_owned()));
    }

    pub fn projected_engine_selection_set_expanded_consistency_for_resolve_selection_selections_and_traversable_selections(&self) {
        let impl_ = mk("Node".to_owned(), "id ... on Foo { int bar foo { int } struct { int } }".to_owned());
        let projected = impl_.selection_set_for_type("Foo".to_owned());
        assert!(todo!("translate IsExpression at Kotlin line 327"));
        let source_impl = (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 328")).source_impl;
        todo!("translate ForExpression at Kotlin line 331");
        assert_eq!(source_impl.selections().to_set(), projected.selections().to_set(), "selections() mismatch".to_owned());
        assert_eq!(source_impl.traversable_selections().to_set(), projected.traversable_selections().to_set(), "traversableSelections() mismatch".to_owned());
    }

    pub fn projected_engine_selection_set_is_transitively_empty_returns_false_with_non_empty_subselections(&self) {
        let projected = mk("Node".to_owned(), "... on Foo { foo { int } }".to_owned()).selection_set_for_type("Foo".to_owned());
        assert!(todo!("translate IsExpression at Kotlin line 357"));
        assert_false(projected.is_transitively_empty());
    }

    pub fn projected_engine_selection_set_add_variables_preserves_projection(&self) {
        let projected = mk("Node".to_owned(), "... on Foo { id int }".to_owned()).selection_set_for_type("Foo".to_owned());
        assert!(todo!("translate IsExpression at Kotlin line 367"));
        let with_vars = projected.add_variables(map_of(todo!("translate BinaryExpression at Kotlin line 369")));
        assert!(todo!("translate IsExpression at Kotlin line 372"));
        assert!(with_vars.contains_selection("Foo".to_owned(), "id".to_owned()));
        assert!(with_vars.contains_field("Foo".to_owned(), "int".to_owned()));
        assert_false(with_vars.contains_selection("Foo".to_owned(), "nonexistent".to_owned()));
    }

    pub fn projected_engine_selection_set_add_variables_updates_projection(&self) {
        let mut projected = mk("Node".to_owned(), format!("... on Foo { id @skip(if:\{}) int }", var)).selection_set_for_type("Foo".to_owned());
        assert!(todo!("translate IsExpression at Kotlin line 387"));
        let mut with_vars = projected.add_variables(map_of(todo!("translate BinaryExpression at Kotlin line 389")));
        assert!(todo!("translate IsExpression at Kotlin line 392"));
        assert_false(with_vars.contains_selection("Foo".to_owned(), "id".to_owned()));
        assert!(with_vars.contains_field("Foo".to_owned(), "int".to_owned()));
    }
}
