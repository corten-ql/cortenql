// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/select/CoversTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_selection_set::EngineSelectionSet;
use vd_engine_api::tests::mocks::MockSchema;
use vd_engine_api::selections_parser::SelectionsParser;

// Kotlin line 10
pub struct CoversTest {

}

impl CoversTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn covered_nested_subset(&self) {
        let selection_set = selection_sets(todo!("translate StringTemplateExpression at Kotlin line 14").trim_indent());
        assert_covers(selection_set("Test".to_owned(), "foo { a b } bar".to_owned()), selection_set("Test".to_owned(), "foo { a }".to_owned()));
    }

    pub fn uncovered_nested_strict_subset(&self) {
        let selection_set = selection_sets(todo!("translate StringTemplateExpression at Kotlin line 32").trim_indent());
        assert_does_not_cover(selection_set("Test".to_owned(), "foo { a }".to_owned()), selection_set("Test".to_owned(), "foo { a b }".to_owned()));
    }

    pub fn covered_deeply_nested_subset(&self) {
        let selection_set = selection_sets(todo!("translate StringTemplateExpression at Kotlin line 47").trim_indent());
        assert_covers(selection_set("Test".to_owned(), "a { b { c { x y } } }".to_owned()), selection_set("Test".to_owned(), "a { b { c { x } } }".to_owned()));
    }

    pub fn uncovered_deeply_nested_missing_field(&self) {
        let selection_set = selection_sets(todo!("translate StringTemplateExpression at Kotlin line 64").trim_indent());
        assert_does_not_cover(selection_set("Test".to_owned(), "a { b { c { x y } } }".to_owned()), selection_set("Test".to_owned(), "a { b { c { z } } }".to_owned()));
    }

    pub fn uncovered_nested_disjoint_set(&self) {
        let selection_set = selection_sets(todo!("translate StringTemplateExpression at Kotlin line 81").trim_indent());
        assert_does_not_cover(selection_set("Test".to_owned(), "foo { a }".to_owned()), selection_set("Test".to_owned(), "foo { b }".to_owned()));
    }

    pub fn covered_inline_fragment_spreads(&self) {
        let selection_set = selection_sets(todo!("translate StringTemplateExpression at Kotlin line 96").trim_indent());
        assert_covers(selection_set("Test".to_owned(), "... on HasFooA { foo { a } } ... on HasFooB { foo { b } }".to_owned()), selection_set("Test".to_owned(), "foo { a b }".to_owned()));
    }

    pub fn uncovered_different_arguments(&self) {
        let selection_set = selection_sets(todo!("translate StringTemplateExpression at Kotlin line 113").trim_indent());
        assert_does_not_cover(selection_set("Test".to_owned(), "fooWithFactor(factor: 1) { a }".to_owned()), selection_set("Test".to_owned(), "fooWithFactor(factor: 2) { a }".to_owned()));
    }

    pub fn covered_projected_argument_defaults(&self) {
        let selection_set = selection_sets(todo!("translate StringTemplateExpression at Kotlin line 128").trim_indent());
        assert_covers(selection_set("HasFoo".to_owned(), "foo { a }".to_owned()), selection_set("Test".to_owned(), "foo(factor: 2) { a }".to_owned()));
    }

    pub fn covered_projected_covariant_field_type(&self) {
        let selection_set = selection_sets(todo!("translate StringTemplateExpression at Kotlin line 144").trim_indent());
        assert_covers(selection_set("ParentImpl".to_owned(), "child { value }".to_owned()), selection_set("Parent".to_owned(), "child { value }".to_owned()));
    }

    pub fn uncovered_different_response_keys(&self) {
        let selection_set = selection_sets(todo!("translate StringTemplateExpression at Kotlin line 161").trim_indent());
        assert_does_not_cover(selection_set("Test".to_owned(), "aliased: foo { a }".to_owned()), selection_set("Test".to_owned(), "foo { a }".to_owned()));
    }

    pub fn covered_projected(&self) {
        let selection_set = selection_sets(todo!("translate StringTemplateExpression at Kotlin line 176").trim_indent());
        let projected = selection_set("Entity".to_owned(), "id ... on Test { foo { a } }".to_owned()).selection_set_for_type("Test".to_owned());
        assert_covers(projected, selection_set("Test".to_owned(), "foo { a }".to_owned()));
    }

    pub fn directives_are_evaluated_before_comparison(&self) {
        let selection_set = selection_sets(todo!("translate StringTemplateExpression at Kotlin line 191").trim_indent());
        assert_covers(selection_set("Test".to_owned(), "foo { a }".to_owned()), selection_set("Test".to_owned(), "foo { a b @skip(if: true) }".to_owned()));
    }

    pub fn covered_named_fragment_spreads(&self) {
        let selection_set = selection_sets(todo!("translate StringTemplateExpression at Kotlin line 206").trim_indent());
        assert_covers(selection_set("Test".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 215").trim_indent()), selection_set("Test".to_owned(), "foo { a }".to_owned()));
    }

    pub fn covered_sibling_interface_fragment_applies_to_implementing_concrete_type(&self) {
        let selection_set = selection_sets(todo!("translate StringTemplateExpression at Kotlin line 227").trim_indent());
        assert_covers(selection_set("Entity".to_owned(), "... on HasFoo { foo { a } }".to_owned()), selection_set("Test".to_owned(), "foo { a }".to_owned()));
    }

    pub fn covered_concrete_fragment_applies_after_narrowing_interface_selection_set(&self) {
        let selection_set = selection_sets(todo!("translate StringTemplateExpression at Kotlin line 244").trim_indent());
        assert_covers(selection_set("Entity".to_owned(), "... on Test { bar }".to_owned()), selection_set("Test".to_owned(), "bar".to_owned()));
    }

    pub fn covered_widening_type_conditions(&self) {
        let selection_set = selection_sets(todo!("translate StringTemplateExpression at Kotlin line 259").trim_indent());
        assert_covers(selection_set("Test".to_owned(), "... on Entity { id }".to_owned()), selection_set("Test".to_owned(), "id".to_owned()));
    }

    pub fn covered_different_requested_concrete_types(&self) {
        let selection_set = selection_sets(todo!("translate StringTemplateExpression at Kotlin line 274").trim_indent());
        let covered = selection_set("Test".to_owned(), "item { value }".to_owned());
        let required = selection_set("Test".to_owned(), "item { ... on ItemA { value } }".to_owned());
        assert_covers(covered, required);
    }

    fn assert_covers(&self, covering: EngineSelectionSet, required: EngineSelectionSet) {
        assert!(covering.covers(required), todo!("translate StringTemplateExpression at Kotlin line 293"));
    }

    fn assert_does_not_cover(&self, covering: EngineSelectionSet, required: EngineSelectionSet) {
        assert_false(covering.covers(required), todo!("translate StringTemplateExpression at Kotlin line 303"));
    }

    fn description(&self) -> String { todo!("translate StringTemplateExpression at Kotlin line 307") }

    fn selection_sets(&self, sdl: String) -> Box<dyn Fn(String, String) -> EngineSelectionSet> {
        let schema = MockSchema::mk(sdl);
        return todo!("translate LambdaExpression at Kotlin line 311");
    }
}
