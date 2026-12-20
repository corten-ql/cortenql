use std::sync::Arc;

use cortenql_errors::throwable::{IllegalArgumentException, IllegalStateException};
use cortenql_graphql::ast_node::InvalidSyntaxException;
use serde_json::json;

use super::{compact, failure, map};
use crate::api::document_parser::parse_document;
use crate::api::fragment::{Fragment, FragmentException, FragmentSource};
use crate::api::JsonMap;

const FOO: &str = "# some comment\nfragment Foo on SomeType {\n  field1\n  field2\n}";

#[test]
fn definition() {
    let fragment = Fragment::new(FOO, JsonMap::new());
    let definition = fragment.definition().unwrap();
    assert_eq!(definition.name, "Foo");
    assert_eq!(definition.type_condition, "SomeType");
    assert_eq!("field1 field2 __typename", compact(&definition.selection_set));
}
#[test]
fn definition_with_variables() {
    let text = "fragment Foo on SomeType { field1(arg1: $arg1, arg2: $arg2, arg3: $arg3) }";
    let variables = map(json!({ "arg1": "someValue", "arg2": null, "arg3": 10 }));
    let fragment = Fragment::new(text, variables.clone());
    let selections = &fragment.definition().unwrap().selection_set;
    assert_eq!("field1(arg1: $arg1, arg2: $arg2, arg3: $arg3) __typename", compact(selections));
    assert_eq!(&variables, fragment.variables());
}
#[test]
fn unbound_variables() {
    let text = "fragment Foo on SomeType {
        field1(arg: $var1, arg2: $var2)
        field2(arg: 10)
        ... on SomeType { foo: field1(arg3: $var3) }
    }";
    let fragment = Fragment::new(text, map(json!({ "var1": "some value" })));
    let error = failure::<FragmentException>(fragment.definition());
    let cause = error.throwable_cause().unwrap();
    assert!(cause.is::<IllegalStateException>());
    assert_eq!(
        "Fragment 'Foo' has unbound variables:\n* var2\n* var3\n\
         Ensure they are passed in the `vars` argument when creating this fragment.",
        (**cause).to_string()
    );
    assert!((*error).to_string().ends_with(&format!("Fragment string:\n\n=====\n{text}")));
}
#[test]
fn invalid_fragments() {
    let cause = |text: &str| {
        let error = failure::<FragmentException>(Fragment::new(text, JsonMap::new()).definition());
        error.throwable_cause().unwrap().clone()
    };
    assert!(cause("fragment Foo on").is::<InvalidSyntaxException>());
    assert!(cause("{ x }").is::<IllegalArgumentException>());
    assert!(cause("fragment A on T { x } fragment B on T { x }").is::<IllegalArgumentException>());
    failure::<FragmentException>(Fragment::default().definition());
}

#[test]
fn sources() {
    let text = FragmentSource::from(FOO);
    assert_eq!(FOO, text.document_string());
    let printed = "fragment Foo on SomeType { field1 field2 }";
    assert_eq!(printed, text.document().unwrap().serialize().no_indent().to_string());

    let document = FragmentSource::from(parse_document(FOO).unwrap());
    assert_eq!(printed, document.document_string());
    assert!(Arc::ptr_eq(&document.document().unwrap(), &document.document().unwrap()));
    assert_eq!("", Fragment::default().document());
}
