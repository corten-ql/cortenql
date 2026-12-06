// Ported from EngineSelectionSetImplExtensionsOSSTest.kt.
use std::collections::HashSet;

use serde_json::json;
use viaduct_errors::throwable::IllegalArgumentException;
use viaduct_graphql::ast_node::parse_document;
use viaduct_graphql::graph_ql_type_relations::GraphQLTypeRelation;

use super::{failure, plain_schema, select, selection};
use crate::api::engine_selection_set::EngineSelectionSet;
use crate::runtime::select::{
    all_coords, coord, coordinates, hash, reachable_objects, relation, to_document, EngineSelectionSetImpl,
};

const SDL: &str = "
    type Query { node(id: ID!): Node }
    interface Node { id: ID! }
    type Foo implements Node { id: ID! int: Int node: Node }
    type Bar implements Node { id: ID!, x: Int }";
const SKIPPED: &str = "__typename @skip(if:true)";

fn mk(type_name: &str, selections: &str) -> EngineSelectionSetImpl {
    select(&plain_schema(SDL), type_name, selections, json!({}))
}

#[test]
fn to_nodelike_selection_set() {
    let text = "fragment BarFrag on Bar { x } fragment Main on Foo { node { ... BarFrag ... on Foo { int } } }";
    let query = mk("Foo", text).to_nodelike_selection_set("node", &[]).unwrap();
    assert_eq!("Query", query.type_name());
    let foo = query.selection_set_for_field("Query", "node").unwrap().selection_set_for_type("Foo").unwrap();
    let below = foo.selection_set_for_field("Foo", "node").unwrap();
    assert!(below.selection_set_for_type("Bar").unwrap().contains_field("Bar", "x").unwrap());
    assert!(below.selection_set_for_type("Foo").unwrap().contains_field("Foo", "int").unwrap());

    mk("Node", "__typename").to_nodelike_selection_set("node", &[]).unwrap();
    assert!(mk("Foo", SKIPPED).to_nodelike_selection_set("node", &[]).unwrap().is_empty());
    failure::<IllegalArgumentException>(mk("Query", "__typename").to_nodelike_selection_set("node", &[]));
}

/// Covers the selections as syntax, as a fragment and as a document. The document has both.
#[test]
fn documents() {
    for (type_name, selections, expected) in [
        ("Node", "id", "fragment Main on Node { ... on Node { id } }"),
        ("Node", "... on Foo { int }", "fragment Main on Node { ... on Foo { int } }"),
        (
            "Node",
            "fragment Frag on Foo { int } fragment Main on Node { ... Frag }",
            "fragment Main on Node { ... on Foo { int } }",
        ),
    ] {
        let expected = parse_document(expected).unwrap();
        assert_eq!(expected, to_document(&mk(type_name, selections)).unwrap());
    }
    assert!(to_document(&mk("Node", SKIPPED)).unwrap().definitions.is_empty());
    assert!(mk("Node", SKIPPED).to_selection_set().unwrap().is_empty());
}

/// The layout differs from graphql-java, which leaves out more spaces.
#[test]
fn print_as_field_set() {
    for (type_name, selections, expected) in [
        ("Node", "fragment Frag on Foo { int } fragment Main on Node { ...Frag }", "... on Foo { int }"),
        ("Foo", "anotherId: id", "... on Foo { anotherId: id }"),
        ("Query", "node(id: $nodeId) { id }", "... on Query { node(id: $nodeId) { id } }"),
        ("Foo", "node { id }", "... on Foo { node { id } }"),
    ] {
        let printed = mk(type_name, selections).print_as_field_set().unwrap();
        assert_eq!(expected, printed);
        assert_eq!(expected, mk(type_name, &printed).print_as_field_set().unwrap());
    }
}

#[test]
fn hashes() {
    let schema = plain_schema(SDL);
    let hashes: HashSet<_> =
        (0..500).map(|i| hash(&select(&schema, "Foo", &format!("_{i}: __typename"), json!({}))).unwrap()).collect();
    assert_eq!(500, hashes.len());
}

