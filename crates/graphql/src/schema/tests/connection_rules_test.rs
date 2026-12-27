use super::{assert_errors, schema, validate, Expected};
use crate::schema::validation::connection_rules::{
    ConnectionArgumentsRule, ConnectionEdgeStructureRule, ConnectionPageInfoRule, ConnectionTypeStructureRule,
    StrictConnectionPageInfoRule,
};
use crate::schema::validation::ValidationRule;

const PAGE_INFO: &str = "type PageInfo {
    hasNextPage: Boolean! hasPreviousPage: Boolean! startCursor: String endCursor: String }";
const CONNECTION: &str = "type MyEdge @edge { node: String }
    type MyConnection @connection { edges: [MyEdge] pageInfo: PageInfo! }";

fn check(rule: impl ValidationRule + 'static, sdl: &str, expected: &[Expected<'_>]) {
    let sdl = format!("directive @connection on OBJECT  directive @edge on OBJECT  {sdl}");
    assert_errors(&validate(rule, &schema(&sdl)), expected, &sdl);
}

#[test]
fn connections_have_edges_and_page_info() {
    let no_edges: Expected = ("CONNECTION_MISSING_EDGES_FIELD", &["MyConnection", "edges"]);
    let no_page_info: Expected = ("CONNECTION_MISSING_PAGE_INFO_FIELD", &["MyConnection", "pageInfo"]);
    let not_an_object: Expected = ("CONNECTION_PAGE_INFO_NOT_AN_OBJECT", &["MyConnection", "pageInfo: PageInfo!"]);
    for (body, expected) in [
        ("@connection { edges: [MyEdge] pageInfo: PageInfo! }", vec![]),
        ("@connection { pageInfo: PageInfo! }", vec![no_edges]),
        (
            "@connection { edges: [PlainEdge] pageInfo: PageInfo! }",
            vec![("CONNECTION_EDGES_TYPE_NOT_EDGE", &["MyConnection", "PlainEdge"][..])],
        ),
        (
            "@connection { edges: MyEdge pageInfo: PageInfo! }",
            vec![("CONNECTION_EDGES_NOT_A_LIST", &["MyConnection", "edges: [MyEdge]"])],
        ),
        ("@connection { edges: [MyEdge] }", vec![no_page_info]),
        (
            "@connection { edges: [MyEdge] pageInfo: PageInfo }",
            vec![("CONNECTION_PAGE_INFO_MUST_BE_NON_NULL", &["MyConnection", "non-null"][..])],
        ),
        ("@connection { edges: [MyEdge] pageInfo: [PageInfo!]! }", vec![not_an_object]),
        ("@connection { edges: [MyEdge] pageInfo: String! }", vec![not_an_object]),
        (
            "@connection { edges: [MyEdge] pageInfo: PlainEdge! }",
            vec![("CONNECTION_PAGE_INFO_OF_OTHER_TYPE", &["MyConnection", "pageInfo: PageInfo!", "PlainEdge"][..])],
        ),
        ("@connection { name: String }", vec![no_edges, no_page_info]),
        ("{ name: String }", vec![]),
    ] {
        let sdl = format!(
            "{PAGE_INFO} type MyEdge @edge {{ node: String }}  type PlainEdge {{ node: String }}
             type MyConnection {body}  type Query {{ items: MyConnection }}"
        );
        check(ConnectionTypeStructureRule, &sdl, &expected);
    }
}

