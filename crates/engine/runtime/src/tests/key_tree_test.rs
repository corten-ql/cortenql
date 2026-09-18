// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/mat/KeyTreeTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_arbitrary::util_63014771::as_viaduct_schema;
use crate::key_tree::KeyTreeFilter;
use crate::object_engine_result::ObjectEngineResult;

// Kotlin line 19
pub struct KeyTreeTest {
    schema: String,
    foo_type: Inferred,
    bar_type: Inferred,
}

impl KeyTreeTest {
    pub fn new() -> Self {
        Self { schema: todo!("translate StringTemplateExpression at Kotlin line 21").trim_margin().as_viaduct_schema, foo_type: check_not_null(self.schema.schema.get_object_type("Foo".to_owned())), bar_type: check_not_null(self.schema.schema.get_object_type("Bar".to_owned())) }
    }

    fn shared_tree(&self, leaf: KeyTree, depth: i32) -> KeyTree { (0 .. depth).todo!("translate CallExpression at Kotlin line 208") }

    pub fn tree_without_empty_type_branches_is_returned_as_is(&self) {
        let tree = KeyTree::todo!("translate CallExpression at Kotlin line 1248");
        assert_same(tree, tree.without_empty_type_branches());
    }

    pub fn pruning_the_same_tree_again_returns_the_first_result(&self) {
        let tree = KeyTree::new(map_of(todo!("translate BinaryExpression at Kotlin line 1261")));
        let pruned = tree.without_empty_type_branches();
        assert_same(pruned, tree.without_empty_type_branches());
        assert_same(pruned, pruned.without_empty_type_branches());
    }

    pub fn unchanged_subtrees_are_shared_with_the_pruned_tree(&self) {
        let kept = KeyTree::todo!("translate CallExpression at Kotlin line 1273");
        let tree = KeyTree::new(map_of(todo!("translate BinaryExpression at Kotlin line 1278")));
        assert_same(kept, tree.without_empty_type_branches().subtree_for_key(self.foo_type, ObjectEngineResult::Key::new("b".to_owned())));
    }
}

pub struct KeyTreeTest_Coverage {

}

impl KeyTreeTest_Coverage {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn checks_exact_keys_nested_selections_and_empty_type_branches(&self) {
        let trees = vec![KeyTree::empty, KeyTree::new(map_of(todo!("translate BinaryExpression at Kotlin line 43"))), KeyTree::new(map_of(todo!("translate BinaryExpression at Kotlin line 44"))), KeyTree::todo!("translate CallExpression at Kotlin line 45"), KeyTree::todo!("translate CallExpression at Kotlin line 46"), KeyTree::todo!("translate CallExpression at Kotlin line 47"), KeyTree::todo!("translate CallExpression at Kotlin line 48"), KeyTree::todo!("translate CallExpression at Kotlin line 54"), KeyTree::todo!("translate CallExpression at Kotlin line 55"), KeyTree::todo!("translate CallExpression at Kotlin line 56")];
        todo!("translate ForExpression at Kotlin line 59");
    }

    pub fn deep_shared_coverage_does_not_expand_every_path(&self) {
        let requested_argument = CountingArgument::new("same".to_owned());
        let covered_argument = CountingArgument::new("same".to_owned());
        todo!("translate NamedFunction at Kotlin line 71");
        let requested = shared_tree(leaf(requested_argument), 18);
        let covered = shared_tree(leaf(covered_argument), 18);
        assert!(requested.is_covered_by(covered));
        assert!(requested_argument.equals_calls > 0);
    }

    pub fn one_shared_selection_can_meet_differently_covered_peers(&self) {
        let child = KeyTree::todo!("translate CallExpression at Kotlin line 81");
        let missing = KeyTree::todo!("translate CallExpression at Kotlin line 82");
        let b = ObjectEngineResult::Key::new("b".to_owned());
        let c = ObjectEngineResult::Key::new("c".to_owned());
        let requested = KeyTree::new(map_of(todo!("translate BinaryExpression at Kotlin line 85")));
        let covered = KeyTree::new(map_of(todo!("translate BinaryExpression at Kotlin line 86")));
        assert_false(requested.is_covered_by(covered));
        assert_false(covered.is_covered_by(requested));
    }
}

pub struct KeyTreeTest_Identity {

}

impl KeyTreeTest_Identity {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn self_(&self) {
        let a = KeyTree::build(schema);
        let b = KeyTree::build(schema);
        assert_eq!(a, a);
        assert_eq!(a, b);
    }

    pub fn unordered_fields(&self) {
        let a = KeyTree::todo!("translate CallExpression at Kotlin line 105");
        let b = KeyTree::todo!("translate CallExpression at Kotlin line 109");
        assert_eq!(a, b);
    }

