// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/PolymorphicKeyTreeTest.kt
use std::collections::{HashMap, HashSet};
use crate::has_resolver::HasResolver;
use crate::key_tree::KeyTree;
use crate::key_tree::KeyTreeFilter;
use crate::object_engine_result::ObjectEngineResult;

// Kotlin line 14
pub struct PolymorphicKeyTreeTest {

}

impl PolymorphicKeyTreeTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn deep_wide_polymorphic_coverage_and_projection_stay_shared(&self) {
        let fixture = PolymorphicKeyTreeFixture::new(7, 916, true);
        let first = fixture.coverage();
        let second = fixture.coverage(9);
        fixture.assert_coverage(first, 7);
        assert!(unique_trees(first) <= 24);
        fixture.assert_coverage(first + first, 7);
        assert!((first - first).is_empty());
        let union = first + second;
        assert!(unique_trees(union) <= 24);
        fixture.assert_coverage(union - second, 7, false);
        fixture.assert_coverage(union.intersect(first), 7);
        assert!(first == fixture.coverage());
        assert_eq!(first.hash_code(), fixture.coverage().hash_code());
        assert!(first.to_string().len() < 20000);
        let parameters = fixture.parameters;
        let source = check_not_null(todo!("translate SafeQualifiedExpression at Kotlin line 34"));
        let projected = parameters.query_plan.filter_to(first, QueryPlanFilterCtx::new(parameters), source);
        let rebuilt = projected.key_tree(parameters, projected.selection_set).filter(FieldOutputSelectionSetFilter::new(HasResolver::never)).without_empty_type_branches();
        fixture.assert_coverage(rebuilt, 7);
        assert!(first == rebuilt);
        assert_eq!(set_of("value".to_owned(), "includeText".to_owned()), projected.variable_definitions.todo!("translate CallExpression at Kotlin line 39").to_set());
        assert!(unique_selection_sets(projected.selection_set) < 120);
        let ast = projected.selection_set.to_ast_selection_set();
        assert!(ast.selections.is_not_empty());
    }

    pub fn filter_visits_shared_descendants_once_and_distinguishes_the_root(&self) {
        let fixture = PolymorphicKeyTreeFixture::new(7, 8);
        let tree = fixture.coverage();
        let mut visits = 0;
        let filtered = tree.filter(todo!("translate CallExpression at Kotlin line 51")).without_empty_type_branches();
        assert_eq!(11, visits);
        assert_eq!(3, unique_trees(filtered));
    }

    pub fn nested_polymorphic_coverage_shares_equivalent_descendants(&self) {
        let fixture = PolymorphicKeyTreeFixture::new(3, 24);
        let tree = fixture.coverage();
        fixture.assert_coverage(tree, 3);
        assert!(unique_trees(tree) <= 12, "Coverage size must follow selection depth, not concrete-type ancestry combinations".to_owned());
    }

    pub fn coverage_construction_does_not_reuse_another_invocation_s_variables(&self) {
        let fixture = PolymorphicKeyTreeFixture::new(2, 8);
        let first = fixture.coverage();
        let second = fixture.coverage(9);
        let excluded = fixture.coverage(false);
        fixture.assert_coverage(first, 2, 7);
        fixture.assert_coverage(second, 2, 9);
        fixture.assert_coverage(excluded, 2, false);
    }

    fn unique_trees(&self, root: KeyTree) -> i32 {
        let seen = Collections::new_set_from_map(IdentityHashMap::new());
        todo!("translate NamedFunction at Kotlin line 84");
        visit(root);
        return seen.len();
    }

    fn unique_selection_sets(&self, root: SelectionSet) -> i32 {
        let seen = Collections::new_set_from_map(IdentityHashMap::new());
        todo!("translate NamedFunction at Kotlin line 95");
        visit(root);
        return seen.len();
    }
}

// Kotlin line 110
pub struct PolymorphicKeyTreeFixture {
    pub depth: i32,
    pub section_types: i32,
    pub merged: bool,
    pub parameters: Inferred,
    schema: Inferred,
    output_filter: Inferred,
}

impl PolymorphicKeyTreeFixture {
    pub fn new(depth: i32, section_types: i32, merged: bool) -> Self {
        Self { depth, section_types, merged, parameters: mk_execution_parameters(todo!("translate CallExpression at Kotlin line 116"), todo!("translate BinaryExpression at Kotlin line 127"), todo!("translate CallExpression at Kotlin line 128")), schema: self.parameters.graph_ql_schema, output_filter: FieldOutputSelectionSetFilter::new(HasResolver::never) }
    }

    pub fn coverage(&self, value: i32, include_text: bool) -> KeyTree { self.parameters.query_plan.key_tree(self.parameters.copy(CoercedVariables::of(map_of(todo!("translate BinaryExpression at Kotlin line 153"), todo!("translate BinaryExpression at Kotlin line 153")))), check_not_null(self.parameters.field), self.output_filter) }

    pub fn assert_coverage(&self, tree: KeyTree, depth: i32, value: i32, include_text: bool, check_containers: bool) {
        let mut containers = tree.subtree_for_key(self.schema.get_object_type("Article".to_owned()), ObjectEngineResult::Key::new("sections".to_owned()));
        todo!("translate CallExpression at Kotlin line 166");
    }
}
