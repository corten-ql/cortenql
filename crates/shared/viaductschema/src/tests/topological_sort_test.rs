// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/binary/TopologicalSortTest.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;
use vd_shared_utils::h_map::HMap;

// Kotlin line 10
pub struct TopologicalSortTest {

}

impl TopologicalSortTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn empty_list_returns_empty_list(&self) {
        let result = topological_sort_directives(vec![]);
        assert!(result.is_empty());
    }

    pub fn single_directive_with_no_dependencies(&self) {
        let foo = mock_directive("foo".to_owned());
        let result = topological_sort_directives(vec![foo]);
        assert_eq!(vec!["foo".to_owned()], result.todo!("translate CallExpression at Kotlin line 37"));
    }

    pub fn multiple_directives_with_no_dependencies_sorted_alphabetically(&self) {
        let charlie = mock_directive("charlie".to_owned());
        let alpha = mock_directive("alpha".to_owned());
        let bravo = mock_directive("bravo".to_owned());
        let result = topological_sort_directives(vec![charlie, alpha, bravo]);
        assert_eq!(vec!["alpha".to_owned(), "bravo".to_owned(), "charlie".to_owned()], result.todo!("translate CallExpression at Kotlin line 46"));
    }

    pub fn linear_dependency_chain_dependencies_come_first(&self) {
        let aaa = mock_directive("aaa".to_owned());
        let bar = mock_directive("bar".to_owned(), "aaa".to_owned());
        let zoo = mock_directive("zoo".to_owned(), "bar".to_owned());
        let result = topological_sort_directives(vec![zoo, bar, aaa]);
        assert_eq!(vec!["aaa".to_owned(), "bar".to_owned(), "zoo".to_owned()], result.todo!("translate CallExpression at Kotlin line 58"));
    }

    pub fn reverse_alphabetical_dependency_chain(&self) {
        let aaa = mock_directive("aaa".to_owned(), "bbb".to_owned());
        let bbb = mock_directive("bbb".to_owned(), "ccc".to_owned());
        let ccc = mock_directive("ccc".to_owned());
        let result = topological_sort_directives(vec![aaa, bbb, ccc]);
        assert_eq!(vec!["ccc".to_owned(), "bbb".to_owned(), "aaa".to_owned()], result.todo!("translate CallExpression at Kotlin line 69"));
    }

    pub fn diamond_dependency_shared_dependency_comes_first(&self) {
        let bottom = mock_directive("bottom".to_owned());
        let left = mock_directive("left".to_owned(), "bottom".to_owned());
        let right = mock_directive("right".to_owned(), "bottom".to_owned());
        let top = mock_directive("top".to_owned(), "left".to_owned(), "right".to_owned());
        let result = topological_sort_directives(vec![top, right, left, bottom]);
        let names = result.todo!("translate CallExpression at Kotlin line 80");
        assert_eq!(0, names.index_of("bottom".to_owned()));
        assert!(names.index_of("left".to_owned()) < names.index_of("top".to_owned()));
        assert!(names.index_of("right".to_owned()) < names.index_of("top".to_owned()));
        assert_eq!(3, names.index_of("top".to_owned()));
    }

    pub fn direct_self_reference_cycle_throws_exception(&self) {
        let self_ref = mock_directive("selfRef".to_owned(), "selfRef".to_owned());
        let exception = todo!("translate CallExpression at Kotlin line 94");
        assert!(todo!("translate PostfixExpression at Kotlin line 97").contains("Circular directive dependency".to_owned()));
        assert!(todo!("translate PostfixExpression at Kotlin line 98").contains("@selfRef".to_owned()));
    }

    pub fn indirect_cycle_throws_exception_with_cycle_path(&self) {
        let aaa = mock_directive("aaa".to_owned(), "bbb".to_owned());
        let bbb = mock_directive("bbb".to_owned(), "ccc".to_owned());
        let ccc = mock_directive("ccc".to_owned(), "aaa".to_owned());
        let exception = todo!("translate CallExpression at Kotlin line 107");
        assert!(todo!("translate PostfixExpression at Kotlin line 110").contains("Circular directive dependency".to_owned()));
        assert!(todo!("translate PostfixExpression at Kotlin line 112").contains("@aaa".to_owned()));
        assert!(todo!("translate PostfixExpression at Kotlin line 113").contains("@bbb".to_owned()));
        assert!(todo!("translate PostfixExpression at Kotlin line 114").contains("@ccc".to_owned()));
    }

    pub fn multiple_dependencies(&self) {
        let dep1 = mock_directive("dep1".to_owned());
        let dep2 = mock_directive("dep2".to_owned());
        let multi = mock_directive("multi".to_owned(), "dep1".to_owned(), "dep2".to_owned());
        let result = topological_sort_directives(vec![multi, dep1, dep2]);
        let names = result.todo!("translate CallExpression at Kotlin line 124");
        assert!(names.index_of("dep1".to_owned()) < names.index_of("multi".to_owned()));
        assert!(names.index_of("dep2".to_owned()) < names.index_of("multi".to_owned()));
    }

    pub fn deterministic_output_for_same_input(&self) {
        let z = mock_directive("z".to_owned());
        let a = mock_directive("a".to_owned());
        let m = mock_directive("m".to_owned());
        let results = (1 ..= 5).todo!("translate CallExpression at Kotlin line 137");
        results.todo!("translate CallExpression at Kotlin line 140");
    }

    pub fn unknown_directive_reference_throws_exception(&self) {
        let foo = mock_directive("foo".to_owned(), "unknown".to_owned());
        let exception = todo!("translate CallExpression at Kotlin line 150");
        assert!(todo!("translate PostfixExpression at Kotlin line 153").contains("unknown directive".to_owned()));
        assert!(todo!("translate PostfixExpression at Kotlin line 154").contains("@foo".to_owned()));
        assert!(todo!("translate PostfixExpression at Kotlin line 155").contains("@unknown".to_owned()));
    }

    pub fn complex_multi_level_dependencies(&self) {
        let l0a = mock_directive("l0a".to_owned());
        let l0b = mock_directive("l0b".to_owned());
        let l1a = mock_directive("l1a".to_owned(), "l0a".to_owned(), "l0b".to_owned());
        let l1b = mock_directive("l1b".to_owned(), "l0b".to_owned());
        let l2 = mock_directive("l2".to_owned(), "l1a".to_owned(), "l1b".to_owned());
        let result = topological_sort_directives(vec![l2, l1b, l0b, l1a, l0a]);
        let names = result.todo!("translate CallExpression at Kotlin line 170");
        assert!(names.index_of("l0a".to_owned()) < names.index_of("l1a".to_owned()));
        assert!(names.index_of("l0b".to_owned()) < names.index_of("l1a".to_owned()));
        assert!(names.index_of("l0b".to_owned()) < names.index_of("l1b".to_owned()));
        assert!(names.index_of("l1a".to_owned()) < names.index_of("l2".to_owned()));
        assert!(names.index_of("l1b".to_owned()) < names.index_of("l2".to_owned()));
    }

    fn mock_directive(&self, name: String, depends_on: String) -> Directive {
        let applied_dirs = depends_on.todo!("translate CallExpression at Kotlin line 191");
        let args: Vec<DirectiveArg> = if applied_dirs.is_not_empty() {
            vec![MockDirectiveArg::new("arg".to_owned(), applied_dirs)];
        } else {
            vec![];
        };
        return MockDirective::new(name, args);
    }
}