    pub fn sharing_does_not_affect_structural_identity(&self) {
        let shared = KeyTree::todo!("translate CallExpression at Kotlin line 118");
        let shared_tree = KeyTree::new(map_of(todo!("translate BinaryExpression at Kotlin line 123")));
        let copied_tree = KeyTree::todo!("translate CallExpression at Kotlin line 129");
        assert_eq!(copied_tree, shared_tree);
        assert_eq!(copied_tree.hash_code(), shared_tree.hash_code());
    }

    pub fn hash_codes_are_cached_across_shared_descendants_and_new_parents(&self) {
        let argument = CountingArgument::new("value".to_owned());
        let leaf = argument_tree(argument);
        let tree = shared_tree(leaf, 18);
        argument.hash_calls = 0;
        let hash = tree.hash_code();
        assert_eq!(1, argument.hash_calls);
        todo!("translate CallExpression at Kotlin line 151");
        leaf.hash_code();
        shared_tree(leaf, 1).hash_code();
        assert_eq!(1, argument.hash_calls);
        assert_eq!(tree.keys_by_type().hash_code(), hash);
    }

    pub fn zero_hash_code_is_cached(&self) {
        let argument_hash = todo!("translate BinaryExpression at Kotlin line 161");
        let argument = CountingArgument::new("zero".to_owned(), argument_hash);
        let tree = argument_tree(argument);
        argument.hash_calls = 0;
        todo!("translate CallExpression at Kotlin line 166");
        assert_eq!(1, argument.hash_calls);
    }

    pub fn deep_shared_trees_compare_without_expanding_every_path(&self) {
        let first_argument = CountingArgument::new("value".to_owned());
        let second_argument = CountingArgument::new("value".to_owned());
        let first = shared_tree(argument_tree(first_argument), 18);
        let second = shared_tree(argument_tree(second_argument), 18);
        assert_eq!(first, second);
        assert_eq!(second, first);
        assert!(first_argument.equals_calls > 0);
        assert!(second_argument.equals_calls > 0);
    }

    pub fn hash_collisions_still_compare_each_peer_when_sharing_differs(&self) {
        todo!("translate ForExpression at Kotlin line 186");
    }

    fn argument_tree(&self, argument: KotlinAny) -> KeyTree { KeyTree::new(map_of(todo!("translate BinaryExpression at Kotlin line 201"))) }
}

pub struct KeyTreeTest_CountingArgument {
    value: String,
    hash: i32,
    pub hash_calls: i32,
    pub equals_calls: i32,
}

impl KeyTreeTest_CountingArgument {
    pub fn new(value: String, hash: i32) -> Self {
        Self { value, hash, hash_calls: 0, equals_calls: 0 }
    }

    pub fn hash_code(&self) -> i32 {
        assert!(todo!("translate PrefixExpression at Kotlin line 220") < 1000, "Hashing must not expand shared paths".to_owned());
        return self.hash;
    }

    pub fn equals(&self, other: Option<KotlinAny>) -> bool {
        assert!(todo!("translate PrefixExpression at Kotlin line 225") < 1000, "Equality must not expand shared paths".to_owned());
        return todo!("translate IsExpression at Kotlin line 226") && self.value == other.value;
    }
}

pub struct KeyTreeTest_SharedSubtrees {
    b_key: Inferred,
    c_key: Inferred,
}

impl KeyTreeTest_SharedSubtrees {
    pub fn new() -> Self {
        Self { b_key: ObjectEngineResult::Key::new("b".to_owned()), c_key: ObjectEngineResult::Key::new("c".to_owned()) }
    }

    pub fn binary_operations_memoize_by_both_operands(&self) {
        let shared = KeyTree::todo!("translate CallExpression at Kotlin line 237");
        let left = KeyTree::new(map_of(todo!("translate BinaryExpression at Kotlin line 241")));
        let union_right = KeyTree::todo!("translate CallExpression at Kotlin line 242");
        let comparison_right = KeyTree::todo!("translate CallExpression at Kotlin line 250");
        let union = left + union_right;
        assert_eq!(set_of("a".to_owned(), "b".to_owned(), "c".to_owned()), child_keys(union, self.b_key));
        assert_eq!(set_of("a".to_owned(), "b".to_owned()), child_keys(union, self.c_key));
        let difference = left - comparison_right;
        assert_eq!(set_of("b".to_owned()), child_keys(difference, self.b_key));
        assert_eq!(set_of("a".to_owned()), child_keys(difference, self.c_key));
        let intersection = left.intersect(comparison_right);
        assert_eq!(set_of("a".to_owned()), child_keys(intersection, self.b_key));
        assert_eq!(set_of("b".to_owned()), child_keys(intersection, self.c_key));
    }

