//! `fixtures/validation/expected.txt` has queries with the errors that graphql-java 26.2 gives for
//! them: type, query path, locations and message. A `¶` stands for a line break. Only values are written differently:
//! as in the query, where graphql-java has the names of its classes, such as `IntValue{value=1}`.

use crate::ast_node::parse_document;
use crate::graphql_schema::GraphQLSchema;
use crate::validation::{validate_document, ValidationError, ValidationErrorType};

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

/// Both documents are small, and valid otherwise.
#[test]
fn documents_that_take_too_much_work_are_refused() {
    let schema = super::schema(
        "type Query { a: Any } interface Any { next: Any }
        type A implements Any { next: Any } type B implements Any { next: Any }",
    );
    // Every operation looks at all fields of the fragment.
    let operations = |count: usize| {
        let operations: String = (0..count).map(|i| format!("query q{i} {{ ...F }} ")).collect();
        format!("{operations} fragment F on Query {{ {} }}", "__typename ".repeat(count))
    };
    // On each level, the fields below `A` are merged with others than those below `B`.
    let combinations = |levels: usize| {
        let mut text = "{ a { ...F0 } } ".to_owned();
        for i in 0..levels {
            let next = i + 1;
            text += &format!(
                "fragment F{i} on Any {{ ... on A {{ next {{ ...F{next} ...A{i}_{next} }} }}
                    ... on B {{ next {{ ...F{next} ...B{i}_{next} }} }} }} "
            );
            for name in ["A", "B"] {
                for j in next..levels {
                    text += &format!("fragment {name}{i}_{j} on Any {{ next {{ ...{name}{i}_{} }} }} ", j + 1);
                }
                text += &format!("fragment {name}{i}_{levels} on Any {{ __typename }} ");
            }
        }
        text + &format!("fragment F{levels} on Any {{ __typename }}")
    };
    // Each field on the interface is compared with those of each type.
    let types =
        |fields: usize| format!("{{ a {{ {} ... on A {{ next }} ... on B {{ next }} }} }}", "next ".repeat(fields));
    let errors = |text: String| {
        let errors = validate_document(&schema, &parse_document(&text).unwrap());
        Vec::from_iter(errors.into_iter().map(|error| error.error_type))
    };
    for text in [operations(100), combinations(8)] {
        assert!(errors(text).is_empty());
    }
    for text in [operations(2_000), combinations(30), types(300_000)] {
        assert_eq!([ValidationErrorType::TooLarge], errors(text)[..]);
    }
}

/// The fields of all circles together are the same again only after as many levels as the product of their lengths.
#[test]
fn fragments_in_circles_do_not_overflow_the_stack() {
    let lengths = [2, 3, 5, 7, 11, 13, 17];
    let spreads: String = lengths.iter().map(|length| format!("...F{length}_0 ")).collect();
    let mut text = format!("{{ a {{ {spreads} }} }}");
    for length in lengths {
        for i in 0..length {
            text += &format!(" fragment F{length}_{i} on Query {{ a {{ ...F{length}_{} }} }}", (i + 1) % length);
        }
    }
    let errors = validate_document(&super::schema("type Query { a: Query }"), &parse_document(&text).unwrap());
    let is_expected = |error: &ValidationError| {
        matches!(error.error_type, ValidationErrorType::FragmentCycle | ValidationErrorType::SubselectionRequired)
    };
    assert!(!errors.is_empty() && errors.iter().all(is_expected), "{errors:?}");
}

/// Each error repeats a name of the query, so a query with a long one had an answer that is a hundred times as long.
#[test]
fn errors_are_not_much_longer_than_the_query() {
    let schema = super::schema("type Query { a: Query b: Int c: Int }");
    let long = "x".repeat(100_000);
    let conflicts: String = (0..2_000).map(|i| format!("y{i}: b y{i}: c ")).collect();
    let unknown: String = (0..200).map(|i| format!("{long}{i} ")).collect();
    for text in [format!("{{ {long}: a {{ {conflicts} }} }}"), format!("{{ {unknown} }}")] {
        let errors = validate_document(&schema, &parse_document(&text).unwrap());
        let size: usize = errors.iter().map(|error| error.message.len()).sum();
        assert!(size < 500_000, "{size}");
        assert_eq!(ValidationErrorType::MaxValidationErrorsReached, errors.last().unwrap().error_type);
    }
    // A conflict names the places of all its fields.
    let selections: String = (0..98).map(|i| format!("a{i}: a {{ ...F b: c }} ")).collect();
    let text = format!("{{ {selections} }} fragment F on Query {{ {} }}", "b ".repeat(1_000));
    let errors = validate_document(&schema, &parse_document(&text).unwrap());
    let locations: usize = errors.iter().map(|error| error.locations.len()).sum();
    assert!((1_000..20_000).contains(&locations), "{locations}");
    // One error is there in any case.
    let unknown = "x".repeat(1_000_000);
    let errors = validate_document(&schema, &parse_document(&format!("{{ {unknown} }}")).unwrap());
    assert_eq!([ValidationErrorType::FieldUndefined], errors.iter().map(|it| it.error_type).collect::<Vec<_>>()[..]);
}

/// graphql-java accepts these, and the field fails when it is executed. A mutation before it has run by then.
#[test]
fn the_field_of_a_one_of_input_is_not_null() {
    let sdl = "input Choice @oneOf { a: Int b: Int } type Query { x(choice: Choice, choices: [Choice]): Int }";
    let schema = GraphQLSchema::parse(sdl, "test.graphqls").unwrap();
    let messages = |text: &str| -> Vec<String> {
        let errors = validate_document(&schema, &parse_document(text).unwrap());
        errors.iter().map(|error| error.message.clone()).collect()
    };
    let default = |value: &str| format!("query ($choice: Choice = {value}) {{ x(choice: $choice) }}");
    assert_eq!(Vec::<String>::new(), messages(&default("{ a: 1 }")));
    assert_eq!(Vec::<String>::new(), messages(&default("null")));
    let errors = messages(&default("{ a: null }"));
    assert!(matches!(&errors[..], [error] if error.contains("Bad default value")), "{errors:?}");
    for argument in ["choice: { a: null }", "choices: [{ b: 1 }, { a: null }]"] {
        let errors = messages(&format!("{{ x({argument}) }}"));
        let expected = "OneOf type field 'Choice.a' must be non-null.";
        assert!(matches!(&errors[..], [error] if error.contains(expected)), "{errors:?}");
    }
}
