// Ported from KeyTreeTest.kt and MatPathTest.kt.
use std::hash::{BuildHasher, RandomState};
use std::sync::Arc;

use serde_json::json;
use FilterResult::{Drop, KeepAndRecurse, KeepWithoutChildren};

use super::{key, key_with, name};
use crate::runtime::execution::object_engine_result::Key;
use crate::runtime::mat::{and, or, DropAll, Fields, FilterResult, KeepAll, KeyTree, KeyTreeFilter, MatPath, Segment};

/// Later entries for the same type are added to it.
pub fn tree<const N: usize>(entries: [(&str, Key, KeyTree); N]) -> KeyTree {
    let mut types = apollo_compiler::collections::IndexMap::<_, Fields>::default();
    for (type_name, key, below) in entries {
        types.entry(name(type_name)).or_default().insert(key, below);
    }
    KeyTree::new(types)
}
/// A tree with one type that has only these fields, and nothing below them.
pub fn leaves(type_name: &str, fields: &[&str]) -> KeyTree {
    let fields = fields.iter().map(|field| (key(field), KeyTree::empty()));
    KeyTree::new([(name(type_name), fields.collect())])
}

/// Reads a tree such as `Foo.x Foo.alias:bar(n=1)[Bar.y Baz]`. A type without a field has none.
pub fn parse_tree(text: &str) -> KeyTree {
    let mut rest = text;
    let tree = parse_entries(&mut rest);
    assert!(rest.is_empty(), "{text}");
    tree
}
fn parse_entries(rest: &mut &str) -> KeyTree {
    let mut types = apollo_compiler::collections::IndexMap::<_, Fields>::default();
    loop {
        *rest = rest.trim_start();
        if rest.is_empty() || rest.starts_with(']') {
            return KeyTree::new(types);
        }
        let fields = types.entry(name(word(rest))).or_default();
        if !eat(rest, '.') {
            continue;
        }
        let first = word(rest);
        let (alias, field) = if eat(rest, ':') { (Some(first), word(rest)) } else { (None, first) };
        let mut arguments = serde_json::Map::new();
        if eat(rest, '(') {
            let (text, after) = rest.split_once(')').unwrap();
            *rest = after;
            for argument in text.split(',') {
                let (name, value) = argument.split_once('=').unwrap();
                arguments.insert(name.into(), serde_json::from_str(value).unwrap());
            }
        }
        let mut below = KeyTree::empty();
        if eat(rest, '[') {
            below = parse_entries(rest);
            assert!(eat(rest, ']'));
        }
        fields.insert(key_with(field, alias, arguments.into()), below);
    }
}
fn word<'a>(rest: &mut &'a str) -> &'a str {
    let end = rest.find(|c: char| !c.is_alphanumeric() && c != '_').unwrap_or(rest.len());
    let (word, after) = rest.split_at(end);
    *rest = after;
    word
}
fn eat(rest: &mut &str, expected: char) -> bool {
    let after = rest.strip_prefix(expected);
    *rest = after.unwrap_or(rest);
    after.is_some()
}
/// Every level has the level below it twice, so this stands for 2^depth leaves.
fn shared_tree(leaf: KeyTree, depth: usize) -> KeyTree {
    (0..depth).fold(leaf, |child, _| tree([("Foo", key("b"), child.clone()), ("Foo", key("c"), child)]))
}

#[test]
fn coverage_is_an_empty_difference() {
    let trees = [
        KeyTree::empty(),
        leaves("Foo", &[]),
        leaves("Bar", &[]),
        leaves("Foo", &["a"]),
        leaves("Foo", &["b"]),
        tree([("Foo", key("b"), leaves("Bar", &["a"]))]),
        tree([("Foo", key("b"), leaves("Bar", &["a", "b"]))]),
        tree([("Foo", key_with("x", Some("first"), json!({ "id": 1 })), KeyTree::empty())]),
        tree([("Foo", key_with("x", Some("second"), json!({ "id": 1 })), KeyTree::empty())]),
        tree([("Foo", key_with("x", Some("first"), json!({ "id": 2 })), KeyTree::empty())]),
    ];
    for requested in &trees {
        for covered in &trees {
            let expected = requested.minus(covered).is_empty();
            assert_eq!(expected, requested.is_covered_by(covered), "{requested:?} by {covered:?}");
        }
    }
    let (child, missing) = (leaves("Bar", &["a"]), leaves("Bar", &["b"]));
    let requested = tree([("Foo", key("b"), child.clone()), ("Foo", key("c"), child.clone())]);
    let covered = tree([("Foo", key("b"), child), ("Foo", key("c"), missing)]);
    assert!(!requested.is_covered_by(&covered) && !covered.is_covered_by(&requested));
}