pub struct TopologicalSortTest_MockDirective {
    pub name: String,
    pub args: Vec<DirectiveArg>,
    pub containing_schema: ViaductSchema,
    pub is_repeatable: bool,
    pub allowed_locations: HashSet<Location>,
    pub applied_directives: Vec<AppliedDirective<KotlinAny>>,
    pub source_location: Option<SourceLocation>,
    pub description: Option<String>,
    pub holder: HMap,
}

impl TopologicalSortTest_MockDirective {
    pub fn new(name: String, args: Vec<DirectiveArg>) -> Self {
        Self { name, args, containing_schema: ViaductSchema::empty, is_repeatable: false, allowed_locations: HashSet::new(), applied_directives: vec![], source_location: None, description: None, holder: HMap::singleton(None) }
    }

    pub fn describe(&self) -> String { format!("MockDirective<{}>", self.name) }
}

pub struct TopologicalSortTest_MockDirectiveArg {
    pub name: String,
    pub applied_directives: Vec<AppliedDirective<KotlinAny>>,
    pub containing_def: Directive,
    pub type_: TypeExpr<TypeDef>,
    pub has_default: bool,
    pub default_value: Literal,
    pub source_location: Option<SourceLocation>,
    pub description: Option<String>,
    pub holder: HMap,
}

impl TopologicalSortTest_MockDirectiveArg {
    pub fn new(name: String, applied_directives: Vec<AppliedDirective<KotlinAny>>) -> Self {
        Self { name, applied_directives, containing_def: todo!("derive property at Kotlin line 222"), type_: todo!("derive property at Kotlin line 224"), has_default: false, default_value: todo!("derive property at Kotlin line 227"), source_location: None, description: None, holder: HMap::singleton(None) }
    }

    pub fn describe(&self) -> String { format!("MockDirectiveArg<{}>", self.name) }
}
