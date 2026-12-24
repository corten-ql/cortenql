// Ported from VariableInlinerTest.kt. The tests compare the fields as text.
use std::sync::Arc;

use apollo_compiler::ast::{self, Field};
use apollo_compiler::{name, Node};
use cortenql_errors::throwable::IllegalArgumentException;
use cortenql_graphql::ast_node::{parse_document, AstNode};
use cortenql_graphql::value_extensions::collect_variable_references;
use cortenql_graphql::values_resolver::argument_values;
use serde_json::{json, Value as JsonValue};

use super::defer_usage_test::usage;
use super::{failure, map, plain_schema};
use crate::runtime::execution::collect_fields::{CollectedField, FieldDetails};
use crate::runtime::execution::variable_inliner::VariableInliner;
use crate::runtime::query_plan;

/// For the field `f` of the query type.
fn inliner(sdl: &str, variables: JsonValue) -> VariableInliner {
    let schema = plain_schema(sdl);
    let argument_definitions = schema.schema().type_field("Query", "f").unwrap().arguments.clone();
    VariableInliner { schema, variables: Arc::new(map(variables)), argument_definitions }
}
fn fields(query: &str) -> Vec<Node<Field>> {
    let document = parse_document(query).unwrap();
    let ast::Definition::OperationDefinition(operation) = &document.definitions[0] else { panic!() };
    let field = |selection: &ast::Selection| selection.as_field().unwrap().clone();
    operation.selection_set.iter().map(field).collect()
}
/// The second one is deferred.
fn collected(inliner: &VariableInliner, query: &str) -> Arc<CollectedField> {
    let usages = [None, Some(usage(Some("label"), None))];
    let occurrences = fields(query).into_iter().zip(usages).map(|(field, defer_usage)| FieldDetails {
        field: Arc::new(query_plan::Field::without_plans(name!("f"), field, None)),
        defer_usage,
    });
    Arc::new(CollectedField::new(occurrences.collect(), inliner.schema.clone()))
}
fn text(field: &Node<Field>) -> String {
    field.serialize().no_indent().to_string()
}

#[test]
fn values_become_literals() {
    let others = "input Options { value: Int values: [Int!] text: String = \"d\" nested: Options } enum Mode { A B }
        scalar DateTime scalar Long directive @tag(value: Int!) on FIELD";
    for (arguments, query, variables, expected) in [
        ("(a: Int!)", "f(a: $v)", json!({ "v": -1 }), "f(a: -1)"),
        ("(a: Int)", "f(a: $v)", json!({ "v": -1 }), "f(a: -1)"),
        ("(a: Int)", "f(a: $v)", json!({ "v": null }), "f(a: null)"),
        ("(a: [Int!]!)", "f(a: [$v])", json!({ "v": -1 }), "f(a: [-1])"),
        ("(a: [[Int]])", "f(a: $v)", json!({ "v": [[1, null], []] }), "f(a: [[1, null], []])"),
        ("(a: Options)", "f(a: {value: $v})", json!({ "v": -1 }), "f(a: {value: -1, text: \"d\"})"),
        (
            "(a: Options)",
            "f(a: {values: [$v, 4], value: $unset, text: null})",
            json!({ "v": 3 }),
            "f(a: {values: [3, 4], text: null})",
        ),
        (
            "(a: Options)",
            "f(a: {text: \"\", nested: {value: $v, text: \"t\"}})",
            json!({ "v": 3 }),
            "f(a: {text: \"\", nested: {value: 3, text: \"t\"}})",
        ),
        ("(a: Mode)", "f(a: $v)", json!({ "v": "B" }), "f(a: B)"),
        ("(a: String)", "f(a: $v)", json!({ "v": "B" }), "f(a: \"B\")"),
        ("(a: Long)", "f(a: $v)", json!({ "v": -1 }), "f(a: -1)"),
        ("(a: DateTime)", "f(a: $v)", json!({ "v": "2025-01-02T03:04:05Z" }), "f(a: \"2025-01-02T03:04:05Z\")"),
        // Variables that are not set give the default, or no argument.
        ("(a: Int = 7, b: Int, c: Int)", "f(a: $a, b: $b, c: 9)", json!({}), "f(a: 7, c: 9)"),
        // Without a variable, an argument stays as it is.
        ("(a: Float, b: Int)", "f(a: 1, b: $v)", json!({ "v": 2 }), "f(a: 1, b: 2)"),
        ("", "f @tag(value: $v)", json!({ "v": -1 }), "f @tag(value: -1)"),
        ("", "f @include(if: $v) @tag(value: 1)", json!({ "v": true }), "f @include(if: true) @tag(value: 1)"),
        ("", "f @skip(if: $v) @include(if: true)", json!({ "v": null }), "f @skip(if: false) @include(if: true)"),
        // What is below the field can have other variables.
        ("(a: Int)", "f(a: $v) { g(a: $w) }", json!({ "v": 1, "w": 2 }), "f(a: 1) { g(a: $w) }"),
    ] {
        let inliner = inliner(&format!("type Query {{ f{arguments}: Int }} {others}"), variables.clone());
        let inlined = inliner.field(&fields(&format!("{{ {query} }}"))[0]).unwrap();
        assert_eq!(expected, text(&inlined), "{query} with {variables}");
    }
}

