//! Kotlin: `IntrospectionRestrictingPreparsedDocumentProviderTest`.
use apollo_compiler::ast::Document;
use serde_json::json;

use super::harness::*;
use crate::api::document_parser::MAX_DEPTH;
use crate::wiring::document_provider::check_introspections;
use crate::wiring::query_limits::QueryLimits;

/// Whether the operation asks about the schema, and why it may not.
fn check(query: &str, operation_name: Option<&str>) -> (bool, Option<String>) {
    let document = Document::parse(query, "query.graphql").unwrap();
    let (is_introspection, error) = check_introspections(&document, operation_name);
    (is_introspection, error.map(|error| error.message))
}

#[test]
fn queries_can_only_ask_about_the_schema_or_for_data() {
    let mixed = "Introspective queries cannot select non-introspective fields.";
    for (query, expected) in [
        ("query Q { __schema { queryType { name } types { name kind } } }", (true, None)),
        (r#"query Q { __type(name: "User") { name fields { name } } }"#, (true, None)),
        ("query Q { helloWorld user { id name } }", (false, None)),
        ("query Q { helloWorld __typename }", (false, None)),
        ("query Q { helloWorld __schema { queryType { name } } }", (true, Some(mixed))),
        (r#"query Q { helloWorld __type(name: "User") { name } }"#, (true, Some(mixed))),
        (
            "query Q { helloWorld __schema { ...SchemaInfo } } fragment SchemaInfo on __Schema { queryType { name } }",
            (true, Some(mixed)),
        ),
        (
            "query Q { helloWorld ...Root } fragment Root on Query { __schema { queryType { name } } }",
            (true, Some(mixed)),
        ),
        ("query Q { ... { __schema { queryType { name } } } }", (true, None)),
    ] {
        assert_eq!((expected.0, expected.1.map(str::to_owned)), check(query, None), "{query}");
    }
}

#[test]
fn other_operations_cannot_ask_about_the_schema() {
    for (operation, name) in [("mutation", "MUTATION"), ("subscription", "SUBSCRIPTION")] {
        let (_, error) = check(&format!("{operation} Op {{ __schema {{ queryType {{ name }} }} }}"), None);
        assert_eq!(Some(format!("{name} operations cannot introspect the schema.")), error);
    }
}

#[test]
fn the_named_operation_is_checked() {
    let document = "query Introspection { __schema { queryType { name } } }
        query Data { helloWorld }
        query Mixed { helloWorld __schema { queryType { name } } }";
    assert_eq!((true, None), check(document, Some("Introspection")));
    assert_eq!((false, None), check(document, Some("Data")));
    assert!(check(document, Some("Mixed")).1.is_some());
    assert_eq!((true, None), check(document, None));
    assert_eq!((true, None), check(document, Some("")));
}

#[tokio::test]
async fn the_engine_refuses_mixed_queries_and_invalid_documents() {
    let runner = module("extend type Query { hello: String }").value("Query.hello", json!("world")).engine();
    for (query, message, classification) in [
        (
            "{ hello __schema { queryType { name } } }",
            "Introspective queries cannot select non-introspective fields.",
            "ValidationError",
        ),
        ("{ missing }", "Field 'missing' in type 'Query' is undefined", "ValidationError"),
        ("{ hello", "Invalid syntax", "InvalidSyntax"),
        ("", "Invalid syntax", "InvalidSyntax"),
    ] {
        let result = runner.run(query).await;
        assert!(result.data.is_none(), "{query}");
        assert_eq!(1, result.errors.len(), "{query}: {:?}", errors(&result));
        assert!(result.errors[0].message.contains(message), "{query}: {:?}", errors(&result));
        assert_eq!(classification, result.errors[0].error_type.as_str(), "{query}");
    }
}

#[tokio::test]
async fn errors_are_located_by_characters() {
    let runner =
        module("extend type Query { hello(to: String): String }").value("Query.hello", json!("world")).engine();
    for (query, column) in
        [("{ hello(to: \"ü😀\") { x } }", 3), ("{ a: hello(to: \"ü😀\") x }", 22), ("{ hello(to: \"ü😀\") ( }", 19)]
    {
        let result = runner.run(query).await;
        let location = &result.errors[0].locations.as_ref().unwrap()[0];
        assert_eq!((1, column), (location.line, location.column), "{query}: {:?}", errors(&result));
    }
}

#[tokio::test]
async fn a_variable_counts_wherever_it_is_used() {
    let schema = "extend type Query { a(texts: [String], json: JSON): Int }";
    let resolver = || Resolver::new(|_| async { Ok(json!(1)) });
    let engine = |bytes| {
        module(schema).field("Query.a", resolver()).config(|c| c.query_limits.max_argument_bytes = bytes).engine()
    };
    let long = "x".repeat(1_000);
    let ten_fields: String = (0..10).map(|i| format!("a{i}: a(texts: [$v]) ")).collect();
    let queries = [
        ten_fields,
        format!("a(texts: [{}])", "$v ".repeat(10)),
        format!("a(json: {{ list: [{}] }})", "$v ".repeat(10)),
        format!("a(texts: [$v]) {}", (0..9).map(|i| format!("b{i}: a(texts: [\"{long}\"]) ")).collect::<String>()),
    ];
    for query in queries {
        let query = format!("query($v: String) {{ {query} }}");
        let refused = engine(9_999).run_with(&query, json!({"v": long})).await;
        assert!(errors(&refused)[0].contains("and only 9999 are allowed"), "{query}: {:?}", errors(&refused));
        assert!(!refused.is_data_present);
        let accepted = engine(12_000).run_with(&query, json!({"v": long})).await;
        assert!(errors(&accepted).is_empty(), "{query}: {:?}", errors(&accepted));
    }
}

/// Each object of a list can need the arguments again, so what a small query can make of itself is limited too.
#[tokio::test]
async fn a_small_query_can_have_less_arguments() {
    let resolver = Resolver::new(|_| async { Ok(json!(1)) });
    let engine = module("extend type Query { a(texts: [String]): Int }").field("Query.a", resolver).engine();
    let query = |uses: usize| format!("query($v: String) {{ a(texts: [{}]) }}", "$v ".repeat(uses));
    let run = |uses, length| {
        let (engine, query) = (&engine, query(uses));
        async move { errors(&engine.run_with(&query, json!({ "v": "x".repeat(length) })).await) }
    };
    assert!(run(1_000, 3_000).await[0].contains("A variable counts wherever it is used"));
    assert!(run(1_000, 900).await.is_empty());
    assert!(run(8, 3_000_000).await.is_empty());
}

#[tokio::test]
async fn default_values_count_as_well() {
    let long = "x".repeat(1_000);
    let schema = format!(
        r#"extend type Query {{ a(all: [In], own: String = "{long}"): Int, b(one: In): Int }}
        input In {{ text: String = "{long}", below: In }}"#
    );
    let resolver = || Resolver::new(|_| async { Ok(json!(1)) });
    let engine = |bytes| {
        let module = module(&schema).field("Query.a", resolver()).field("Query.b", resolver());
        module.config(|c| c.query_limits.max_argument_bytes = bytes).engine()
    };
    for query in [
        "{ a(all: [{}, {}, {}, {}, {}, {}, {}, {}, {}]) }".to_owned(),
        "{ b(one: { below: { below: { below: { below: { below: { below: { below: { below: { below: {} } } } } } } } } }) }".to_owned(),
        format!("{{ {} }}", (0..10).map(|i| format!("a{i}: a ")).collect::<String>()),
        format!("{{ {} }} fragment F on Query {{ b(one: {{}}) }}", "x: __typename ...F ".repeat(10)),
        // A variable without a value leaves the default.
        format!("query($unset: String) {{ a(all: [{}]) }}", "{ text: $unset } ".repeat(9)),
        format!("query($unset: String) {{ {} }}", (0..10).map(|i| format!("a{i}: a(own: $unset) ")).collect::<String>()),
    ] {
        let refused = engine(9_999).run(&query).await;
        assert!(errors(&refused)[0].contains("and only 9999 are allowed"), "{query}: {:?}", errors(&refused));
        let accepted = engine(12_500).run(&query).await;
        assert!(errors(&accepted).is_empty(), "{query}: {:?}", errors(&accepted));
    }
    // Variables are refused before they get their default values.
    let query = "query($all: [In]) { a(all: $all, own: null) }";
    let refused = engine(9_999).run_with(query, json!({ "all": vec![json!({}); 10] })).await;
    assert!(errors(&refused)[0].contains("and only 9999 are allowed"), "{:?}", errors(&refused));
    let accepted = engine(12_500).run_with(query, json!({ "all": vec![json!({}); 10] })).await;
    assert!(errors(&accepted).is_empty(), "{:?}", errors(&accepted));
    // A default value that is not used does not count.
    engine(9_999).assert_data(r#"{ b(one: { text: "short" }) }"#, json!({ "b": 1 })).await;
}

/// An object uses the default values of its own type, which can be others than those of the interface.
#[tokio::test]
async fn default_values_of_the_types_of_an_interface_count() {
    let long = "x".repeat(1_000);
    let schema = format!(
        r#"extend type Query {{ all: [Item] }}
        interface Item {{ text(a: String = "short"): Int, below: Item }}
        type Small implements Item {{ text(a: String = "short"): Int, below: Small }}
        type Large implements Item {{ text(a: String = "{long}", b: String = "{long}"): Int, below: Large }}"#
    );
    let engine = |bytes| {
        let all = |call: Call| async move { Ok(vec![call.new_object("Small", json!({ "text": 1, "below": null }))]) };
        let module = module(&schema).field("Query.all", Resolver::new(all));
        module.config(|c| c.query_limits.max_argument_bytes = bytes).engine()
    };
    let five = |field: &str| (0..5).map(|i| format!("a{i}: {field} ")).collect::<String>();
    for query in [
        format!("{{ all {{ {} }} }}", five("text")),
        format!("{{ all {{ below {{ {} }} }} }}", five("text")),
        format!("query($unset: String) {{ all {{ {} }} }}", five("text(a: $unset)")),
        format!("{{ all {{ ...F }} }} fragment F on Item {{ {} }}", five("text")),
    ] {
        let refused = engine(9_999).run(&query).await;
        let refused = errors(&refused);
        assert!(refused.first().is_some_and(|it| it.contains("and only 9999 are allowed")), "{query}: {refused:?}");
        let accepted = engine(12_000).run(&query).await;
        assert!(errors(&accepted).is_empty(), "{query}: {:?}", errors(&accepted));
    }
    // Objects of another type do not count.
    let small = format!("{{ all {{ ... on Small {{ {} }} }} }}", five("text"));
    let accepted = engine(9_999).run(&small).await;
    assert!(errors(&accepted).is_empty(), "{:?}", errors(&accepted));
}

/// Validation counts how deep selections are, but not the values of arguments.
#[tokio::test]
async fn arguments_can_only_be_nested_as_deep_as_the_parser_allows() {
    let resolver = Resolver::new(|_| async { Ok(json!(1)) });
    let engine = module("extend type Query { a(json: JSON): Int }").field("Query.a", resolver).engine();
    let query = |depth: usize| format!("{{ a(json: {}1{}) }}", "{x: ".repeat(depth), "}".repeat(depth));
    engine.assert_data(&query(MAX_DEPTH - 1), json!({"a": 1})).await;
    let refused = engine.run(&query(MAX_DEPTH + 1)).await;
    assert_eq!("InvalidSyntax", refused.errors[0].error_type.as_str());
}

#[tokio::test]
async fn queries_that_ask_for_too_much_are_refused() {
    let engine = |change: fn(&mut QueryLimits)| {
        let module = module("extend type Query { a: Int nested: Nested } type Nested { query: Query }");
        module.value("Query.a", json!(1)).config(|config| change(&mut config.query_limits)).engine()
    };
    let by_default = |_: &mut QueryLimits| {};
    // Each fragment spreads the next one twice, so this stands for more than 16,000 fields.
    let fragment = |i| {
        format!(
            "fragment F{i} on Query {{ x: nested {{ query {{ ...F{0} }} }} y: nested {{ query {{ ...F{0} }} }} }} ",
            i + 1
        )
    };
    let fragments = format!("{{ ...F0 }} {} fragment F12 on Query {{ a }}", (0..12).map(fragment).collect::<String>());
    let below_itself =
        "{ __type(name: \"Query\") { ...T } } fragment T on __Type { fields { type { fields { name } } } }";
    let schema_often: String = (0..200).map(|i| format!("s{i}: __schema {{ types {{ name }} }} ")).collect();
    // The query of GraphiQL and most tools.
    let graphiql = "query IntrospectionQuery {
            __schema {
                description queryType { name } mutationType { name } subscriptionType { name }
                types { ...FullType }
                directives { name description isRepeatable locations args(includeDeprecated: true) { ...InputValue } }
            }
        }
        fragment FullType on __Type {
            kind name description specifiedByURL isOneOf
            fields(includeDeprecated: true) {
                name description args(includeDeprecated: true) { ...InputValue } type { ...TypeRef }
                isDeprecated deprecationReason
            }
            inputFields(includeDeprecated: true) { ...InputValue }
            interfaces { ...TypeRef }
            enumValues(includeDeprecated: true) { name description isDeprecated deprecationReason }
            possibleTypes { ...TypeRef }
        }
        fragment InputValue on __InputValue {
            name description type { ...TypeRef } defaultValue isDeprecated deprecationReason
        }"
    .to_owned()
        + &format!("fragment TypeRef on __Type {{ {} kind name {} }}", "kind name ofType {".repeat(9), "}".repeat(9));
    let deferred =
        |count: usize| format!("{{ {} }}", "...F ".repeat(count)) + " fragment F on Query { ... @defer { a } }";
    let three_lists = "{ __schema { types { interfaces { possibleTypes { name } } } } }";
    let nested_introspection = "{ nested { query { __schema { types { name } } } } }";
    let cases: [(fn(&mut QueryLimits), &str, Option<&str>); 13] = [
        (by_default, &fragments, Some("only 10000 are allowed. A fragment counts wherever it is used")),
        (by_default, below_itself, Some("cannot select 'fields' below 'fields'")),
        (by_default, three_lists, Some("cannot select 'possibleTypes' below 'types' and 'interfaces'")),
        (by_default, "{ __type(name: \"Query\") { fields { type { possibleTypes { name } } } } }", None),
        (by_default, &format!("{{ {schema_often} }}"), Some("selects 600 fields about the schema, and only 500")),
        (by_default, &graphiql, None),
        (by_default, &deferred(100), None),
        (by_default, &deferred(101), Some("defers 101 fragments, and only 100 are allowed")),
        (|limits| limits.max_fields = 2, "{ a b: a }", None),
        (|limits| limits.max_fields = 2, "{ a b: a c: a }", Some("selects 3 fields, and only 2 are allowed")),
        (|limits| limits.max_depth = 1, "{ nested { __typename } }", Some("nests 2 fields, and only 1 are allowed")),
        (|limits| limits.allows_introspection = false, nested_introspection, Some("Introspection has been disabled")),
        (|limits| limits.allows_introspection = false, "{ __typename }", None),
    ];
    for (limits, query, expected) in cases {
        let errors = errors(&engine(limits).run(query).await);
        match expected {
            Some(expected) => assert!(errors.len() == 1 && errors[0].contains(expected), "{query}: {errors:?}"),
            None => assert!(errors.is_empty(), "{query}: {errors:?}"),
        }
    }
}
