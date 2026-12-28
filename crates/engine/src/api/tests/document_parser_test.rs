use std::fmt::Write;
use std::sync::Arc;

use cortenql_errors::throwable::IllegalArgumentException;

use super::failure;
use crate::api::document_parser::{add_to_cache, parse_document, parse_document_cached, MAX_DEPTH};

#[test]
fn parses_large_documents() {
    let label = "x".repeat(1000);
    let mut text = String::from("{");
    for i in 0..10_000 {
        writeln!(text, "{label}{i}: __typename").unwrap();
    }
    text.push('}');
    let document = parse_document(&text).unwrap();
    assert_eq!(10_000, document.definitions[0].as_operation_definition().unwrap().selection_set.len());
}

fn nested(depth: usize) -> String {
    format!("{{{} leaf{}}}", " level {".repeat(depth), " }".repeat(depth))
}
#[test]
fn parses_deeply_nested_documents() {
    let document = parse_document(&nested(MAX_DEPTH - 1)).unwrap();
    assert_eq!(1, document.definitions[0].as_operation_definition().unwrap().selection_set.len());
}
/// Without a limit this would overflow the stack and end the process.
#[test]
fn rejects_documents_that_are_too_deep() {
    failure::<IllegalArgumentException>(parse_document(&nested(100_000)));
    failure::<IllegalArgumentException>(parse_document(&nested(MAX_DEPTH + 1)));
}
#[test]
fn documents_of_the_maximum_depth_can_be_used() {
    let document = parse_document(&nested(MAX_DEPTH - 10)).unwrap();
    let copy = document.clone();
    assert_eq!(document, copy);
    assert!(document.serialize().no_indent().to_string().contains("leaf"));
}

#[test]
fn caches_documents_but_not_failures() {
    let first = parse_document_cached("{ cachedField }").unwrap();
    assert!(Arc::ptr_eq(&first, &parse_document_cached("{ cachedField }").unwrap()));

    let parsed = Arc::new(parse_document("{ added }").unwrap());
    add_to_cache("{ added }", parsed.clone());
    assert!(Arc::ptr_eq(&parsed, &parse_document_cached("{ added }").unwrap()));
    add_to_cache("{ added }", first);
    assert!(Arc::ptr_eq(&parsed, &parse_document_cached("{ added }").unwrap()));

    failure::<IllegalArgumentException>(parse_document_cached("{ broken"));
    failure::<IllegalArgumentException>(parse_document_cached("{ broken"));
}