#[test]
fn edges_have_a_node_and_a_cursor() {
    let sdl = "type Good @edge { node: String cursor: String! }  type Plain { cursor: Int }
        type AlsoGood @edge { node: String cursor: ID }  type EdgeA @edge { cursor: String }
        type EdgeB @edge { node: String }  type EdgeC @edge { node: String cursor: Int! }
        directive @idOf(type: String!) on FIELD_DEFINITION  scalar BackingData
        type EdgeD @edge { node: BackingData cursor: ID! @idOf(type: \"Film\") }";
    let expected: [Expected; 5] = [
        ("EDGE_MISSING_NODE_FIELD", &["EdgeA", "node"]),
        ("EDGE_MISSING_CURSOR_FIELD", &["EdgeB", "cursor"]),
        ("EDGE_CURSOR_NOT_A_STRING", &["EdgeC", "cursor"]),
        ("EDGE_NODE_IS_BACKING_DATA", &["EdgeD", "node"]),
        ("EDGE_CURSOR_NOT_A_STRING", &["EdgeD", "without @idOf"]),
    ];
    check(ConnectionEdgeStructureRule, sdl, &expected);
}

#[test]
fn page_info_has_exactly_the_relay_fields() {
    let booleans = "hasNextPage: Boolean! hasPreviousPage: Boolean!";
    let cursors = "startCursor: String endCursor: String";
    let missing = "PAGE_INFO_MISSING_REQUIRED_FIELD";
    let not_boolean = "PAGE_INFO_BOOLEAN_FIELD_MUST_BE_NON_NULL_BOOLEAN";
    let non_null_cursor = "PAGE_INFO_CURSOR_MUST_BE_NULLABLE";
    for (fields, expected) in [
        (format!("{booleans} {cursors}"), vec![]),
        (format!("hasPreviousPage: Boolean! {cursors}"), vec![(missing, &["hasNextPage"][..])]),
        (format!("hasNextPage: Boolean! {cursors}"), vec![(missing, &["hasPreviousPage"])]),
        (booleans.to_owned(), vec![(missing, &["startCursor"]), (missing, &["endCursor"])]),
        (
            format!("hasNextPage: Boolean hasPreviousPage: Boolean! {cursors}"),
            vec![(not_boolean, &["hasNextPage", "Boolean!"])],
        ),
        (
            format!("hasNextPage: Boolean! hasPreviousPage: String! {cursors}"),
            vec![(not_boolean, &["hasPreviousPage"])],
        ),
        (
            format!("{booleans} startCursor: String! endCursor: String"),
            vec![(non_null_cursor, &["startCursor", "nullable"])],
        ),
        (
            format!("{booleans} startCursor: Int endCursor: [String]"),
            vec![
                ("PAGE_INFO_CURSOR_NOT_A_STRING", &["startCursor"]),
                ("PAGE_INFO_CURSOR_NOT_A_STRING", &["endCursor"]),
            ],
        ),
        (format!("hasNextPage: [Boolean]! hasPreviousPage: Boolean! {cursors}"), vec![(not_boolean, &["hasNextPage"])]),
        (format!("{booleans} startCursor: String endCursor: String!"), vec![(non_null_cursor, &["endCursor"])]),
        (
            format!("{booleans} {cursors} totalCount: Int pageSize: Int"),
            vec![("PAGE_INFO_EXTRA_FIELDS", &["totalCount", "pageSize"])],
        ),
        (
            format!("hasNextPage(format: String): Boolean! hasPreviousPage: Boolean! {cursors}"),
            vec![("PAGE_INFO_FIELD_HAS_ARGS", &["hasNextPage"])],
        ),
    ] {
        check(ConnectionPageInfoRule, &format!("type PageInfo {{ {fields} }} {CONNECTION}"), &expected);
    }
    // Only looked at through a connection, and a missing field is for the other rule.
    check(ConnectionPageInfoRule, "type PageInfo { a: Int }", &[]);
    check(ConnectionPageInfoRule, "type MyConnection @connection { edges: [Int] }", &[]);
}

#[test]
fn strictly_page_info_is_in_no_interface_or_union() {
    let with_interface = format!(
        "interface Cursor {{ startCursor: String }}  {} {CONNECTION}",
        PAGE_INFO.replace("type PageInfo", "type PageInfo implements Cursor")
    );
    let in_union =
        format!("{PAGE_INFO} {CONNECTION} type Other {{ name: String }}  union MixedResult = PageInfo | Other");
    check(StrictConnectionPageInfoRule, &format!("{PAGE_INFO} {CONNECTION}"), &[]);
    check(StrictConnectionPageInfoRule, &with_interface, &[("PAGE_INFO_IMPLEMENTS_INTERFACE", &["Cursor"])]);
    check(StrictConnectionPageInfoRule, &in_union, &[("PAGE_INFO_IN_UNION", &["MixedResult"])]);
    check(ConnectionPageInfoRule, &with_interface, &[]);
    check(ConnectionPageInfoRule, &in_union, &[]);
}

#[test]
fn pagination_arguments_are_nullable_and_have_the_usual_types() {
    let code = "CONNECTION_ARG_MUST_BE_NULLABLE";
    let wrong_type = "CONNECTION_ARG_HAS_WRONG_TYPE";
    let default = "CONNECTION_ARG_HAS_DEFAULT";
    for (field, expected) in [
        ("items(first: Int, after: String, last: Int, before: String): MyConnection", vec![]),
        ("items(first: Int!): MyConnection", vec![(code, &["first", "Query.items"][..])]),
        ("items(after: String!): MyConnection", vec![(code, &["after"])]),
        (
            "items(first: Int!, after: String!, last: Int!, before: String!): MyConnection",
            vec![(code, &["first"]), (code, &["after"]), (code, &["last"]), (code, &["before"])],
        ),
        (
            "items(first: String, last: Long, after: Int, before: [String]): MyConnection",
            vec![
                (wrong_type, &["first", "Query.items", "type Int"][..]),
                (wrong_type, &["last"]),
                (wrong_type, &["after", "type String"]),
                (wrong_type, &["before"]),
            ],
        ),
        ("items(after: ID): MyConnection", vec![]),
        ("items(first: Int = 10, after: String): MyConnection", vec![]),
        ("items(first: Int = null, last: Int): MyConnection", vec![]),
        ("items(first: Int = 10, last: Int): MyConnection", vec![(default, &["first", "Query.items", "'last'"][..])]),
        ("items(last: Int = 10, after: String): MyConnection", vec![(default, &["last", "'after'"])]),
        (r#"items(after: ID @idOf(type: "Film")): MyConnection"#, vec![(wrong_type, &["after", "without @idOf"])]),
        ("search(first: Int!): String", vec![]),
        ("items(filter: String!): MyConnection", vec![]),
    ] {
        let sdl = format!(
            "{PAGE_INFO} {CONNECTION} scalar Long  type Query {{ {field} }}
             directive @idOf(type: String!) on ARGUMENT_DEFINITION"
        );
        check(ConnectionArgumentsRule, &sdl, &expected);
    }
}