    fn child_keys(&self, tree: KeyTree, key: Key) -> HashSet<String> { tree.subtree_for_key(foo_type, key).response_keys_for_type(bar_type) }
}

pub struct KeyTreeTest_StringRepresentation {

}

impl KeyTreeTest_StringRepresentation {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn shows_only_top_level_response_keys_grouped_by_type(&self) {
        let tree = KeyTree::todo!("translate CallExpression at Kotlin line 282");
        assert_eq!("KeyTree(Foo={a, result}, Bar={a})".to_owned(), tree.to_string());
    }

    pub fn distinguishes_empty_trees_from_empty_type_branches(&self) {
        assert_eq!("KeyTree()".to_owned(), KeyTree::empty::to_string());
        assert_eq!("KeyTree(Foo={})".to_owned(), KeyTree::new(map_of(todo!("translate BinaryExpression at Kotlin line 296")))::to_string());
    }
}

pub struct KeyTreeTest_Construction {

}

impl KeyTreeTest_Construction {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn snapshots_caller_owned_outer_map(&self) {
        let selected_key = ObjectEngineResult::Key::new("a".to_owned());
        let by_key = mutable_map_of(todo!("translate BinaryExpression at Kotlin line 305"));
        let by_type = mutable_map_of(todo!("translate BinaryExpression at Kotlin line 306"));
        let tree = KeyTree::new(by_type);
        let expected = KeyTree::new(map_of(todo!("translate BinaryExpression at Kotlin line 308")));
        let original_hash_code = tree.hash_code();
        by_type.clear();
        assert_eq!(expected, tree);
        assert_eq!(original_hash_code, tree.hash_code());
        tree.response_keys_for_type(foo_type).should_contain_exactly_in_any_order("a".to_owned());
    }

    pub fn snapshots_caller_owned_inner_maps(&self) {
        let selected_key = ObjectEngineResult::Key::new("a".to_owned());
        let by_key = mutable_map_of(todo!("translate BinaryExpression at Kotlin line 321"));
        let tree = KeyTree::new(map_of(todo!("translate BinaryExpression at Kotlin line 322")));
        let expected = KeyTree::new(map_of(todo!("translate BinaryExpression at Kotlin line 323")));
        let original_hash_code = tree.hash_code();
        by_key[ObjectEngineResult::Key::new("b".to_owned())] = KeyTree::empty;
        assert_eq!(expected, tree);
        assert_eq!(original_hash_code, tree.hash_code());
        tree.response_keys_for_type(foo_type).should_contain_exactly_in_any_order("a".to_owned());
    }

    pub fn keys_by_type_does_not_expose_a_mutable_outer_map(&self) {
        let tree = KeyTree::new(mutable_map_of(todo!("translate BinaryExpression at Kotlin line 337")));
        let by_type = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 342");
        todo!("translate CallExpression at Kotlin line 344");
    }

    pub fn keys_by_type_does_not_expose_mutable_inner_maps(&self) {
        let tree = KeyTree::new(mutable_map_of(todo!("translate BinaryExpression at Kotlin line 353")));
        let by_key = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 358");
        todo!("translate CallExpression at Kotlin line 360");
    }

    pub fn preserves_empty_type_branches(&self) {
        let typed_empty = KeyTree::new(map_of(todo!("translate BinaryExpression at Kotlin line 367")));
        assert_false(typed_empty == KeyTree::empty);
        assert_eq!(set_of(foo_type), typed_empty.keys_by_type().keys);
        assert!(typed_empty.keys_by_type().get_value(foo_type).is_empty());
    }
}

pub struct KeyTreeTest_SubtreeAt {

}

impl KeyTreeTest_SubtreeAt {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn root_path_returns_the_complete_tree(&self) {
        let tree = KeyTree::todo!("translate CallExpression at Kotlin line 379");
        assert_eq!(tree, tree.subtree_at(MatPath::new(foo_type)));
    }

    pub fn nested_path_returns_the_terminal_subtree(&self) {
        let path_schema = todo!("translate StringTemplateExpression at Kotlin line 392").trim_margin().as_viaduct_schema;
        let root_type = check_not_null(path_schema.schema.get_object_type("Root".to_owned()));
        let child_type = check_not_null(path_schema.schema.get_object_type("Child".to_owned()));
        let grandchild_type = check_not_null(path_schema.schema.get_object_type("Grandchild".to_owned()));
        let child_key = ObjectEngineResult::Key::new("child".to_owned());
        let grandchild_key = ObjectEngineResult::Key::new("grandchild".to_owned());
        let expected = KeyTree::todo!("translate CallExpression at Kotlin line 402");
        let tree = KeyTree::todo!("translate CallExpression at Kotlin line 405");
        let path = MatPath::new(root_type, vec![MatPath::Segment::new(child_type, child_key), MatPath::Segment::new(grandchild_type, grandchild_key)]);
        assert_eq!(expected, tree.subtree_at(path));
    }
}