/// This would not end in time if shared subtrees were visited again and again.
#[test]
fn shared_subtrees_are_visited_once() {
    let deep = |field| shared_tree(leaves("Foo", &[field]), 100);
    let (one, same, other) = (deep("a"), deep("a"), deep("x"));
    assert_eq!(one, same);
    assert_ne!(one, other);
    assert!(one.is_covered_by(&same) && !one.is_covered_by(&other));
    assert!(one.minus(&same).is_empty());
    assert!(one.is_covered_by(&one.plus(&other)) && other.is_covered_by(&one.plus(&other)));
    assert!(one.intersect(&same).same(&one));
    assert!(one.filter(&|_: &_, _: &Key, _| KeepAndRecurse).same(&one));
    assert!(one.without_empty_type_branches().same(&one));
}

#[test]
fn equality() {
    let hasher = RandomState::new();
    let assert_equal = |a: KeyTree, b: KeyTree| {
        assert_eq!(a, b);
        assert_eq!(hasher.hash_one(&a), hasher.hash_one(&b));
    };
    assert_equal(KeyTree::empty(), KeyTree::new([]));
    assert_equal(leaves("Foo", &["a", "b"]), leaves("Foo", &["b", "a"]));
    let shared = leaves("Bar", &["a"]);
    assert_equal(
        tree([("Foo", key("b"), shared.clone()), ("Foo", key("c"), shared)]),
        tree([("Foo", key("b"), leaves("Bar", &["a"])), ("Foo", key("c"), leaves("Bar", &["a"]))]),
    );
    assert_ne!(leaves("Foo", &[]), KeyTree::empty());
    assert_ne!(leaves("Foo", &["a"]), leaves("Bar", &["a"]));
}

#[test]
fn plus() {
    let (a, b) = (leaves("Foo", &["a"]), leaves("Foo", &["b"]));
    assert!(a.plus(&KeyTree::empty()).same(&a) && KeyTree::empty().plus(&a).same(&a) && a.plus(&a).same(&a));
    assert_eq!(leaves("Foo", &["a", "b"]), a.plus(&b));
    assert_eq!(
        tree([("Foo", key("a"), KeyTree::empty()), ("Bar", key("a"), KeyTree::empty())]),
        a.plus(&leaves("Bar", &["a"]))
    );
    let nested = |fields: &[&str]| tree([("Foo", key("x"), leaves("Bar", fields))]);
    assert_eq!(nested(&["a", "b", "c"]), nested(&["a", "b"]).plus(&nested(&["a", "c"])));
    // What is below a field wins over nothing, on either side.
    assert_eq!(nested(&["a"]), nested(&["a"]).plus(&leaves("Foo", &["x"])));
    assert_eq!(nested(&["a"]), leaves("Foo", &["x"]).plus(&nested(&["a"])));
}

#[test]
fn minus() {
    let a = leaves("Foo", &["a"]);
    assert!(a.minus(&a).is_empty() && KeyTree::empty().minus(&a).is_empty());
    assert_eq!(a, a.minus(&KeyTree::empty()));
    assert_eq!(a, leaves("Foo", &["a", "b"]).minus(&leaves("Foo", &["b", "c"])));
    assert_eq!(a, a.minus(&leaves("Bar", &["a"])));
    let x = |alias, arguments| tree([("Foo", key_with("x", alias, arguments), KeyTree::empty())]);
    assert_eq!(x(Some("a"), json!({})), x(Some("a"), json!({})).minus(&x(Some("b"), json!({}))));
    assert_eq!(x(None, json!({ "id": 1 })), x(None, json!({ "id": 1 })).minus(&x(None, json!({ "id": 2 }))));
    let nested = |fields: &[&str]| tree([("Foo", key("x"), leaves("Bar", fields))]);
    assert_eq!(nested(&["b"]), nested(&["a", "b"]).minus(&nested(&["a", "c"])));
}

