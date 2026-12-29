use std::collections::BTreeSet;

use cortenql_errors::error::Error;

use crate::schema_scope_validation_error::SchemaScopeValidationError;
use crate::scope_directive_parser::ScopeDirectiveParser;
use crate::scope_filter::{check_types_of_directives, members_in_scopes};
use crate::tests::{names, schema};

fn set(scopes: &[&str]) -> BTreeSet<String> {
    scopes.iter().map(|s| s.to_string()).collect()
}

/// `@scope(to: ["a"])` is written `@a`, and so on.
#[test]
fn members_are_kept_if_one_of_the_scopes_has_them() {
    let sdl = "
        type Query @all { object: Object value: Enum any: Union }
        interface Shared @all { x: Int }
        type Object @all { x: Int }
        extend type Object implements Shared @a { a: Int }
        extend type Object @b { b(input: Input): Int }
        extend type Object { hidden: Int @inaccessible }
        input Input @all { x: Int }
        extend input Input @a { a: Int }
        enum Enum @all { X }
        extend enum Enum @b { B }
        type Other @all { x: Int }
        union Union @all = Object
        extend union Union @a = Other
        type OnlyB @b { x: Int }
    ";
    let sdl = sdl.replace("@all", "@scope(to: [\"*\"])").replace("@a ", "@scope(to: [\"a\"]) ");
    let sdl = sdl.replace("@b ", "@scope(to: [\"b\"]) ");
    let schema = schema(&format!("{SCOPE} directive @inaccessible on FIELD_DEFINITION {sdl}"));
    let valid_scopes = set(&["a", "b", "c"]);
    let parser = ScopeDirectiveParser::new(&schema, &valid_scopes);
    let expected: [(&[&str], [&[&str]; 5]); 4] = [
        (&["a"], [&["x", "a", "Shared"], &["x", "a"], &["X"], &["Object", "Other"], &[]]),
        (&["b"], [&["x", "b"], &["x"], &["X", "B"], &["Object"], &["x"]]),
        (&["c"], [&["x"], &["x"], &["X"], &["Object"], &[]]),
        (&["a", "b"], [&["x", "a", "b", "Shared"], &["x", "a"], &["X", "B"], &["Object", "Other"], &["x"]]),
    ];
    for (scopes, expected) in expected {
        let members = members_in_scopes(&schema, &set(scopes), &parser).unwrap();
        for (name, expected) in ["Object", "Input", "Enum", "Union", "OnlyB"].into_iter().zip(expected) {
            assert_eq!(names(&members[name]), expected, "{name} for {scopes:?}");
        }
    }
}

const SCOPE: &str =
    "directive @scope(to: [String!]!) repeatable on OBJECT | INPUT_OBJECT | ENUM | INTERFACE | UNION | SCALAR";

fn validate_scopes(sdl: &str) -> Result<(), Error> {
    let schema = schema(&format!("{SCOPE} {sdl}"));
    let valid_scopes = set(&["myscope", "otherscope"]);
    let parser = ScopeDirectiveParser::new(&schema, &valid_scopes);
    check_types_of_directives(&schema, &valid_scopes, &parser)
}

fn assert_directive_retained_type_error(sdl: &str) {
    let error = validate_scopes(sdl).unwrap_err();
    assert!(error.to_string().contains("is used by a GraphQL directive"), "{error}");
}

#[test]
fn rejects_scoped_input_types_used_by_a_directive() {
    assert_directive_retained_type_error(
        r#"
        input MyInput @scope(to: ["myscope"]) { foo: Int }
        directive @dirWithInput(x: MyInput) on OBJECT
        type Query @dirWithInput(x: {foo: 42}) { placeholder: Int }
        "#,
    );
}

#[test]
fn rejects_scoped_enum_types_used_by_a_directive() {
    assert_directive_retained_type_error(
        r#"
        enum MyEnum @scope(to: ["myscope"]) { Foo }
        directive @dirWithEnum(x: MyEnum) on OBJECT
        type Query @dirWithEnum(x: Foo) { placeholder: Int }
        "#,
    );
}

#[test]
fn rejects_scoped_types_below_an_argument_of_a_directive() {
    assert_directive_retained_type_error(
        r#"
        enum MyEnum @scope(to: ["myscope"]) { Foo }
        input MyInput @scope(to: ["*"]) { foo: MyEnum again: MyInput }
        directive @dirWithInput(x: [MyInput!]) on OBJECT
        type Query @scope(to: ["*"]) { placeholder: Int }
        "#,
    );
}

#[test]
fn allows_wildcard_scoped_types_used_by_a_directive() {
    validate_scopes(
        r#"
        scalar MyScalar @scope(to:["*"])
        enum MyEnum @scope(to: ["*"]) { Foo }
        input MyInput @scope(to: ["*"]) { foo: Int }
        directive @dirWithScalar(x: MyScalar) on OBJECT
        directive @dirWithEnum(x: MyEnum) on OBJECT
        directive @dirWithInput(x: MyInput) on OBJECT
        type Query @dirWithScalar(x: 4) @dirWithEnum(x: Foo) @dirWithInput(x: {foo: 42}) { placeholder: Int }
        "#,
    )
    .unwrap();
}

#[test]
fn a_type_must_have_a_scope() {
    let schema = schema(&format!("{SCOPE} type Query {{ hello: String }}"));
    let valid_scopes = set(&["publicScope"]);
    let error = ScopeDirectiveParser::new(&schema, &valid_scopes).metadata_for_type("Query").unwrap_err();
    assert!(error.is::<SchemaScopeValidationError>());
    assert!(error.to_string().contains("No scope directive found for element with name: Query"), "{error}");
    assert!(error.to_string().ends_with(&format!("test.graphqls:1:{}", SCOPE.len() + 2)), "{error}");
}