pub struct KeyTreeTest_IsEmpty {

}

impl KeyTreeTest_IsEmpty {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn empty(&self) {
        assert!(KeyTree::empty::is_empty());
    }

    pub fn objects(&self) {
        assert!(KeyTree::build(schema)::is_empty());
        assert_false(KeyTree::todo!("translate CallExpression at Kotlin line 436")::is_empty());
    }

    pub fn empty_type_branches_are_not_empty_trees(&self) {
        assert_false(KeyTree::new(map_of(todo!("translate BinaryExpression at Kotlin line 444")))::is_empty());
    }
}

pub struct KeyTreeTest_Union {

}

impl KeyTreeTest_Union {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn empty(&self) {
        let foo = KeyTree::todo!("translate CallExpression at Kotlin line 452");
        assert_eq!(KeyTree::empty, KeyTree::empty + KeyTree::empty);
        assert_eq!(foo, foo + KeyTree::empty);
        assert_eq!(foo, KeyTree::empty + foo);
    }

    pub fn preserves_empty_type_branch_when_unioned_with_empty_tree(&self) {
        let typed_empty = KeyTree::new(map_of(todo!("translate BinaryExpression at Kotlin line 462")));
        assert_eq!(typed_empty, typed_empty + KeyTree::empty);
        assert_eq!(typed_empty, KeyTree::empty + typed_empty);
        assert_eq!(typed_empty + KeyTree::empty, KeyTree::empty + typed_empty);
    }

    pub fn self_(&self) {
        let foo = KeyTree::todo!("translate CallExpression at Kotlin line 471");
        assert_eq!(foo, foo + foo);
    }

    pub fn disjoint(&self) {
        let a = KeyTree::todo!("translate CallExpression at Kotlin line 479");
        let b = KeyTree::todo!("translate CallExpression at Kotlin line 482");
        assert_eq!(KeyTree::todo!("translate CallExpression at Kotlin line 486"), a + b);
    }

    pub fn nested(&self) {
        let a = KeyTree::todo!("translate CallExpression at Kotlin line 496");
        let b = KeyTree::todo!("translate CallExpression at Kotlin line 501");
        assert_eq!(KeyTree::todo!("translate CallExpression at Kotlin line 507"), a + b);
    }
}

pub struct KeyTreeTest_Intersect {

}

impl KeyTreeTest_Intersect {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn empty(&self) {
        let foo = KeyTree::todo!("translate CallExpression at Kotlin line 522");
        assert_eq!(KeyTree::empty, KeyTree::empty::intersect(KeyTree::empty));
        assert_eq!(KeyTree::empty, foo.intersect(KeyTree::empty));
        assert_eq!(KeyTree::empty, KeyTree::empty::intersect(foo));
    }

    pub fn empty_type_branch_intersects_a_populated_branch_of_the_same_type(&self) {
        let typed_empty = KeyTree::new(map_of(todo!("translate BinaryExpression at Kotlin line 533")));
        let foo = KeyTree::todo!("translate CallExpression at Kotlin line 534");
        assert_eq!(KeyTree::empty, typed_empty.intersect(KeyTree::empty));
        assert_eq!(typed_empty, typed_empty.intersect(foo));
        assert_eq!(typed_empty, foo.intersect(typed_empty));
    }

    pub fn self_(&self) {
        let tree = KeyTree::todo!("translate CallExpression at Kotlin line 545");
        assert_same(tree, tree.intersect(tree));
    }

    pub fn equal_trees_reuse_the_receiver(&self) {
        let tree = KeyTree::todo!("translate CallExpression at Kotlin line 557");
        let equal_tree = KeyTree::todo!("translate CallExpression at Kotlin line 563");
        assert_same(tree, tree.intersect(equal_tree));
    }

    pub fn intersection_reuses_equal_descendants_when_parents_differ(&self) {
        let left = KeyTree::todo!("translate CallExpression at Kotlin line 575");
        let right = KeyTree::todo!("translate CallExpression at Kotlin line 582");
        let common = left.intersect(right);
        common.keys_by_type().keys.should_contain_exactly_in_any_order(foo_type);
        common.response_keys_for_type(foo_type).should_contain_exactly_in_any_order("b".to_owned());
        let b_key = ObjectEngineResult::Key::new("b".to_owned());
        assert_same(left.subtree_for_key(foo_type, b_key), common.subtree_for_key(foo_type, b_key));
        left.keys_by_type().keys.should_contain_exactly_in_any_order(foo_type, bar_type);
        left.response_keys_for_type(foo_type).should_contain_exactly_in_any_order("a".to_owned(), "b".to_owned());
    }