#[test]
fn intersect() {
    let nested = |fields: &[&str]| tree([("Foo", key("x"), leaves("Bar", fields)), ("Foo", key("a"), KeyTree::empty())]);
    let one = nested(&["a", "b"]);
    assert!(one.intersect(&KeyTree::empty()).is_empty() && KeyTree::empty().intersect(&one).is_empty());
    assert_eq!(nested(&["a"]), one.intersect(&nested(&["a", "c"])));
    assert_eq!(leaves("Foo", &["a"]), one.intersect(&leaves("Foo", &["a"])));
    assert_eq!(KeyTree::empty(), one.intersect(&leaves("Bar", &["a"])));
    assert_eq!(leaves("Foo", &[]), leaves("Foo", &["a"]).intersect(&leaves("Foo", &["b"])));
    // Nothing is copied if the other tree has all of it.
    assert!(one.intersect(&nested(&["a", "b", "c"])).same(&one));
}

/// A subtree that is used twice can meet a different one each time.
#[test]
fn operations_remember_both_sides() {
    let shared = leaves("Bar", &["a", "b"]);
    let left = tree([("Foo", key("b"), shared.clone()), ("Foo", key("c"), shared)]);
    let right = |b: &str, c: &str| tree([("Foo", key("b"), leaves("Bar", &[b])), ("Foo", key("c"), leaves("Bar", &[c]))]);
    let below = |tree: KeyTree, field| tree.subtree_for_key("Foo", &key(field));

    let union = left.plus(&right("c", "a"));
    assert_eq!(leaves("Bar", &["a", "b", "c"]), below(union.clone(), "b"));
    assert_eq!(leaves("Bar", &["a", "b"]), below(union, "c"));
    assert_eq!(right("b", "a"), left.minus(&right("a", "b")));
    assert_eq!(right("a", "b"), left.intersect(&right("a", "b")));
}

#[test]
fn lookups() {
    let selected = key_with("x", Some("b"), json!({ "id": 2 }));
    let other = key_with("x", Some("a"), json!({ "id": 1 }));
    let found = tree([("Foo", other, leaves("Bar", &["a"])), ("Foo", selected.clone(), leaves("Bar", &["c"]))]);
    assert_eq!(leaves("Bar", &["c"]), found.subtree_for_key("Foo", &selected));
    assert!(found.contains_key("Foo", &selected) && !found.contains_key("Bar", &selected));
    for different in [key_with("x", Some("c"), json!({ "id": 2 })), key_with("x", Some("b"), json!({ "id": 1 }))] {
        assert!(!found.contains_key("Foo", &different));
        assert!(found.subtree_for_key("Foo", &different).is_empty());
    }
    let response_keys: Vec<_> = found.response_keys_for_type("Foo").into_iter().collect();
    assert_eq!(response_keys, ["a", "b"]);
    assert!(KeyTree::empty().response_keys_for_type("Foo").is_empty());
    assert_eq!(found, tree([("Foo", key("a"), found.clone())]).subtree_for_key("Foo", &key("a")));
    assert_eq!(tree([("Foo", key("a"), found.clone())]), found.wrapped_in(name("Foo"), key("a")));
}

#[test]
fn paths() {
    let root = MatPath::root(name("Foo"));
    assert_eq!(*root.terminal_type(), "Foo");
    let below = leaves("Bar", &["a"]);
    let tree = tree([("Foo", key("b"), below.clone())]);
    let segment = |object_type, field, indices| Segment { object_type: name(object_type), key: key(field), indices };
    let path = MatPath { segments: vec![segment("Bar", "b", vec![1, 2])], ..root.clone() };
    assert_eq!(*path.terminal_type(), "Bar");
    assert!(tree.subtree_at(&root).same(&tree) && tree.subtree_at(&path).same(&below));
    let missing = MatPath { segments: vec![segment("Bar", "c", vec![])], ..root };
    assert!(tree.subtree_at(&missing).is_empty());
}

fn drop_a(_: &apollo_compiler::Name, key: &Key, _: bool) -> FilterResult {
    if *key.name() == "a" {
        Drop
    } else {
        KeepAndRecurse
    }
}

