// Ported from EngineSelectionSetImplTest.kt. Cases of the same method share a test.
use cortenql_errors::throwable::{IllegalArgumentException, Throwable};
use cortenql_graphql::ast_node::parse_document;
use cortenql_graphql::parsed_selections::FragmentDefinitions;
use serde_json::json;

use super::{failure, map, schema, select, selection, type_fields};
use crate::api::engine_schema::EngineSchema;
use crate::api::engine_selection_set::EngineSelectionSet;
use crate::api::selections_parser::parse_selections;
use crate::runtime::select::EngineSelectionSetImpl;

pub const SDL: &str = "
    type Struct { int: Int }
    enum Bar { A }
    type Foo implements Node { id: ID! int: Int foo: Foo bar: Bar struct: Struct }
    union FooOrStruct = Foo | Struct
    union FooUnion = Foo
    type Baz implements Node { id: ID! }";

fn mk(type_name: &str, selections: &str) -> EngineSelectionSetImpl {
    mk_vars(type_name, selections, json!({}))
}
fn mk_vars(type_name: &str, selections: &str, variables: serde_json::Value) -> EngineSelectionSetImpl {
    select(&schema(SDL), type_name, selections, variables)
}
fn mk_sdl(type_name: &str, selections: &str, sdl: &str) -> EngineSelectionSetImpl {
    select(&schema(sdl), type_name, selections, json!({}))
}

fn try_create(type_name: &str, selections: &str, keep_fragments: bool) -> Result<EngineSelectionSetImpl, Throwable> {
    let mut parsed = parse_selections(type_name, selections).unwrap();
    if !keep_fragments {
        parsed.fragments = FragmentDefinitions::default();
    }
    EngineSelectionSetImpl::create(parsed, map(json!({})), schema(SDL))
}

/// Compares the selections as syntax, so layout does not matter.
#[track_caller]
fn assert_prints(expected: &str, selections: &dyn EngineSelectionSet) {
    let wrap = |text: &str| parse_document(&format!("{{ __typename {text} }}")).unwrap().to_string();
    assert_eq!(wrap(expected), wrap(&selections.print_as_field_set().unwrap()));
}

#[test]
fn create() {
    let cases: [(&str, &str, &[&str]); 12] = [
        ("Foo", "id", &["id"]),
        ("Foo", "id foo { int }", &["foo", "id"]),
        ("Foo", "a: id, b: id", &["id"]),
        ("Node", "id @skip(if:true)", &[]),
        ("Node", "id ... on Foo { int } ... on Baz { __typename }", &["id"]),
        ("Foo", "... on Foo { ... on Node { id ... on Foo { int } } }", &["id", "int"]),
        ("Node", "... on Node { id }", &["id"]),
        ("Node", "... on Node @skip(if:true) { id }", &[]),
        ("Node", "... { id }", &["id"]),
        ("Node", "... @skip(if:true) { id }", &[]),
        ("Foo", "... @skip(if:$v) { ... @include(if:$v) { id } }", &[]),
        ("Foo", "... on Node { ... on Baz { id } }", &[]),
    ];
    for (type_name, selections, expected) in cases {
        assert_eq!(expected, type_fields(&mk(type_name, selections)), "{selections}");
    }
}

#[test]
fn create_with_variables() {
    let cases = [("skip", true, 0), ("skip", false, 1), ("include", true, 1), ("include", false, 0)];
    for (directive, value, expected) in cases {
        let selections = format!("id @{directive}(if:$v)");
        assert_eq!(expected, type_fields(&mk_vars("Foo", &selections, json!({ "v": value }))).len());
        assert_eq!(1, type_fields(&mk("Foo", &selections)).len());
    }
}

#[test]
fn create_fails_for_bad_fragments() {
    let cyclic = "fragment A on Node { ... B } fragment B on Node { ... A } fragment Main on Node { ... A }";
    failure::<IllegalArgumentException>(try_create("Node", cyclic, true).map(|_| ()));
    failure::<IllegalArgumentException>(try_create("Node", "... MissingFragment", true).map(|_| ()));
    let active = "fragment Main on Foo { id ... FooFrag } fragment FooFrag on Foo { int }";
    failure::<IllegalArgumentException>(try_create("Foo", active, false).map(|_| ()));
    failure::<IllegalArgumentException>(try_create("ID", "id", true).map(|_| ()));
}

/// Unused fragments may have been removed from the document.
#[test]
fn create_ignores_missing_fragments_in_dropped_selections() {
    for dropped in ["... on Foo @skip(if:true) { ... FooFrag }", "... FooFrag @skip(if:true)"] {
        let text = format!("fragment Main on Foo {{ id {dropped} }} fragment FooFrag on Foo {{ int }}");
        assert_eq!(vec!["id"], type_fields(&try_create("Foo", &text, false).unwrap()));
    }
}

