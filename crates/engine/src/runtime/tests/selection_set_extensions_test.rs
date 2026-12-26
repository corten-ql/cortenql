// Ported from EngineSelectionSetImplExtensionsOSSTest.kt.
use cortenql_graphql::ast_node::parse_document;
use cortenql_graphql::type_relations::GraphQLTypeRelation;
use serde_json::json;

use super::{plain_schema, select, selection};
use crate::api::engine_selection_set::EngineSelectionSet;
use crate::runtime::select::{relation, to_document, EngineSelectionSetImpl};

const SDL: &str = "
    type Query { node(id: ID!): Node }
    interface Node { id: ID! }
    type Foo implements Node { id: ID! int: Int node: Node }
    type Bar implements Node { id: ID!, x: Int }";
const SKIPPED: &str = "__typename @skip(if:true)";

fn mk(type_name: &str, selections: &str) -> EngineSelectionSetImpl {
    select(&plain_schema(SDL), type_name, selections, json!({}))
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
fn to_fragment() {
    let selections = select(&plain_schema(SDL), "Query", "node(id: $nodeId) { id }", json!({ "nodeId": "foo" }));
    let fragment = selections.to_fragment().unwrap();
    assert_eq!(to_document(&selections).unwrap().serialize().no_indent().to_string(), fragment.document());
    assert_eq!(json!({ "nodeId": "foo" }), serde_json::Value::Object(fragment.variables().clone()));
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
