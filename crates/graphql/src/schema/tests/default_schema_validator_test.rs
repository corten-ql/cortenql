use super::{schema_of_files, try_schema};
use crate::default_schema_factory::DEFAULT_SCALARS;
use crate::schema::validation::default_schema_validator::{default_schema_validator, validate_schema_extensions};
use crate::schema::validation::SchemaValidationError;

const PREAMBLE: &str = "
    directive @resolver(isSelective: Boolean! = false, isBatching: Boolean! = false) on OBJECT | FIELD_DEFINITION
    directive @backingData(class: String!) on FIELD_DEFINITION
    directive @idOf(type: String!) on FIELD_DEFINITION | INPUT_FIELD_DEFINITION | ARGUMENT_DEFINITION
    directive @namespaceType on OBJECT  directive @parent on FIELD_DEFINITION
    directive @inaccessible on FIELD_DEFINITION
    directive @connection on OBJECT  directive @edge on OBJECT  directive @scope(to: [String!]!) repeatable on OBJECT
    interface Node { id: ID! }
    type PageInfo { hasNextPage: Boolean! hasPreviousPage: Boolean! startCursor: String endCursor: String }";

fn codes(errors: &[SchemaValidationError]) -> Vec<&str> {
    let mut codes: Vec<_> = errors.iter().map(|error| error.code).collect();
    codes.sort_unstable();
    codes
}

#[test]
fn both_validators_find_what_is_wrong_within_a_file() {
    let scalars: String = DEFAULT_SCALARS.iter().map(|name| format!("scalar {name}\n")).collect();
    for (sdl, expected, in_extensions) in [
        ("type Query { a: String }  type Mutation { set(b: Int): String @resolver }", vec![], vec![]),
        (&*scalars, vec![], vec![]),
        ("type User implements Node @resolver { id: ID! }", vec![], vec![]),
        (
            "scalar URL  type Query { a: URL }  type Subscription { b: String }",
            vec!["CUSTOM_SCALAR_NOT_ALLOWED", "SUBSCRIPTION_FIELD_MISSING_RESOLVER"],
            vec!["CUSTOM_SCALAR_NOT_ALLOWED", "SUBSCRIPTION_FIELD_MISSING_RESOLVER"],
        ),
        (
            "scalar BackingData  type Query { data: BackingData }",
            vec!["BACKING_DATA_MISSING_DIRECTIVE"],
            vec!["BACKING_DATA_MISSING_DIRECTIVE"],
        ),
        ("type Query { a: ID @idOf(type: \"Ghost\") }", vec!["ID_OF_TYPE_NOT_FOUND"], vec!["ID_OF_TYPE_NOT_FOUND"]),
        (
            "type Query { a(b: String): Listings }  type Listings @namespaceType { c: String }",
            vec!["NAMESPACE_TYPE_FIELD_HAS_ARGS"],
            vec!["NAMESPACE_TYPE_FIELD_HAS_ARGS"],
        ),
        (
            "type Query { company: Company }  type Company { user: User }
             type User { name: String @parent  resolved: Company @parent @resolver }",
            vec!["PARENT_FIELD_HAS_CONFLICTING_RESOLVER", "PARENT_FIELD_TYPE_NOT_COMPOSITE"],
            vec![],
        ),
        (
            "type Query { search(query: String!): String }",
            vec!["FIELD_WITH_ARGS_MISSING_RESOLVER"],
            vec!["FIELD_WITH_ARGS_MISSING_RESOLVER"],
        ),
        (
            "type MyConnection @connection { pageInfo: PageInfo! }",
            vec!["CONNECTION_MISSING_EDGES_FIELD"],
            vec!["CONNECTION_MISSING_EDGES_FIELD"],
        ),
        (
            "interface Entity { name: String @resolver }",
            vec!["RESOLVER_ON_INTERFACE_FIELD"],
            vec!["RESOLVER_ON_INTERFACE_FIELD"],
        ),
        (
            "type Profile @resolver { name: String }",
            vec!["RESOLVER_ON_NON_NODE_OBJECT"],
            vec!["RESOLVER_ON_NON_NODE_OBJECT"],
        ),
        (
            "interface Named { name: String @inaccessible }
             type User implements Named { name: String @inaccessible }  type Query { user: User @inaccessible }",
            vec![
                "INACCESSIBLE_FIELD_TYPE_NOT_SCALAR",
                "INACCESSIBLE_IMPLEMENTED_INTERFACE_FIELD",
                "INACCESSIBLE_INTERFACE_FIELD",
            ],
            vec![],
        ),
        (
            "interface Foo { id: ID! }  type A implements Foo { id: ID! }  extend type A implements Node",
            vec!["NODE_INTERFACE_ID_INCONSISTENT"],
            vec!["NODE_INTERFACE_ID_INCONSISTENT"],
        ),
    ] {
        let schema = try_schema(&format!("{PREAMBLE} {sdl}")).unwrap();
        assert_eq!(codes(&default_schema_validator(false, false).validate(&schema)), expected, "{sdl}");
        assert_eq!(codes(&validate_schema_extensions(&schema)), in_extensions, "{sdl}");
    }
}

#[test]
fn only_the_default_validator_looks_at_modules() {
    let schema = schema_of_files(&[
        ("partition/a/directives.graphqls", "directive @testDirective on FIELD_DEFINITION"),
        ("partition/a/scalars.graphqls", "scalar TestScalar"),
        ("application/types.graphqls", "enum E { A }  type Query { a: Int }"),
        ("partition/b/types.graphqls", "extend enum E { B }  type PageInfo { a: Int }"),
    ]);
    let expected = [
        "APPBASE_INPUT_EXTENSION",
        "CUSTOM_SCALAR_NOT_ALLOWED",
        "DIRECTIVE_DEFINED_IN_MODULE",
        "PAGE_INFO_DEFINED_IN_MODULE",
        "SCALAR_DEFINED_IN_MODULE",
    ];
    assert_eq!(codes(&default_schema_validator(false, false).validate(&schema)), expected);
    assert_eq!(codes(&validate_schema_extensions(&schema)), ["CUSTOM_SCALAR_NOT_ALLOWED"]);
}

#[test]
fn strict_mode_and_scope_consistency_are_optional() {
    let page_info = format!(
        "{PREAMBLE} type MyEdge @edge {{ node: Int }}  union U = PageInfo
         type MyConnection @connection {{ edges: [MyEdge] pageInfo: PageInfo! }}"
    );
    let scope = format!("{PREAMBLE} type Query @scope(to: [\"*\"]) {{ a: Int }}  extend type Query {{ b: Int }}");
    for (sdl, strict, consistency, expected) in [
        (&page_info, false, false, vec![]),
        (&page_info, true, false, vec!["PAGE_INFO_IN_UNION"]),
        (&scope, false, false, vec![]),
        (&scope, false, true, vec!["OBJECT_OR_INTERFACE_EXTENSION_SCOPE_DIRECTIVE_MISSING"]),
    ] {
        let schema = try_schema(sdl).unwrap();
        assert_eq!(codes(&default_schema_validator(strict, consistency).validate(&schema)), expected, "{sdl}");
    }
    // The scope of everything needs no field of its own.
    let schema = try_schema(&format!(
        "{PREAMBLE} type Query @scope(to: [\"*\"]) {{ a: Int @inaccessible }}
         extend type Query @scope(to: [\"public\"]) {{ b: Int }}"
    ));
    assert_eq!(codes(&default_schema_validator(false, true).validate(&schema.unwrap())), Vec::<&str>::new());
}