/// Upstream never ends here. Validation rejects such documents before they get this far.
#[test]
fn create_ends_for_dropped_cyclic_fragments() {
    let text = "fragment A on Foo { id ... A } fragment Main on Foo { int ... A @skip(if:true) }";
    let created = try_create("Foo", text, true).unwrap();
    assert!(created.conditionally_excluded_result_keys().contains("id"));
}

#[test]
fn add_variables() {
    let unused = mk("Foo", "id");
    let added = unused.add_variables(&map(json!({ "var": true }))).unwrap();
    assert_eq!(unused.selections(), added.selections());
    let fragment = "fragment Main on Foo { ...Frag @skip(if:$var) } fragment Frag on Foo { id }";
    for selections in ["id @skip(if:$var)", "... @skip(if:$var) { id }", fragment] {
        assert!(mk("Foo", selections).add_variables(&map(json!({ "var": true }))).unwrap().is_empty());
    }
    let error = failure::<IllegalArgumentException>(added.add_variables(&map(json!({ "var": 1 }))));
    assert_eq!("cannot rebind variable with key var", (*error).to_string());
}

const QUERY: &str = "extend type Query { x: Int q: Query }";

#[test]
fn to_selection_set() {
    let cases = [
        ("x @skip(if:true)", ""),
        ("x q { x @skip(if:true) }", "... on Query { x }"),
        ("x @skip(if:$skipIf)", "... on Query { x @skip(if: $skipIf) }"),
        ("q @skip(if: $var) { a: x b: x @include(if: $var) }", "... on Query { q @skip(if: $var) { a: x } }"),
        (
            "fragment Main on Query { x q { a:x ... F1 } }
             fragment F1 on Query { b:x, ... F2 }
             fragment F2 on Query { c:x }",
            "... on Query { x q { a: x ... on Query { b: x ... on Query { c: x } } } }",
        ),
    ];
    for (selections, expected) in cases {
        assert_prints(expected, &select(&schema(QUERY), "Query", selections, json!({})));
    }
    // Bound variables are kept too.
    let bound = select(&schema(QUERY), "Query", "x @skip(if:$var)", json!({ "var": false }));
    assert_eq!("... on Query { x @skip(if: $var) }", bound.print_as_field_set().unwrap());
    assert_eq!("", select(&schema(QUERY), "Query", "x @skip(if:true)", json!({})).print_as_field_set().unwrap());
}

#[track_caller]
fn assert_fields(selections: &dyn EngineSelectionSet, expected: &[(&str, &str, bool)]) {
    for (type_name, field, is_selected) in expected {
        assert_eq!(*is_selected, selections.contains_field(type_name, field).unwrap(), "{type_name}.{field}");
    }
}

#[test]
fn contains_field() {
    assert_fields(&mk("Foo", "id"), &[("Foo", "id", true), ("Foo", "int", false)]);
    assert_fields(
        &mk("FooOrStruct", "__typename ... on Foo { id } ... on Struct { int }"),
        &[
            ("FooOrStruct", "__typename", true),
            ("Foo", "id", true),
            ("Foo", "int", false),
            ("Foo", "__typename", true),
            ("Struct", "int", true),
            ("Struct", "__typename", true),
        ],
    );
    assert_fields(
        &mk("Node", "id ... on Foo { bar } ... on Baz { __typename }"),
        &[
            ("Node", "id", true),
            ("Foo", "bar", true),
            ("Foo", "id", true),
            ("Baz", "__typename", true),
            ("Baz", "id", true),
        ],
    );
    assert_fields(&mk("Node", "... on Foo { ... { int } }"), &[("Foo", "int", true), ("Node", "int", false)]);
    assert_fields(
        &mk("Node", "... on Baz { ... on Node { id } }"),
        &[("Node", "id", true), ("Baz", "id", true), ("Foo", "id", false)],
    );
}

#[test]
fn contains_field_after_projection() {
    let expected = [("Node", "id", true), ("Foo", "id", true), ("Foo", "bar", true), ("Foo", "__typename", false)];
    let node = mk("Node", "id ... on Foo { bar }");
    assert_fields(&node, &expected);
    let foo = node.selection_set_for_type("Foo").unwrap();
    assert_fields(&*foo, &expected);
    assert_fields(&*foo.selection_set_for_type("Node").unwrap(), &expected);

    let sibling = mk("Foo", "id bar").selection_set_for_type("Node").unwrap().selection_set_for_type("Baz").unwrap();
    assert!(sibling.is_empty());
}

