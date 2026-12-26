use super::try_schema;
use crate::default_schema_factory::DEFAULT_SCALARS;
use crate::schema::validation::default_schema_validator::validate_schema_extensions;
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
fn finds_what_breaks_a_rule() {
    let scalars: String = DEFAULT_SCALARS.iter().map(|name| format!("scalar {name}\n")).collect();
    for (sdl, expected) in [
        ("type Query { a: String }  type Mutation { set(b: Int): String @resolver }", vec![]),
        (&*scalars, vec![]),
        ("type User implements Node @resolver { id: ID! }", vec![]),
        ("type User implements Node { id: ID! }", vec!["NODE_MISSING_RESOLVER"]),
        (
            "scalar URL  type Query { a: URL }  type Subscription { b: String }",
            vec!["CUSTOM_SCALAR_NOT_ALLOWED", "SUBSCRIPTION_FIELD_MISSING_RESOLVER"],
        ),
        ("scalar BackingData  type Query { data: BackingData }", vec!["BACKING_DATA_MISSING_DIRECTIVE"]),
        ("type Query { a: ID @idOf(type: \"Ghost\") }", vec!["ID_OF_TYPE_NOT_FOUND"]),
        (
            "type Query { a(b: String): Listings }  type Listings @namespaceType { c: String }",
            vec!["NAMESPACE_TYPE_FIELD_HAS_ARGS"],
        ),
        (
            "type Query { company: Company }  type Company { user: User }
             type User { name: String @parent  resolved: Company @parent @resolver }",
            vec!["PARENT_FIELD_HAS_CONFLICTING_RESOLVER", "PARENT_FIELD_TYPE_NOT_COMPOSITE"],
        ),
        ("type Query { search(query: String!): String }", vec!["FIELD_WITH_ARGS_MISSING_RESOLVER"]),
        ("type MyConnection @connection { pageInfo: PageInfo! }", vec!["CONNECTION_MISSING_EDGES_FIELD"]),
        ("interface Entity { name: String @resolver }", vec!["RESOLVER_ON_INTERFACE_FIELD"]),
        ("type Profile @resolver { name: String }", vec!["RESOLVER_ON_NON_NODE_OBJECT"]),
        (
            "interface Named { name: String @inaccessible }
             type User implements Named { name: String @inaccessible }  type Query { user: User @inaccessible }",
            vec!["INACCESSIBLE_IMPLEMENTED_INTERFACE_FIELD", "INACCESSIBLE_INTERFACE_FIELD"],
        ),
        (
            "interface Foo { id: ID! }  type A implements Foo { id: ID! }  extend type A implements Node @resolver",
            vec!["NODE_INTERFACE_ID_INCONSISTENT"],
        ),
        (
            "type MyEdge @edge { node: Int cursor: String }  union U = PageInfo
             type MyConnection @connection { edges: [MyEdge] pageInfo: PageInfo! }",
            vec!["PAGE_INFO_IN_UNION"],
        ),
    ] {
        let schema = try_schema(&format!("{PREAMBLE} {sdl}")).unwrap();
        assert_eq!(codes(&validate_schema_extensions(&schema)), expected, "{sdl}");
    }
}