#[test]
fn the_arguments_stay_the_same() {
    let sdl = "type Query { f(a: [Int!], b: Options): Int } input Options { value: Int! }";
    let field = &fields("{ f(a: [$v], b: {value: $v}) }")[0];
    let mut value = -7_i64;
    for _ in 0..60 {
        value = (value * 48271 + 11) % i64::from(i32::MAX);
        let inliner = inliner(sdl, json!({ "v": value }));
        let resolve = |field: &Field, variables| {
            let definitions = &inliner.argument_definitions;
            argument_values(inliner.schema.schema(), definitions, &field.arguments, &variables).unwrap()
        };
        let inlined = inliner.field(field).unwrap();
        assert_eq!(resolve(field, map(json!({ "v": value }))), resolve(&inlined, map(json!({}))));
        let used = |argument: &Node<ast::Argument>| collect_variable_references(AstNode::Value(&argument.value));
        assert!(inlined.arguments.iter().all(|argument| used(argument).is_empty()));
    }
}

#[test]
fn every_occurrence_is_inlined() {
    let inliner = inliner("type Query { f(a: Int!): Int }", json!({ "v": 3 }));
    let original = collected(&inliner, "{ f(a: $v) f(a: $v) }");
    let inlined = inliner.collected_field(&original).unwrap();
    let texts = |field: &CollectedField| -> Vec<_> {
        let occurrences = field.occurrences().iter();
        occurrences.map(|details| (text(&details.field.field), details.defer_usage.is_some())).collect()
    };
    assert_eq!(vec![("f(a: 3)".to_owned(), false), ("f(a: 3)".to_owned(), true)], texts(&inlined));
    assert_eq!(vec![("f(a: $v)".to_owned(), false), ("f(a: $v)".to_owned(), true)], texts(&original));
}

#[test]
fn nothing_is_copied_without_variables() {
    let inliner = inliner("type Query { f(a: Int!): Int }", json!({}));
    let field = &fields("{ f(a: 3) }")[0];
    assert!(inliner.field(field).unwrap().ptr_eq(field));
    let collected = collected(&inliner, "{ f(a: 3) }");
    assert!(Arc::ptr_eq(&collected, &inliner.collected_field(&collected).unwrap()));
}

#[test]
fn unknown_directives() {
    let inliner = inliner("type Query { f: Int }", json!({ "v": 3 }));
    let failure = failure::<IllegalArgumentException>(inliner.field(&fields("{ f @missing(a: $v) }")[0]));
    assert_eq!("Directive @missing is not defined", (*failure).to_string());
}