#[test]
fn contains_selection() {
    let sdl = "extend type Query { x: Int }
        interface Iface { x: Int }
        type Foo implements Iface { x: Int, y: Int }";
    let cases: [(&str, &str, &str, &str, bool); 8] = [
        ("Query", "__typename @skip(if:true)", "Query", "x", false),
        ("Query", "__typename @skip(if:true)", "Query", "alias", false),
        ("Query", "x", "Query", "x", true),
        ("Query", "x", "Query", "a", false),
        ("Query", "a:x", "Query", "x", false),
        ("Query", "a:x", "Query", "a", true),
        ("Iface", "a:x, ... on Foo {b:y}", "Iface", "a", true),
        ("Iface", "a:x, ... on Foo {b:y}", "Foo", "b", true),
    ];
    for (type_name, selections, on, name, expected) in cases {
        assert_eq!(expected, mk_sdl(type_name, selections, sdl).contains_selection(on, name).unwrap(), "{selections}");
    }
}

#[test]
fn field_directives_of_selection() {
    let sdl = "extend type Query { x: Int } directive @testDirective(flag: Boolean!, label: String) on FIELD";
    let text = r#"alias: x @testDirective(flag: $flag, label: "ok")"#;
    let selections = select(&schema(sdl), "Query", text, json!({ "flag": true }));
    let directives = selections.field_directives_of_selection("Query", "alias").unwrap().unwrap();
    assert!(directives.has_directive("testDirective", None).unwrap());
    let accepts = |expected: serde_json::Value| {
        directives.has_directive("testDirective", Some(&move |args| *args == map(expected.clone()))).unwrap()
    };
    assert!(accepts(json!({ "flag": true, "label": "ok" })));
    assert!(!accepts(json!({ "flag": false, "label": "ok" })));
    assert!(!directives.has_directive("missingDirective", None).unwrap());
    assert!(selections.field_directives_of_selection("Query", "x").unwrap().is_none());
}

#[test]
fn plus() {
    let add = |type_name: &str, added: &str, fragment: &str| {
        let text = format!("fragment Main on {type_name} {{ __typename @skip(if:true) }} {fragment}");
        let added = parse_selections(type_name, added).unwrap().selections;
        select(&schema(SDL), type_name, &text, json!({})).plus(&added).unwrap()
    };
    let none: Vec<&str> = Vec::new();
    for (type_name, added) in
        [("Node", "id"), ("Node", "... on Node { id }"), ("Node", "... { id }"), ("Foo", "... on Node { id }")]
    {
        assert_eq!(vec!["id"], type_fields(&add(type_name, added, "")));
    }
    assert_eq!(vec!["__typename"], type_fields(&add("Foo", "... on FooOrStruct { __typename }", "")));
    for type_name in ["FooOrStruct", "Node"] {
        let inline = add(type_name, "... on Foo { id }", "");
        let spread = add(type_name, "... Frag", "fragment Frag on Foo { id }");
        for added in [inline, spread] {
            assert_eq!(none, type_fields(&added));
            assert_eq!(vec!["id"], type_fields(&*added.selection_set_for_type("Foo").unwrap()));
        }
    }
    for type_name in ["Node", "Foo"] {
        assert_eq!(vec!["id"], type_fields(&add(type_name, "... Frag", "fragment Frag on Node { id }")));
    }
    // What was found before does not hide what is added.
    let without = select(&schema(SDL), "Node", "__typename", json!({}));
    assert!(!without.contains_selection("Node", "other").unwrap());
    let with = without.plus(&parse_selections("Node", "other: id").unwrap().selections).unwrap();
    assert!(with.contains_selection("Node", "other").unwrap());
    let empty = select(&schema(SDL), "Node", "__typename @skip(if:true)", json!({}));
    assert!(empty.is_equal(&empty.plus(&[]).unwrap()));
}

#[track_caller]
fn assert_requests(selections: &dyn EngineSelectionSet, expected: &[(&str, bool)]) {
    for (type_name, is_requested) in expected {
        assert_eq!(*is_requested, selections.requests_type(type_name).unwrap(), "{type_name}");
    }
}

#[test]
fn requests_type() {
    let skipped = "__typename @skip(if:true)";
    assert_requests(&mk("Foo", "int"), &[("Foo", true), ("FooUnion", true), ("FooOrStruct", true), ("Struct", false)]);
    assert_requests(&mk("Foo", "int"), &[("Node", true), ("Baz", false)]);
    assert_requests(&mk("Foo", skipped), &[("Foo", true), ("Node", true)]);
    assert_requests(&mk("FooOrStruct", "... on Foo { int }"), &[("Foo", true), ("Struct", false)]);
    assert_requests(&mk("Node", "... on Foo { int }"), &[("Node", true), ("Foo", true), ("Baz", false)]);

    let expected = [("Node", true), ("Foo", true), ("Baz", false)];
    let node = mk("Foo", "__typename").selection_set_for_type("Node").unwrap();
    assert_requests(&*node, &expected);
    assert_requests(&*node.selection_set_for_type("Foo").unwrap(), &expected);

    for skip in [true, false] {
        let text = "... { ... { ... { ... on Foo { id @skip(if:$skipIf) } } } }";
        assert_requests(&mk_vars("Node", text, json!({ "skipIf": skip })), &[("Foo", true)]);
    }
    let projected = mk("Node", skipped).selection_set_for_type("Foo").unwrap();
    assert_requests(&*projected, &[("Node", true), ("Foo", false)]);
    let below = mk("Foo", skipped).selection_set_for_field("Foo", "struct").unwrap();
    assert_requests(&*below, &[("Foo", false), ("Struct", false)]);
}

