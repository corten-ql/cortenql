use cortenql_errors::throwable::{IllegalArgumentException, Throwable};
use cortenql_graphql::parsed_selections::ParsedSelections;

use super::{compact, failure};
use crate::api::selections_parser::parse_selections;

fn foo(text: &str) -> Result<ParsedSelections, Throwable> {
    parse_selections("Foo", text)
}
fn fragments(parsed: &ParsedSelections) -> Vec<String> {
    let mut names: Vec<_> = parsed.fragments.names().map(|name| name.to_string()).collect();
    names.sort();
    names
}

#[test]
fn rejects_empty_input() {
    failure::<IllegalArgumentException>(foo(""));
    failure::<IllegalArgumentException>(parse_selections("", "id"));
}
#[test]
fn reports_syntax_errors() {
    let error = failure::<IllegalArgumentException>(foo("id {"));
    assert!(error.to_string().contains("Could not parse selections id {: "), "{error}");
}
#[test]
fn fields() {
    let parsed = foo("# comment\nid\nobj { field }\n# comment\n... on Fragment { x }").unwrap();
    assert_eq!("id obj { field } ... on Fragment { x }", compact(&parsed.selections));
    assert_eq!(["Main"], *fragments(&parsed));
}
#[test]
fn documents() {
    let parsed = foo("fragment Fragment on Bar { x } fragment Main on Foo { id ...Fragment }").unwrap();
    assert_eq!("Foo", parsed.type_name);
    assert_eq!("id ...Fragment", compact(&parsed.selections));
    assert_eq!(["Fragment", "Main"], *fragments(&parsed));

    let parsed = foo("fragment X on Foo { x }").unwrap();
    assert_eq!("x", compact(&parsed.selections));
    assert_eq!(["X"], *fragments(&parsed));
    failure::<IllegalArgumentException>(foo("fragment X on Foo { x } fragment Y on Foo { x }"));
}
