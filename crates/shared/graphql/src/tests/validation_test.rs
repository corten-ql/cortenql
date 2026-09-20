//! `fixtures/validation/expected.txt` has queries with the errors that graphql-java 26.2 gives for
//! them: type, query path, locations and message. A `¶` stands for a line break.

use crate::ast_node::parse_document;
use crate::graph_ql_schema::GraphQLSchema;
use crate::validation::{validate_document, ValidationError};

const SCHEMA: &str = include_str!("fixtures/validation/schema.graphqls");
const EXPECTED: &str = include_str!("fixtures/validation/expected.txt");

fn describe(error: &ValidationError) -> String {
    let locations: Vec<_> = error.locations.iter().map(|at| format!("{}:{}", at.line, at.column)).collect();
    format!("{}|{}|{}|{}", error.error_type, error.query_path.join("/"), locations.join(" "), error.message)
}

#[test]
fn gives_the_errors_of_graphql_java() {
    let schema = GraphQLSchema::parse(SCHEMA, "schema.graphqls").unwrap();
    let mut queries = 0;
    for case in EXPECTED.trim_start_matches("# ").split("\n# ") {
        let mut lines = case.lines();
        let query = lines.next().unwrap();
        let document = parse_document(&query.replace('¶', "\n")).unwrap();
        let actual: Vec<_> = validate_document(&schema, &document).iter().map(describe).collect();
        assert_eq!(actual, lines.collect::<Vec<_>>(), "{query}");
        queries += 1;
    }
    assert!(queries > 500, "only {queries} queries");
}
