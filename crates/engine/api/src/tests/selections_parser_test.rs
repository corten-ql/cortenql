use apollo_compiler::ast::Field;
use apollo_compiler::Node;
use vd_shared_errors::throwable::{IllegalArgumentException, Throwable};
use vd_shared_graphql::parsed_selections::ParsedSelections;

use super::stubs::{context, StubEnvironment};
use super::{compact, failure};
use crate::document_parser::parse_document;
use crate::fragment::Fragment;
use crate::selections_parser::{from_data_fetching_environment, parse_fragment, parse_selections};
use crate::JsonMap;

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

#[test]
fn environments() {
    let parsed = |text: &str| {
        let document = parse_document(text).unwrap();
        let operation = document.definitions[0].as_operation_definition().unwrap();
        let merged_field: Vec<Node<Field>> =
            operation.selection_set.iter().map(|selection| selection.as_field().unwrap().clone()).collect();
        let parsed = from_data_fetching_environment("Foo", &StubEnvironment { context: context(), merged_field });
        assert_eq!("Foo", parsed.type_name);
        compact(&parsed.selections)
    };
    assert_eq!("x", parsed("{ field { x } }"));
    assert_eq!("x { y }", parsed("{ field { x { y } } }"));
    assert_eq!("f1 f2 f1", parsed("{ field { f1 } field { f2 } field { f1 } }"));
    assert_eq!(
        "f1 { sub1 } f2 { sub2 } f1 { sub3 }",
        parsed("{ field { f1 { sub1 } } field { f2 { sub2 } } field { f1 { sub3 } } }")
    );
}

#[test]
fn single_fragments() {
    let fragment = Fragment::new("fragment TestFragment on User { id profile { bio } }", JsonMap::new());
    let parsed = parse_fragment(&fragment).unwrap();
    assert_eq!("User", parsed.type_name);
    assert_eq!("id profile { bio __typename } __typename", compact(&parsed.selections));
    assert_eq!(["TestFragment"], *fragments(&parsed));
}