#[test]
fn filter() {
    let nested = |fields: &[&str]| tree([("Foo", key("b"), leaves("Bar", fields))]);
    assert!(KeyTree::empty().filter(&DropAll).is_empty());
    assert_eq!(leaves("Foo", &["b"]), leaves("Foo", &["a", "b"]).filter(&drop_a));
    assert_eq!(leaves("Foo", &[]), leaves("Foo", &["a", "b"]).filter(&DropAll));
    assert_eq!(nested(&[]), nested(&["a"]).filter(&drop_a));
    assert_eq!(nested(&["b"]), nested(&["a", "b"]).filter(&drop_a));
    assert_eq!(leaves("Foo", &[]), tree([("Foo", key("a"), leaves("Bar", &["c"]))]).filter(&drop_a));

    let both = tree([("Foo", key("b"), leaves("Bar", &["a", "b"])), ("Foo", key("c"), leaves("Bar", &["a", "b"]))]);
    let stop_at_b = |_: &apollo_compiler::Name, key: &Key, top_level: bool| match top_level && *key.name() == "b" {
        true => KeepWithoutChildren,
        false => KeepAndRecurse,
    };
    let stopped = |below| tree([("Foo", key("b"), KeyTree::empty()), ("Foo", key("c"), below)]);
    assert_eq!(stopped(leaves("Bar", &["a", "b"])), both.filter(&stop_at_b));
    assert_eq!(stopped(leaves("Bar", &["b"])), both.filter(&*and(Arc::new(drop_a), Arc::new(stop_at_b))));
}

#[test]
fn filter_shares_what_stays() {
    let found = tree([("Foo", key("a"), KeyTree::empty()), ("Foo", key("b"), leaves("Bar", &["a", "b"]))]);
    assert!(found.filter(&KeepAll).same(&found));
    let keep = |_: &apollo_compiler::Name, _: &Key, _: bool| KeepAndRecurse;
    assert!(found.filter(&keep).same(&found));
    let drop_top_a = |_: &apollo_compiler::Name, key: &Key, top: bool| match top && *key.name() == "a" {
        true => Drop,
        false => KeepAndRecurse,
    };
    let filtered = found.filter(&drop_top_a);
    assert!(!filtered.contains_key("Foo", &key("a")));
    assert!(filtered.subtree_for_key("Foo", &key("b")).same(&found.subtree_for_key("Foo", &key("b"))));
    let leaf = leaves("Foo", &["a"]);
    assert!(leaf.filter(&|_: &_, _: &Key, _| KeepWithoutChildren).same(&leaf));
}

#[test]
fn combined_filters() {
    let constant = |result| -> Arc<dyn KeyTreeFilter> { Arc::new(move |_: &_, _: &Key, _| result) };
    let results = [Drop, KeepWithoutChildren, KeepAndRecurse];
    for left in results {
        for right in results {
            let apply = |filter: Arc<dyn KeyTreeFilter>| filter.apply(&name("Foo"), &key("a"), true);
            assert_eq!(left.min(right), apply(and(constant(left), constant(right))));
            assert_eq!(left.max(right), apply(or(constant(left), constant(right))));
        }
    }
}

#[test]
fn without_empty_type_branches() {
    assert!(KeyTree::empty().without_empty_type_branches().is_empty());
    assert!(leaves("Foo", &[]).without_empty_type_branches().is_empty());
    assert_eq!(leaves("Bar", &["a"]), leaves("Foo", &[]).plus(&leaves("Bar", &["a"])).without_empty_type_branches());

    let kept = leaves("Bar", &["a"]);
    let deep = tree([("Bar", key("a"), leaves("Foo", &[]))]);
    let found = tree([
        ("Foo", key("b"), kept.clone()),
        ("Foo", key("c"), leaves("Bar", &[])),
        ("Foo", key("x"), deep),
    ]);
    let pruned = found.without_empty_type_branches();
    let expected = [("Foo", key("b"), kept.clone()), ("Foo", key("c"), KeyTree::empty()), ("Foo", key("x"), kept.clone())];
    assert_eq!(tree(expected), pruned);
    assert!(pruned.subtree_for_key("Foo", &key("b")).same(&kept));
    assert!(pruned.same(&found.without_empty_type_branches()) && pruned.same(&pruned.without_empty_type_branches()));
}

#[test]
fn debug_shows_the_first_level() {
    let result = key_with("c", Some("result"), json!({ "a": 1 }));
    let found = tree([
        ("Foo", key("a"), KeyTree::empty()),
        ("Foo", result, leaves("Bar", &["b"])),
        ("Bar", key("a"), KeyTree::empty()),
    ]);
    assert_eq!("KeyTree(Foo={a, result}, Bar={a})", format!("{found:?}"));
    assert_eq!("KeyTree()", format!("{:?}", KeyTree::empty()));
    assert_eq!("KeyTree(Foo={})", format!("{:?}", leaves("Foo", &[])));
}