#[test]
fn to_fragment() {
    let selections = select(&plain_schema(SDL), "Query", "node(id: $nodeId) { id }", json!({ "nodeId": "foo" }));
    let fragment = selections.to_fragment().unwrap();
    assert_eq!(to_document(&selections).unwrap().serialize().no_indent().to_string(), fragment.document());
    assert_eq!(json!({ "nodeId": "foo" }), serde_json::Value::Object(fragment.variables().clone()));
}

const RECURSIVE: &str = "
    type Query { placeholder: Int }
    interface I { child: I }
    type A implements I { child: A, leaf: Int }
    type B implements I { child: B, leaf: Int }";
const NESTED: &str = "
    type Query { placeholder: Int }
    interface HasChild { child: HasChild }
    type Foo implements HasChild { child: HasChild }
    type Bar implements HasChild { child: HasChild }";

#[test]
fn coordinates_and_objects_at_any_depth() {
    let cases: [(&str, &str, &str, &[&str], &[&str]); 7] = [
        (SDL, "Foo", "id int", &["Foo.id", "Foo.int"], &[]),
        (SDL, "Foo", "__typename", &["Foo.__typename"], &[]),
        (SDL, "Node", "id", &["Bar.id", "Foo.id"], &[]),
        (SDL, "Foo", "node { id }", &["Bar.id", "Foo.id", "Foo.node"], &["Bar", "Foo"]),
        (SDL, "Foo", SKIPPED, &[], &[]),
        (
            RECURSIVE,
            "I",
            "child { ... on A { leaf } ... on B { leaf } }",
            &["A.child", "A.leaf", "B.child", "B.leaf"],
            &["A", "B"],
        ),
        (
            NESTED,
            "Foo",
            "... on HasChild { child { __typename } }",
            &["Bar.__typename", "Foo.__typename", "Foo.child"],
            &["Bar", "Foo"],
        ),
    ];
    for (sdl, type_name, text, expected_coordinates, expected_objects) in cases {
        let schema = plain_schema(sdl);
        let selections = select(&schema, type_name, text, json!({}));
        let coordinates = all_coords(&selections, &schema).unwrap();
        let mut coordinates: Vec<_> = coordinates.into_iter().map(|(t, field)| format!("{t}.{field}")).collect();
        coordinates.sort();
        assert_eq!(expected_coordinates, coordinates, "{text}");
        let mut objects: Vec<_> = reachable_objects(&selections, &schema).unwrap().into_iter().collect();
        objects.sort();
        assert_eq!(expected_objects, objects, "{text}");
    }
}

#[test]
fn selected_coordinates() {
    let pair = |type_name: &str, field: &str| (type_name.to_owned(), field.to_owned());
    assert_eq!(pair("Foo", "id"), coord(&selection("Foo", "id", "myAlias")));
    let of = |type_name, text| coordinates(&mk(type_name, text)).into_iter().collect::<Vec<_>>();
    assert_eq!(vec![pair("Foo", "id"), pair("Foo", "int")], of("Foo", "id int"));
    assert_eq!(vec![pair("Foo", "id")], of("Foo", "myId: id"));
    assert_eq!(vec![pair("Foo", "int")], of("Node", "... on Foo { int }"));
    assert!(of("Foo", SKIPPED).is_empty());
}

#[test]
fn relations() {
    for (type_name, condition, expected) in [
        ("Foo", "Foo", GraphQLTypeRelation::Same),
        ("Foo", "Node", GraphQLTypeRelation::NarrowerThan),
        ("Node", "Foo", GraphQLTypeRelation::WiderThan),
    ] {
        let schema = plain_schema(SDL);
        let selections = select(&schema, type_name, "id", json!({}));
        assert_eq!(expected, relation(&selections, &schema, &selection(condition, "id", "id")).unwrap());
    }
}