    pub fn intersection_does_not_hash_nonoverlapping_descendants(&self) {
        let argument = CountingArgument::new("value".to_owned());
        let child = KeyTree::new(map_of(todo!("translate BinaryExpression at Kotlin line 604")));
        let left = KeyTree::new(map_of(todo!("translate BinaryExpression at Kotlin line 609")));
        let right = KeyTree::new(map_of(todo!("translate BinaryExpression at Kotlin line 610")));
        argument.hash_calls = 0;
        let common = left.intersect(right);
        assert_eq!(0, argument.hash_calls);
        assert_eq!(KeyTree::new(map_of(todo!("translate BinaryExpression at Kotlin line 616"))), common);
    }

    pub fn intersection_of_unequal_shared_da_gs_stays_bounded_and_preserves_sharing(&self) {
        todo!("translate ForExpression at Kotlin line 621");
    }

    pub fn disjoint(&self) {
        let a = KeyTree::todo!("translate CallExpression at Kotlin line 640");
        let b = KeyTree::todo!("translate CallExpression at Kotlin line 643");
        assert_eq!(KeyTree::new(map_of(todo!("translate BinaryExpression at Kotlin line 647"))), a.intersect(b));
    }

    pub fn overlapping(&self) {
        let a = KeyTree::todo!("translate CallExpression at Kotlin line 652");
        let b = KeyTree::todo!("translate CallExpression at Kotlin line 656");
        assert_eq!(KeyTree::todo!("translate CallExpression at Kotlin line 662"), a.intersect(b));
    }

    pub fn aliased(&self) {
        let a = KeyTree::todo!("translate CallExpression at Kotlin line 671");
        let b = KeyTree::todo!("translate CallExpression at Kotlin line 674");
        assert_eq!(KeyTree::new(map_of(todo!("translate BinaryExpression at Kotlin line 678"))), a.intersect(b));
    }

    pub fn argumented(&self) {
        let a = KeyTree::todo!("translate CallExpression at Kotlin line 683");
        let b = KeyTree::todo!("translate CallExpression at Kotlin line 686");
        assert_eq!(KeyTree::new(map_of(todo!("translate BinaryExpression at Kotlin line 690"))), a.intersect(b));
    }

    pub fn fields_are_scoped_by_concrete_type(&self) {
        let a = KeyTree::todo!("translate CallExpression at Kotlin line 695");
        let b = KeyTree::todo!("translate CallExpression at Kotlin line 699");
        assert_eq!(KeyTree::new(map_of(todo!("translate BinaryExpression at Kotlin line 705"))) + KeyTree::todo!("translate CallExpression at Kotlin line 706"), a.intersect(b));
    }

    pub fn nested_overlapping(&self) {
        let a = KeyTree::todo!("translate CallExpression at Kotlin line 715");
        let b = KeyTree::todo!("translate CallExpression at Kotlin line 721");
        assert_eq!(KeyTree::todo!("translate CallExpression at Kotlin line 729"), a.intersect(b));
    }

    pub fn common_parent_with_disjoint_children(&self) {
        let a = KeyTree::todo!("translate CallExpression at Kotlin line 740");
        let b = KeyTree::todo!("translate CallExpression at Kotlin line 745");
        let expected = KeyTree::new(map_of(todo!("translate BinaryExpression at Kotlin line 752")));
        assert_eq!(expected, a.intersect(b));
        assert_eq!(expected, b.intersect(a));
    }

    pub fn common_leaf_excludes_children(&self) {
        let leaf = KeyTree::todo!("translate CallExpression at Kotlin line 764");
        let nested = KeyTree::todo!("translate CallExpression at Kotlin line 767");
        assert_eq!(leaf, leaf.intersect(nested));
        assert_eq!(leaf, nested.intersect(leaf));
    }

    pub fn commutative(&self) {
        let a = KeyTree::todo!("translate CallExpression at Kotlin line 779");
        let b = KeyTree::todo!("translate CallExpression at Kotlin line 787");
        assert_eq!(a.intersect(b), b.intersect(a));
    }
}

pub struct KeyTreeTest_Subtract {

}

impl KeyTreeTest_Subtract {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn empty(&self) {
        let foo = KeyTree::todo!("translate CallExpression at Kotlin line 804");
        assert_eq!(KeyTree::empty, KeyTree::empty - KeyTree::empty);
        assert_eq!(KeyTree::empty, KeyTree::empty - foo);
        assert_eq!(foo, foo - KeyTree::empty);
    }

