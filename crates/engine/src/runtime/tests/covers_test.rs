// Ported from CoversTest.kt.
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

use serde_json::json;

use super::{schema, select};
use crate::api::engine_selection_set::EngineSelectionSet;
use crate::runtime::select::covers;

#[track_caller]
fn assert_covers(expected: bool, sdl: &str, selected: (&str, &str), required: (&str, &str)) {
    let schema = schema(sdl);
    let selected = select(&schema, selected.0, selected.1, json!({}));
    let required = select(&schema, required.0, required.1, json!({}));
    assert_eq!(expected, covers(&selected, &required, &[], &[], &AtomicUsize::new(0)).unwrap());
}

const FOO: &str = "type Test { foo: Foo bar: String } type Foo { a: String b: String }";
const DEEP: &str = "type Test { a: A } type A { b: B } type B { c: C } type C { x: Int y: Int z: Int }";

#[test]
fn nested() {
    assert_covers(true, FOO, ("Test", "foo { a b } bar"), ("Test", "foo { a }"));
    assert_covers(false, FOO, ("Test", "foo { a }"), ("Test", "foo { a b }"));
    assert_covers(false, FOO, ("Test", "foo { a }"), ("Test", "foo { b }"));
    assert_covers(true, DEEP, ("Test", "a { b { c { x y } } }"), ("Test", "a { b { c { x } } }"));
    assert_covers(false, DEEP, ("Test", "a { b { c { x y } } }"), ("Test", "a { b { c { z } } }"));
}

/// Each level doubles the work. If it takes too long to find out, the answer is no.
#[test]
fn deep_selections_on_interfaces_end() {
    const ITEMS: &str = "type Test { item: Item } interface Item { parent: Item name: String }
        type A implements Item { parent: Item name: String } type B implements Item { parent: Item name: String }";
    let nested = |levels: usize| format!("item {{ {} name {}", "parent { ".repeat(levels), "} ".repeat(levels + 1));
    for (levels, expected) in [(5, true), (40, false)] {
        assert_covers(expected, ITEMS, ("Test", &nested(levels)), ("Test", &nested(levels)));
    }
}

/// The aliases of one node are compared with each other, so all comparisons of a request count together.
#[test]
fn comparisons_count_together() {
    let schema = schema(FOO);
    let [selected, required] = [(); 2].map(|()| select(&schema, "Test", "foo { a b } bar", json!({})));
    let comparisons = AtomicUsize::new(0);
    let shared = || covers(&selected, &required, &[], &[], &comparisons).unwrap();
    assert!(shared());
    comparisons.store(1_000_000, Relaxed);
    assert!(!shared());
}

#[test]
fn response_keys_and_directives() {
    assert_covers(false, FOO, ("Test", "aliased: foo { a }"), ("Test", "foo { a }"));
    assert_covers(true, FOO, ("Test", "foo { a }"), ("Test", "foo { a b @skip(if: true) }"));
}

#[test]
fn arguments() {
    let sdl = "type Test { foo(factor: Int): Foo } type Foo { a: String }";
    assert_covers(false, sdl, ("Test", "foo(factor: 1) { a }"), ("Test", "foo(factor: 2) { a }"));
    let sdl = "interface HasFoo { foo: Foo }
        type Test implements HasFoo { foo(factor: Int = 2): Foo }
        type Foo { a: String }";
    assert_covers(true, sdl, ("HasFoo", "foo { a }"), ("Test", "foo(factor: 2) { a }"));
}

#[test]
fn fragments() {
    let sdl = "interface HasFooA { foo: Foo }
        interface HasFooB { foo: Foo }
        type Test implements HasFooA & HasFooB { foo: Foo }
        type Foo { a: String b: String }";
    let selected = "... on HasFooA { foo { a } } ... on HasFooB { foo { b } }";
    assert_covers(true, sdl, ("Test", selected), ("Test", "foo { a b }"));
    let selected = "fragment FooFields on Foo { a b } fragment Main on Test { foo { ...FooFields } }";
    assert_covers(true, FOO, ("Test", selected), ("Test", "foo { a }"));
}

#[test]
fn related_types() {
    let covariant = "interface Parent { child: Child }
        interface Child { value: String }
        type ParentImpl implements Parent { child: ChildA }
        type ChildA implements Child { value: String }";
    assert_covers(true, covariant, ("ParentImpl", "child { value }"), ("Parent", "child { value }"));

    let sdl = "interface Entity { id: ID! }
        interface HasFoo { foo: Foo }
        type Test implements Entity & HasFoo { id: ID! foo: Foo bar: String }
        type Foo { a: String }";
    assert_covers(true, sdl, ("Entity", "... on HasFoo { foo { a } }"), ("Test", "foo { a }"));
    assert_covers(true, sdl, ("Entity", "... on Test { bar }"), ("Test", "bar"));
    assert_covers(true, sdl, ("Test", "... on Entity { id }"), ("Test", "id"));

    let items = "type Test { item: Item }
        interface Item { value: String }
        type ItemA implements Item { value: String }
        type ItemB implements Item { value: String }";
    assert_covers(true, items, ("Test", "item { value }"), ("Test", "item { ... on ItemA { value } }"));
}

#[test]
fn projected() {
    let sdl = "interface Entity { id: ID! }
        type Test implements Entity { id: ID! foo: Foo }
        type Foo { a: String }";
    let schema = schema(sdl);
    let entity = select(&schema, "Entity", "id ... on Test { foo { a } }", json!({}));
    let projected = entity.selection_set_for_type("Test").unwrap();
    let required = select(&schema, "Test", "foo { a }", json!({}));
    assert!(covers(&*projected, &required, &[], &[], &AtomicUsize::new(0)).unwrap());
    assert!(covers(&required, &required, &[], &[], &AtomicUsize::new(0)).unwrap());
}

/// Not in upstream's tests.
#[test]
fn implicit_fields() {
    let schema = schema(FOO);
    let selected = select(&schema, "Test", "foo { a }", json!({}));
    let check = |required, implicit: &[&str], top_level: &[&str]| {
        covers(&selected, &select(&schema, "Test", required, json!({})), implicit, top_level, &AtomicUsize::new(0))
            .unwrap()
    };
    assert!(!check("bar", &[], &[]));
    assert!(check("bar", &["bar"], &[]));
    assert!(check("bar", &[], &["bar"]));
    assert!(check("foo { b }", &["b"], &[]));
    assert!(!check("foo { b }", &[], &["b"]));
}

/// Ported from NodeDataLoaderTest.kt. Every node knows its ID, and every object its type.
#[test]
fn fields_that_are_always_known() {
    let sdl = "type Query { x: Int } type Test { id: ID! foo: Foo } type Foo { id: ID! a: String }";
    let schema = schema(sdl);
    let selected = select(&schema, "Test", "foo { a }", json!({}));
    for (expected, required) in [
        (true, "id"),
        (true, "nodeId: id"),
        (true, "__typename"),
        (true, "nodeType: __typename"),
        (true, "foo { __typename }"),
        (true, "foo { fooType: __typename }"),
        (false, "foo { id }"),
        (false, "foo { key: id }"),
    ] {
        let selections = select(&schema, "Test", required, json!({}));
        assert_eq!(
            expected,
            covers(&selected, &selections, &["__typename"], &["id"], &AtomicUsize::new(0)).unwrap(),
            "{required}"
        );
    }
}