#[test]
fn is_empty() {
    for selections in [
        "id @skip(if:$v)",
        "... on Node @skip(if:$v) { __typename }",
        "... on Node { __typename @skip(if:$v) }",
        "fragment Frag on Foo { __typename } fragment Main on Node { ... Frag @skip(if:$v) }",
        "fragment Frag on Foo { __typename @skip(if:$v) } fragment Main on Node { ... Frag }",
    ] {
        assert!(!mk_vars("Node", selections, json!({ "v": false })).is_empty());
        assert!(mk_vars("Node", selections, json!({ "v": true })).is_empty());
    }
}

#[test]
fn is_transitively_empty() {
    for selections in [
        "foo { __typename @skip(if:$v) }",
        "foo { ... on Foo @skip(if:$v) { __typename } }",
        "fragment Frag on Foo { __typename } fragment Main on Foo { foo { ... Frag @skip(if:$v) } }",
        "fragment Frag on Foo { __typename @skip(if:$v) } fragment Main on Foo { foo { ... Frag } }",
        "foo { ... on Node { ... on Foo { __typename @skip(if:$v) } } }",
    ] {
        assert!(!mk_vars("Foo", selections, json!({ "v": false })).is_transitively_empty().unwrap());
        assert!(mk_vars("Foo", selections, json!({ "v": true })).is_transitively_empty().unwrap());
    }
    assert!(!mk("Query", r#"__type(name:"Foo") { __typename }"#).is_transitively_empty().unwrap());
    assert!(mk("Query", r#"__type(name:"Foo") { __typename @skip(if:true) }"#).is_transitively_empty().unwrap());

    let sdl = "type Bar { x: Int } type Container implements Node { id: ID!, bar: Bar! }";
    let non_null = mk_sdl("Node", "... on Container { bar { x @skip(if:true) } }", sdl);
    assert!(non_null.is_transitively_empty().unwrap());
    assert!(non_null.selection_set_for_type("Container").unwrap().is_transitively_empty().unwrap());
}

#[track_caller]
fn assert_below_field(selections: &dyn EngineSelectionSet, type_name: &str, field: &str, expected: &[&str]) {
    assert_eq!(expected, type_fields(&*selections.selection_set_for_field(type_name, field).unwrap()));
}

#[test]
fn selection_set_for_field() {
    let skipped = mk("Foo", "__typename @skip(if:true)");
    assert_below_field(&skipped, "Foo", "foo", &[]);
    for field in ["__typename", "int", "bar", "unknown"] {
        failure::<IllegalArgumentException>(skipped.selection_set_for_field("Foo", field));
    }
    assert_below_field(&mk("Foo", "foo { int }"), "Foo", "foo", &["int"]);
    assert_below_field(&mk("Foo", "s1:foo { int } s2:foo { id }"), "Foo", "foo", &["id", "int"]);
    let member = mk("FooOrStruct", "__typename ... on Foo { struct { int } }");
    assert_below_field(&member, "Foo", "struct", &["int"]);
    assert_below_field(&mk("Node", "... on Foo { struct { int } }"), "Foo", "struct", &["int"]);
    let fragments = "fragment FooFrag on Foo { foo { id } }
        fragment Main on Node { ... on Foo { foo { int } } ... on Foo { foo { bar } } ... FooFrag }";
    assert_below_field(&mk("Node", fragments), "Foo", "foo", &["bar", "id", "int"]);
    assert_below_field(&mk("Node", "... { ... { ... on Foo { foo { bar } } } }"), "Foo", "foo", &["bar"]);
    assert_below_field(&mk("Query", r#"__type(name:"Foo") { __typename }"#), "Query", "__type", &["__typename"]);

    let nested = mk("Foo", "id foo { int foo { bar } }").selection_set_for_field("Foo", "foo").unwrap();
    assert_eq!(vec!["foo", "int"], type_fields(&*nested));
    assert_below_field(&*nested, "Foo", "foo", &["bar"]);

    let unrelated = "type Bar { x: Int } type Foo { bar: Bar } type Foo2 { bar: Bar }";
    failure::<IllegalArgumentException>(mk_sdl("Foo", "bar { x }", unrelated).selection_set_for_field("Foo2", "bar"));
}

#[test]
fn selection_set_for_field_on_interfaces() {
    let sdl = "extend interface Node { bar: Bar }
        type Foo implements Node { id: ID!, bar: Bar }
        type Bar { x: Int, y: Int }";
    assert_below_field(&mk_sdl("Node", "... on Foo { bar { x } }", sdl), "Node", "bar", &[]);
    let merged = mk_sdl("Node", "bar { x } ... on Foo { bar { y } }", sdl);
    assert_below_field(&merged, "Node", "bar", &["x"]);
    assert_below_field(&merged, "Foo", "bar", &["x", "y"]);

    // Neither interface implements the other, but Foo implements both.
    let sdl = "type Bar { int: Int }
        interface HasBar { bar: Bar }
        type Foo implements Node & HasBar { id: ID!, bar: Bar }";
    let abstract_spread = mk_sdl("Node", "... on HasBar { bar { int } }", sdl);
    assert_below_field(&abstract_spread, "Foo", "bar", &["int"]);
    assert_below_field(&abstract_spread, "HasBar", "bar", &["int"]);
}

#[test]
fn selection_set_for_selection() {
    let sdl = "extend type Query { x: Int, y: Int, q: Query }";
    let has = |selections: &dyn EngineSelectionSet, name: &str| selections.contains_selection("Query", name).unwrap();
    let skipped = mk_sdl("Query", "x @skip(if:true)", sdl);
    failure::<IllegalArgumentException>(skipped.selection_set_for_selection("Query", "q"));
    failure::<IllegalArgumentException>(mk_sdl("Query", "x", sdl).selection_set_for_selection("Query", "x"));
    for (selections, name, selected) in
        [("q { x }, u:q { y }", "q", "x"), ("a:q { x }, b:q { y }", "a", "x"), ("a:q { x }, b:q { y }", "b", "y")]
    {
        let below = mk_sdl("Query", selections, sdl).selection_set_for_selection("Query", name).unwrap();
        for other in ["x", "y", "a", "b"] {
            assert_eq!(other == selected, has(&*below, other));
        }
    }
    let introspection = mk("Query", r#"a:__type(name:"Foo") { __typename }"#);
    assert_eq!(vec!["__typename"], type_fields(&*introspection.selection_set_for_selection("Query", "a").unwrap()));
    let widening = mk("Foo", "foo { ... on Node { id } }").selection_set_for_selection("Foo", "foo").unwrap();
    assert_fields(&*widening, &[("Node", "id", true), ("Foo", "id", true), ("Baz", "id", false)]);
}

#[test]
fn selection_set_for_selection_on_interfaces() {
    let sdl = "interface Iface { x: Iface } type Foo implements Iface { x: Iface, y: Iface }";
    let check = |selections: &str, (on, name): (&str, &str), expected: &[(&str, bool)]| {
        let below = mk_sdl("Iface", selections, sdl).selection_set_for_selection(on, name).unwrap();
        for (selected, is_selected) in expected {
            assert_eq!(*is_selected, below.contains_selection("Iface", selected).unwrap(), "{selected}");
        }
    };
    let aliased = "a:x { aa:__typename }, ... on Foo { b:y { bb:__typename } }";
    check(aliased, ("Foo", "b"), &[("bb", true), ("__typename", false)]);
    check(aliased, ("Iface", "a"), &[("aa", true), ("__typename", false)]);
    let merged = "x {a: __typename}, ... on Foo { x {b: __typename }}";
    check(merged, ("Foo", "x"), &[("a", true), ("b", true)]);
    check(merged, ("Iface", "x"), &[("a", true), ("b", false)]);
}

#[test]
fn selection_set_for_type() {
    let cases: [(&str, &str, &str, &[&str]); 17] = [
        ("Foo", "int", "Foo", &["int"]),
        ("FooOrStruct", "__typename ... on Foo { id }", "Foo", &["__typename", "id"]),
        ("FooOrStruct", "__typename ... on Foo { id }", "Struct", &["__typename"]),
        ("Node", "id ... on Foo { int }", "Foo", &["id", "int"]),
        ("Node", "id ... on Foo { int }", "Baz", &["id"]),
        ("Node", "... on Baz { ... on Node { id } }", "Node", &["id"]),
        ("Node", "... on Baz { ... on Node { id } }", "Baz", &["id"]),
        ("Node", "... on Baz { ... on Node { id } }", "Foo", &[]),
        ("Node", "fragment Main on Node { ... on Baz { ...F } } fragment F on Node { id }", "Node", &["id"]),
        ("Node", "fragment Main on Node { ... on Baz { ...F } } fragment F on Node { id }", "Baz", &["id"]),
        ("Node", "fragment Main on Node { ... on Baz { ...F } } fragment F on Node { id }", "Foo", &[]),
        ("Foo", "int ... on Node { id }", "Node", &["id"]),
        ("Foo", "int ... on FooOrStruct { __typename }", "FooOrStruct", &["__typename"]),
        ("Node", "... { ... { ... on Foo { id } ... { ... on Foo { __typename } } } }", "Foo", &["__typename", "id"]),
        ("Node", "id", "Node", &["id"]),
        ("Foo", "id", "Foo", &["id"]),
        ("FooOrStruct", "__typename", "FooOrStruct", &["__typename"]),
    ];
    for (type_name, selections, target, expected) in cases {
        let projected = mk(type_name, selections).selection_set_for_type(target).unwrap();
        assert_eq!(target, projected.type_name());
        assert_eq!(expected, type_fields(&*projected), "{selections} on {target}");
    }
    let foo = mk("Foo", "__typename");
    failure::<IllegalArgumentException>(foo.selection_set_for_type("Baz"));
    failure::<IllegalArgumentException>(foo.selection_set_for_type("ID"));
    assert!(foo.is_equal(&*foo.selection_set_for_type("Foo").unwrap()));

    let sdl = "interface AbstractFoo { x: Int } type Foo implements Node & AbstractFoo { id: ID!, x: Int }";
    let abstract_spread = mk_sdl("Node", "... on AbstractFoo { x }", sdl);
    for target in ["Foo", "AbstractFoo"] {
        assert_eq!(vec!["x"], type_fields(&*abstract_spread.selection_set_for_type(target).unwrap()));
    }
}

#[test]
fn equality() {
    let schema = schema(SDL);
    let parsed = parse_selections("Node", "id ... on Foo { int }").unwrap();
    let create =
        |schema: &EngineSchema| EngineSelectionSetImpl::create(parsed.clone(), map(json!({})), schema.clone()).unwrap();
    assert!(create(&schema).is_equal(&create(&schema)));
    assert!(!create(&schema).is_equal(&create(&super::schema(SDL))));
    // The same text in another document is not the same selection, since its fragments can be different.
    assert!(!select(&schema, "Foo", "a: id", json!({})).is_equal(&select(&schema, "Foo", " a : id", json!({}))));
}

#[test]
fn selections() {
    let cases = [
        ("id", vec![selection("Node", "id", "id")]),
        ("id ... on Node { id }", vec![selection("Node", "id", "id"), selection("Node", "id", "id")]),
        ("alias: id", vec![selection("Node", "id", "alias")]),
        ("id @skip(if:true)", vec![]),
        ("id @include(if:false)", vec![]),
        ("... on Foo { int } ... on Baz { id }", vec![selection("Foo", "int", "int"), selection("Baz", "id", "id")]),
        ("id ... on Foo { id }", vec![selection("Node", "id", "id"), selection("Foo", "id", "id")]),
    ];
    for (text, expected) in cases {
        assert_eq!(expected, mk("Node", text).selections());
    }
}

#[test]
fn traversable_selections() {
    let foo = vec![selection("Foo", "foo", "foo")];
    assert_eq!(foo, mk("Foo", "... on FooOrStruct { ... on Foo { foo { id } } }").traversable_selections());
    assert_eq!(foo, mk("Foo", "... { foo { __typename } }").traversable_selections());
    assert_eq!(foo, mk("FooUnion", "... on Foo { foo { id } }").traversable_selections());
    assert!(mk("Foo", "__typename int bar").traversable_selections().is_empty());
    // Widens to a union and then narrows to another member.
    assert!(mk("Foo", "... on FooOrStruct { ... on Struct { int } }").traversable_selections().is_empty());

    let sdl = "type Obj { x:Int }
        extend type Query { o1:Obj! o2:[Obj] o3:[Obj!] o4:[Obj!]! s1:Int! s2:[Int] s3:[Int!] s4:[Int!]! }";
    let wrapped = mk_sdl("Query", "o1 { x } o2 { x } o3 { x } o4 { x } s1 s2 s3 s4", sdl).traversable_selections();
    let names: Vec<_> = wrapped.iter().map(|selection| &selection.field_name).collect();
    assert_eq!(vec!["o1", "o2", "o3", "o4"], names);
}

#[test]
fn arguments_of_selection() {
    let input = "input Input { z: Int, input: Input }";
    let defaults = "input Input { z: Int=1, input: Input }";
    let lists = "extend type Query { x(y: [[Int]] = [[1], [2,3]]): Int }";
    let with = |ty: &str, rest: &str| format!("extend type Query {{ x(y: {ty}): Int }} {rest}");
    let cases = [
        ("extend type Query { x: Int }".to_owned(), "x", json!({}), json!({})),
        (with("Int", ""), "x(y:2)", json!({}), json!({ "y": 2 })),
        (with("Int", ""), "x(y:$v)", json!({ "v": 2 }), json!({ "y": 2 })),
        (with("Int", ""), "x(y:$v)", json!({}), json!({})),
        (with("Int = 2", ""), "x", json!({}), json!({ "y": 2 })),
        (with("Int = 2", ""), "x(y:$v)", json!({}), json!({ "y": 2 })),
        (with("Int = 2", ""), "x(y:null)", json!({}), json!({ "y": null })),
        (with("Int = 2", ""), "x(y:3)", json!({}), json!({ "y": 3 })),
        (with("Int = 2", ""), "x(y:$v)", json!({ "v": 3 }), json!({ "y": 3 })),
        (with("Input", input), "x(y:null)", json!({}), json!({ "y": null })),
        (
            with("Input", input),
            "x(y:{z:1, input:{z:$v}})",
            json!({ "v": 2 }),
            json!({ "y": { "z": 1, "input": { "z": 2 } } }),
        ),
        (with("Input = {z: 0, input: null}", defaults), "x", json!({}), json!({ "y": { "z": 0, "input": null } })),
        (with("Input = {z: 0, input: null}", defaults), "x(y:{})", json!({}), json!({ "y": { "z": 1 } })),
        (with("[[Int]]", ""), "x(y: [[1], [2, 3]])", json!({}), json!({ "y": [[1], [2, 3]] })),
        (lists.to_owned(), "x", json!({}), json!({ "y": [[1], [2, 3]] })),
        (lists.to_owned(), "x(y:null)", json!({}), json!({ "y": null })),
        (lists.to_owned(), "x(y:[null])", json!({}), json!({ "y": [null] })),
        (lists.to_owned(), "x(y:[[null]])", json!({}), json!({ "y": [[null]] })),
        (lists.to_owned(), "x(y:[[-1]])", json!({}), json!({ "y": [[-1]] })),
        (with("[Input] = [{z: 1, input: null}]", input), "x", json!({}), json!({ "y": [{ "z": 1, "input": null }] })),
    ];
    for (sdl, text, variables, expected) in cases {
        let selections = select(&schema(&sdl), "Query", text, variables);
        let arguments = selections.arguments_of_selection("Query", "x").unwrap();
        assert_eq!(Some(map(expected).into()), arguments, "{text} with {sdl}");
        assert_eq!(None, selections.arguments_of_selection("Query", "missing").unwrap());
    }
}

#[test]
fn arguments_of_selection_on_interfaces() {
    let sdl = "interface Iface { x(z: Int): Int } type Foo implements Iface { x(z: Int): Int y(z: Int): Int }";
    let selections = mk_sdl("Iface", "a:x(z:1), ... on Foo { b:x(z:2), c:y(z:3) }", sdl);
    for (type_name, name, expected) in [("Iface", "a", 1), ("Foo", "a", 1), ("Foo", "b", 2), ("Foo", "c", 3)] {
        let arguments = selections.arguments_of_selection(type_name, name).unwrap();
        assert_eq!(Some(map(json!({ "z": expected })).into()), arguments);
    }
    let sdl = "interface Iface { x: Int } type Foo implements Iface { x(z: Int = 2): Int }";
    let selections = mk_sdl("Iface", "x", sdl);
    assert_eq!(Some(map(json!({})).into()), selections.arguments_of_selection("Iface", "x").unwrap());
    assert_eq!(Some(map(json!({ "z": 2 })).into()), selections.arguments_of_selection("Foo", "x").unwrap());
}

#[test]
fn resolve_selection() {
    let query = mk_sdl("Query", "x, y:x", "extend type Query { x: Int }");
    assert_eq!(selection("Query", "x", "x"), query.resolve_selection("Query", "x").unwrap());
    assert_eq!(selection("Query", "x", "y"), query.resolve_selection("Query", "y").unwrap());
    let error = failure::<IllegalArgumentException>(query.resolve_selection("Query", "z"));
    assert_eq!("No selection found for selectionName `z`", (*error).to_string());

    let sdl = "interface Iface { x: Int } type Foo implements Iface { x:Int, y: Int }";
    let selections = mk_sdl("Iface", "x, ...on Foo {y, a:x}", sdl);
    assert_eq!(selection("Iface", "x", "x"), selections.resolve_selection("Iface", "x").unwrap());
    assert_eq!(selection("Foo", "y", "y"), selections.resolve_selection("Foo", "y").unwrap());
    assert_eq!(selection("Iface", "x", "x"), selections.resolve_selection("Foo", "x").unwrap());
    assert_eq!(selection("Foo", "x", "a"), selections.resolve_selection("Foo", "a").unwrap());
}

#[test]
fn chained_type_projection() {
    let sdl = "interface Int1 { id1: ID }
        interface Int2 implements Int1 { id1: ID, id2: ID }
        type Obj implements Int1 & Int2 { id1: ID, id2: ID }";
    let text = "... on Int1 { id1 ... on Int2 { id2 ... on Obj { __typename } } }";
    let first = mk_sdl("Int1", text, sdl);
    assert_eq!(vec!["id1"], type_fields(&first));
    let second = first.selection_set_for_type("Int2").unwrap();
    assert_eq!(vec!["id1", "id2"], type_fields(&*second));
    assert_eq!(vec!["__typename", "id1", "id2"], type_fields(&*second.selection_set_for_type("Obj").unwrap()));
}

#[test]
fn chained_field_traversal() {
    let sdl = "type Foo { a: Int, bar: Bar } type Bar { b: Int, baz: Baz } type Baz { c: Int, foo: Foo }";
    let foo = mk_sdl("Foo", "a bar { b baz { c foo { __typename } } }", sdl);
    let bar = foo.selection_set_for_field("Foo", "bar").unwrap();
    assert_eq!(vec!["b", "baz"], type_fields(&*bar));
    let baz = bar.selection_set_for_field("Bar", "baz").unwrap();
    assert_eq!(vec!["c", "foo"], type_fields(&*baz));
    let foo = baz.selection_set_for_field("Baz", "foo").unwrap();
    assert_eq!(vec!["__typename"], type_fields(&*foo));
    assert!(foo.selection_set_for_field("Foo", "bar").unwrap().is_empty());
}

/// A type that is reached again does not get the selections of the first time.
#[test]
fn mixed_projection_and_traversal() {
    let sdl = "type Struct { x: Int, y: Int }
        interface Fork { struct: Struct }
        type Foo implements Fork { struct: Struct, fork: Fork }
        type Bar implements Fork { struct: Struct, fork: Fork }";
    let text = "struct { __typename }
        ... on Foo { struct { x } fork { ... on Bar { struct { y } } } }
        ... on Bar { struct { y } fork { ... on Foo { struct { x } } } }";
    let root = mk_sdl("Fork", text, sdl);
    assert_below_field(&root, "Fork", "struct", &["__typename"]);
    for (first, outer, second, inner) in [("Foo", "x", "Bar", "y"), ("Bar", "y", "Foo", "x")] {
        let projected = root.selection_set_for_type(first).unwrap();
        assert_below_field(&*projected, first, "struct", &["__typename", outer]);
        let fork = projected.selection_set_for_field(first, "fork").unwrap();
        assert_below_field(&*fork, "Fork", "struct", &[]);
        assert_below_field(&*fork.selection_set_for_type(second).unwrap(), second, "struct", &[inner]);
    }
}

fn excluded(selections: &dyn EngineSelectionSet) -> Vec<String> {
    selections.conditionally_excluded_result_keys().into_iter().collect()
}

#[test]
fn conditionally_excluded_result_keys() {
    let cases: [(&str, &[&str]); 7] = [
        ("id int", &[]),
        ("id @skip(if:true) int", &["id"]),
        ("id @include(if:false) int", &["id"]),
        ("aliasedId: id @skip(if:true) int", &["aliasedId"]),
        ("id @skip(if:$var)", &[]),
        ("id ... on Foo @skip(if:true) { int }", &["int"]),
        ("fragment Main on Foo { id ...FooFrag @skip(if:true) } fragment FooFrag on Foo { int }", &["int"]),
    ];
    for (text, expected) in cases {
        assert_eq!(expected, excluded(&mk("Foo", text)), "{text}");
    }
    let selections = mk("Foo", "id @skip(if:true) int @skip(if:$var)");
    let with = |value| selections.add_variables(&map(json!({ "var": value }))).unwrap();
    assert_eq!(vec!["id", "int"], excluded(&*with(true)));
    assert!(with(true).selections().is_empty());
    assert_eq!(vec!["id"], excluded(&*with(false)));
    assert_eq!(vec![selection("Foo", "int", "int")], with(false).selections());
}

/// A selection that is dropped for one type is not excluded for another.
#[test]
fn conditionally_excluded_result_keys_after_projection() {
    let sdl = "interface Iface { id: ID! }
        type Foo implements Iface { id: ID!, int: Int }
        type Bar implements Iface { id: ID!, int: Int }";
    let keys =
        |text: &str, target: &str| excluded(&*mk_sdl("Iface", text, sdl).selection_set_for_type(target).unwrap());
    let one = "... on Foo { id @skip(if:true) int } ... on Bar { id int }";
    assert_eq!(vec!["id"], keys(one, "Foo"));
    assert!(keys(one, "Bar").is_empty());
    let both = "... on Foo { id @skip(if:true) int } ... on Bar { id @skip(if:true) int }";
    assert_eq!(vec!["id"], keys(both, "Foo"));
    assert_eq!(vec!["id"], keys(both, "Bar"));
}