    pub fn empty_type_branches_participate_in_subtraction(&self) {
        let typed_empty = KeyTree::new(map_of(todo!("translate BinaryExpression at Kotlin line 814")));
        let foo = KeyTree::todo!("translate CallExpression at Kotlin line 815");
        assert_eq!(typed_empty, typed_empty - KeyTree::empty);
        assert_eq!(KeyTree::empty, KeyTree::empty - typed_empty);
        assert_eq!(KeyTree::empty, typed_empty - typed_empty);
        assert_eq!(foo, foo - typed_empty);
        assert_eq!(KeyTree::empty, typed_empty - foo);
    }

    pub fn disjoint(&self) {
        let a = KeyTree::todo!("translate CallExpression at Kotlin line 828");
        let b = KeyTree::todo!("translate CallExpression at Kotlin line 831");
        assert_eq!(a, a - b);
    }

    pub fn overlapping(&self) {
        let a = KeyTree::todo!("translate CallExpression at Kotlin line 839");
        let b = KeyTree::todo!("translate CallExpression at Kotlin line 843");
        assert_eq!(KeyTree::todo!("translate CallExpression at Kotlin line 848"), a - b);
    }

    pub fn aliased(&self) {
        let a = KeyTree::todo!("translate CallExpression at Kotlin line 857");
        let b = KeyTree::todo!("translate CallExpression at Kotlin line 860");
        assert_eq!(a, a - b);
    }

    pub fn argumented(&self) {
        let a = KeyTree::todo!("translate CallExpression at Kotlin line 868");
        let b = KeyTree::todo!("translate CallExpression at Kotlin line 871");
        assert_eq!(a, a - b);
    }

    pub fn nested_overlapping(&self) {
        let a = KeyTree::todo!("translate CallExpression at Kotlin line 879");
        let b = KeyTree::todo!("translate CallExpression at Kotlin line 885");
        assert_eq!(KeyTree::todo!("translate CallExpression at Kotlin line 893"), a - b);
    }
}

pub struct KeyTreeTest_SubtreeForKey {

}

impl KeyTreeTest_SubtreeForKey {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn selects_exact_alias_and_arguments(&self) {
        let selected_key = ObjectEngineResult::Key::new("x".to_owned(), "b".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 910")));
        let tree = KeyTree::todo!("translate CallExpression at Kotlin line 912");
        assert_eq!(KeyTree::todo!("translate CallExpression at Kotlin line 922"), tree.subtree_for_key(foo_type, selected_key));
    }

    pub fn returns_empty_for_a_different_field_instance(&self) {
        let tree = KeyTree::todo!("translate CallExpression at Kotlin line 931");
        assert_eq!(KeyTree::empty, tree.subtree_for_key(foo_type, ObjectEngineResult::Key::new("x".to_owned(), "b".to_owned())));
    }
}

pub struct KeyTreeTest_ResponseKeysForType {

}

impl KeyTreeTest_ResponseKeysForType {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn empty(&self) {
        KeyTree::empty::response_keys_for_type(foo_type)::should_be_empty();
    }

    pub fn simple(&self) {
        KeyTree::todo!("translate CallExpression at Kotlin line 953")::response_keys_for_type(foo_type)::should_contain_exactly_in_any_order("a".to_owned(), "b".to_owned());
    }

    pub fn aliased(&self) {
        KeyTree::todo!("translate CallExpression at Kotlin line 962")::response_keys_for_type(foo_type)::should_contain_exactly_in_any_order("b".to_owned(), "c".to_owned());
    }

    pub fn argumented(&self) {
        KeyTree::todo!("translate CallExpression at Kotlin line 971")::response_keys_for_type(foo_type)::should_contain_exactly_in_any_order("c".to_owned());
    }
}

pub struct KeyTreeTest_ContainsKey {

}

impl KeyTreeTest_ContainsKey {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn requires_exact_alias_and_arguments(&self) {
        let selected_key = ObjectEngineResult::Key::new("c".to_owned(), "selected".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 985")));
        let tree = KeyTree::todo!("translate CallExpression at Kotlin line 987");
        assert!(tree.contains_key(foo_type, selected_key));
        assert_false(tree.contains_key(foo_type, ObjectEngineResult::Key::new("c".to_owned(), "other".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 995")))));
        assert_false(tree.contains_key(foo_type, ObjectEngineResult::Key::new("c".to_owned(), "selected".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 1001")))));
    }
}

pub struct KeyTreeTest_Filter {
    drop_a: FilterPredicate,
}

impl KeyTreeTest_Filter {
    pub fn new() -> Self {
        Self { drop_a: todo!("translate CallExpression at Kotlin line 1009") }
    }

    pub fn empty(&self) {
        assert_eq!(KeyTree::empty, KeyTree::empty::filter(FilterPredicate::keep_all));
        assert_eq!(KeyTree::empty, KeyTree::empty::filter(FilterPredicate::drop_all));
    }

    pub fn simple(&self) {
        let a = KeyTree::todo!("translate CallExpression at Kotlin line 1019");
        assert_eq!(a, a.filter(FilterPredicate::keep_all));
        assert_eq!(KeyTree::new(map_of(todo!("translate BinaryExpression at Kotlin line 1024"))), a.filter(FilterPredicate::drop_all));
        assert_eq!(KeyTree::todo!("translate CallExpression at Kotlin line 1026"), a.filter(self.drop_a));
    }

    pub fn preserves_nested_type_branch_when_all_of_its_fields_are_dropped(&self) {
        let tree = KeyTree::todo!("translate CallExpression at Kotlin line 1035");
        let expected = KeyTree::new(map_of(todo!("translate BinaryExpression at Kotlin line 1042")));
        assert_eq!(expected, tree.filter(self.drop_a));
    }

    pub fn keep_all(&self) {
        let a = KeyTree::todo!("translate CallExpression at Kotlin line 1053");
        let filtered = a.filter(viaduct.engine.runtime.mat.key_tree_filter.keep_all);
        assert_same(a, filtered);
    }

    pub fn drop_nested_tree(&self) {
        let a = KeyTree::todo!("translate CallExpression at Kotlin line 1062");
        assert_eq!(KeyTree::todo!("translate CallExpression at Kotlin line 1069"), a.filter(self.drop_a));
    }

    pub fn recursive_filter(&self) {
        let a = KeyTree::todo!("translate CallExpression at Kotlin line 1078");
        assert_eq!(KeyTree::todo!("translate CallExpression at Kotlin line 1089"), a.filter(self.drop_a));
    }

    pub fn stopping_traversal_keeps_the_field_and_leaves_sibling_subtrees_intact(&self) {
        let tree = KeyTree::todo!("translate CallExpression at Kotlin line 1103");
        let filtered = tree.todo!("translate CallExpression at Kotlin line 1112");
        assert_eq!(KeyTree::todo!("translate CallExpression at Kotlin line 1117"), filtered);
    }

    pub fn field_filtering_still_applies_when_traversal_is_limited(&self) {
        let tree = KeyTree::todo!("translate CallExpression at Kotlin line 1129");
        let stop_at_b = todo!("translate CallExpression at Kotlin line 1140");
        let filtered = tree.filter(todo!("translate BinaryExpression at Kotlin line 1143"));
        assert_eq!(KeyTree::todo!("translate CallExpression at Kotlin line 1146"), filtered);
    }
}

pub struct KeyTreeTest_WithoutEmptyTypeBranches {

}

impl KeyTreeTest_WithoutEmptyTypeBranches {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn empty_tree_remains_empty(&self) {
        assert_eq!(KeyTree::empty, KeyTree::empty::without_empty_type_branches());
    }

    pub fn removes_empty_root_type_branch(&self) {
        let tree = KeyTree::new(map_of(todo!("translate BinaryExpression at Kotlin line 1166")));
        assert_eq!(KeyTree::empty, tree.without_empty_type_branches());
    }

    pub fn keeps_populated_sibling_type_branch(&self) {
        let tree = KeyTree::new(map_of(todo!("translate BinaryExpression at Kotlin line 1175"), todo!("translate BinaryExpression at Kotlin line 1176")));
        assert_eq!(KeyTree::todo!("translate CallExpression at Kotlin line 1181"), tree.without_empty_type_branches());
    }

    pub fn keeps_parent_field_when_its_empty_child_branch_is_removed(&self) {
        let tree = KeyTree::new(map_of(todo!("translate BinaryExpression at Kotlin line 1192")));
        assert_eq!(KeyTree::todo!("translate CallExpression at Kotlin line 1199"), tree.without_empty_type_branches());
    }

    pub fn removes_deeply_nested_empty_type_branch(&self) {
        let tree = KeyTree::new(map_of(todo!("translate BinaryExpression at Kotlin line 1210")));
        assert_eq!(KeyTree::todo!("translate CallExpression at Kotlin line 1224"), tree.without_empty_type_branches());
    }

    pub fn tree_without_empty_type_branches_is_unchanged(&self) {
        let tree = KeyTree::todo!("translate CallExpression at Kotlin line 1235");
        assert_eq!(tree, tree.without_empty_type_branches());
    }
}

pub struct KeyTreeTest_FilterSharing {
    tree: Inferred,
}

impl KeyTreeTest_FilterSharing {
    pub fn new() -> Self {
        Self { tree: KeyTree::todo!("translate CallExpression at Kotlin line 1290") }
    }

    pub fn filter_that_keeps_every_key_returns_the_receiver(&self) {
        assert_same(self.tree, self.tree.todo!("translate CallExpression at Kotlin line 1300"));
    }

    pub fn filter_that_changes_one_branch_shares_the_others(&self) {
        let filtered = self.tree.todo!("translate CallExpression at Kotlin line 1305");
        assert_eq!(KeyTree::todo!("translate CallExpression at Kotlin line 1308"), filtered);
        assert_same(self.tree.subtree_for_key(foo_type, ObjectEngineResult::Key::new("b".to_owned())), filtered.subtree_for_key(foo_type, ObjectEngineResult::Key::new("b".to_owned())));
    }

    pub fn keeping_a_leaf_without_children_returns_the_receiver(&self) {
        let leaves = KeyTree::todo!("translate CallExpression at Kotlin line 1324");
        assert_same(leaves, leaves.todo!("translate CallExpression at Kotlin line 1328"));
    }
}

pub struct KeyTreeTest_KeyTreeFilter {

}

impl KeyTreeTest_KeyTreeFilter {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn and(&self) {
        let tree = KeyTree::todo!("translate CallExpression at Kotlin line 1336");
        let roots_only = KeyTree::todo!("translate CallExpression at Kotlin line 1341");
        let keep_without_children = todo!("translate CallExpression at Kotlin line 1344");
        let empty_foo_branch = KeyTree::new(map_of(todo!("translate BinaryExpression at Kotlin line 1345")));
        assert_eq!(tree, tree.filter(todo!("translate BinaryExpression at Kotlin line 1347")));
        assert_eq!(empty_foo_branch, tree.filter(todo!("translate BinaryExpression at Kotlin line 1348")));
        assert_eq!(empty_foo_branch, tree.filter(todo!("translate BinaryExpression at Kotlin line 1349")));
        assert_eq!(empty_foo_branch, tree.filter(todo!("translate BinaryExpression at Kotlin line 1350")));
        assert_eq!(empty_foo_branch, tree.filter(todo!("translate BinaryExpression at Kotlin line 1351")));
        assert_eq!(empty_foo_branch, tree.filter(todo!("translate BinaryExpression at Kotlin line 1352")));
        assert_eq!(roots_only, tree.filter(todo!("translate BinaryExpression at Kotlin line 1353")));
        assert_eq!(roots_only, tree.filter(todo!("translate BinaryExpression at Kotlin line 1354")));
        assert_eq!(roots_only, tree.filter(todo!("translate BinaryExpression at Kotlin line 1355")));
    }

    pub fn or(&self) {
        let tree = KeyTree::todo!("translate CallExpression at Kotlin line 1360");
        let roots_only = KeyTree::todo!("translate CallExpression at Kotlin line 1365");
        let keep_without_children = todo!("translate CallExpression at Kotlin line 1368");
        let empty_foo_branch = KeyTree::new(map_of(todo!("translate BinaryExpression at Kotlin line 1369")));
        assert_eq!(tree, tree.filter(todo!("translate BinaryExpression at Kotlin line 1371")));
        assert_eq!(tree, tree.filter(todo!("translate BinaryExpression at Kotlin line 1372")));
        assert_eq!(tree, tree.filter(todo!("translate BinaryExpression at Kotlin line 1373")));
        assert_eq!(empty_foo_branch, tree.filter(todo!("translate BinaryExpression at Kotlin line 1374")));
        assert_eq!(roots_only, tree.filter(todo!("translate BinaryExpression at Kotlin line 1375")));
        assert_eq!(roots_only, tree.filter(todo!("translate BinaryExpression at Kotlin line 1376")));
        assert_eq!(roots_only, tree.filter(todo!("translate BinaryExpression at Kotlin line 1377")));
        assert_eq!(tree, tree.filter(todo!("translate BinaryExpression at Kotlin line 1378")));
        assert_eq!(tree, tree.filter(todo!("translate BinaryExpression at Kotlin line 1379")));
    }
}

pub struct KeyTreeTest_WrappedIn {

}

impl KeyTreeTest_WrappedIn {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn empty(&self) {
        assert_eq!(KeyTree::todo!("translate CallExpression at Kotlin line 1388"), KeyTree::empty::wrapped_in(foo_type, ObjectEngineResult::Key::new("a".to_owned())));
    }

    pub fn nested(&self) {
        let a = KeyTree::todo!("translate CallExpression at Kotlin line 1397");
        assert_eq!(KeyTree::todo!("translate CallExpression at Kotlin line 1401"), a.wrapped_in(foo_type, ObjectEngineResult::Key::new("a".to_owned())));
    }
}
