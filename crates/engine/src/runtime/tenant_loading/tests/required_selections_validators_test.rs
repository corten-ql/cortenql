// Ported from RequiredSelectionsDoNotUseDeferTest.kt, RequiredSelectionsAreSchematicallyValidTest.kt
// and RequiredSelectionsAreAcyclicTest.kt
use serde_json::json;
use viaduct_errors::throwable::{IllegalArgumentException, Throwable};
use viaduct_graphql::validation::ValidationErrorType::{self, *};

use super::{assert_contains, at, registry, schema, Variables};
use crate::api::selection_set_variable::SelectionSetVariable;
use crate::api::selections_parser::parse_selections;
use crate::api::variables_resolver::{constant, from_selection_set_variables};
use crate::runtime::tenant_loading::executor_validator::RequiredSelectionsValidationCtx;
use crate::runtime::tenant_loading::required_selection_set_graph::RequiredSelectionsCycleException;
use crate::runtime::tenant_loading::required_selections_validators::{
    RequiredSelectionsAreAcyclic, RequiredSelectionsAreInvalid, RequiredSelectionsAreSchematicallyValid,
    RequiredSelectionsDoNotUseDefer,
};
use crate::runtime::tenant_loading::validator::Validator;
use crate::runtime::tests::mock_registry::MockRegistry;
use crate::runtime::tests::{failure, map, plain_schema};

fn context(coordinate: &str, mock: MockRegistry) -> RequiredSelectionsValidationCtx {
    RequiredSelectionsValidationCtx { coordinate: at(coordinate), registry: registry(mock) }
}

#[test]
fn defer_is_rejected() {
    let validate = |coordinate, mock| RequiredSelectionsDoNotUseDefer.validate(&context(coordinate, mock));
    let mock = MockRegistry::default;
    let query = "... on Query @defer { __typename }";
    let error = validate("User.name", mock().field_resolver_on("Query", "User.name", query, vec![]));
    let error = failure::<IllegalArgumentException>(error);
    assert_contains(
        &error,
        &["User.name", "@defer is not allowed in required selection sets.", "@defer in fragment 'Main' at"],
    );
    let user = "... on User @defer { __typename }";
    let both = mock().field_resolver("User.name", "__typename", vec![]).field_checker("User.name", user, vec![]);
    assert_contains(&failure::<IllegalArgumentException>(validate("User.name", both)), &["User.name"]);
    let error = failure::<IllegalArgumentException>(validate("User", mock().type_checker("User", user, vec![])));
    assert_contains(&error, &["Required selections for User must resolve synchronously"]);

    for coordinate in ["User.name", "User", "User.missing"] {
        let valid = mock()
            .field_resolver("User.name", "__typename", vec![])
            .field_checker("User.name", "__typename", vec![])
            .type_checker("User", "__typename", vec![]);
        validate(coordinate, valid).unwrap();
    }
}

fn validate_schematically(
    sdl: &str,
    coordinate: &str,
    selections: &str,
    variables: Variables,
) -> Result<(), Throwable> {
    let schema = plain_schema(&format!("directive @parent on FIELD_DEFINITION {sdl}"));
    let mock = match coordinate.contains('.') {
        true => MockRegistry::default().field_checker(coordinate, selections, variables),
        false => MockRegistry::default().type_checker(coordinate, selections, variables),
    };
    RequiredSelectionsAreSchematicallyValid::new(schema).validate(&context(coordinate, mock))
}

const PARENTS: &str = "type Query { user: User }
    type User { id: ID, parent: Company @parent }
    type Company { companyName: String, parent: Organization @parent }
    type Organization { name: String }";

#[test]
fn schematically_valid_selections() {
    let query = "type Query { x: Int, y: Int, q: Query }";
    for (sdl, coordinate, selections) in [
        (query, "Query.x", "y"),
        (query, "Query.x", "q { y }"),
        (query, "Query.x", "fragment Main on Query { __typename }"),
        (query, "Query.x", "fragment _ on Query { __typename }"),
        (query, "Query.x", "fragment Main on Query { ...F } fragment F on Query { __typename }"),
        (PARENTS, "User.id", "fragment Main on User { id parent { companyName } }"),
        (PARENTS, "User.id", "fragment Main on User { id parent { parent { name } } }"),
    ] {
        validate_schematically(sdl, coordinate, selections, vec![]).unwrap();
    }
    // The document does not define the variables. They are validated elsewhere.
    let variables = vec![constant(map(json!({ "varz": 1 })))];
    validate_schematically("type Query { x: Int, y(z: Int): Int }", "Query.x", "y(z: $varz)", variables).unwrap();
}

#[test]
fn schematically_invalid_selections() {
    let x = "type Query { x: Int }";
    let q = "type Query { x: Int, q: Query }";
    let cases: &[(&str, &str, &str, ValidationErrorType)] = &[
        (x, "Query.x", "y", FieldUndefined),
        (x, "Query", "y", FieldUndefined),
        ("type Query { x: Int, y: Int }", "Query.x", "y { __typename }", SubselectionNotAllowed),
        (q, "Query.x", "q", SubselectionRequired),
        (x, "Query.x", "...Fragment", UndefinedFragment),
        (
            "type Query { x: Int, q: Query } type Foo { x: Int }",
            "Query.x",
            "fragment F on Foo { x } fragment Main on Query { ...F }",
            InvalidFragmentType,
        ),
        (q, "Query.x", "fragment Main on Query { x, ...Main }", FragmentCycle),
        ("type Query { x: Int, y(z: Int): Int }", "Query.x", "y(z: \"str\")", WrongType),
        (x, "Query.x", "... on Missing { x }", UnknownType),
        (x, "Query.x", "... on String { x }", InlineFragmentTypeConditionInvalid),
        (x, "Query.x", "fragment Main on Query { ...F } fragment F on Missing { x }", UnknownType),
        (x, "Query.x", "fragment Main on Query { x } fragment Unused on Query { __typename }", UnusedFragment),
        (PARENTS, "User.id", "fragment Main on User { id parent { notACompanyField } }", FieldUndefined),
        (
            "input Inp @oneOf { a: Int, b: Int } type Query { x(inp: Inp): Int }",
            "Query.x",
            "x(inp: { a: 1, b: 2 })",
            WrongType,
        ),
        ("type Query { x: Int, y(z: Int!): Int }", "Query.x", "y(z: null)", NullValueForNonNullArgument),
    ];
    for (sdl, coordinate, selections, expected) in cases {
        let error = validate_schematically(sdl, coordinate, selections, vec![]);
        let error = failure::<RequiredSelectionsAreInvalid>(error);
        let errors = &error.downcast_ref::<RequiredSelectionsAreInvalid>().unwrap().errors;
        assert_eq!(*expected, errors[0].error_type, "{selections}");
    }
    let error = validate_schematically(x, "Query.x", "y", vec![]).unwrap_err();
    assert_contains(&error, &["Coordinate Query.x ", "FieldUndefined", "Main/y"]);
}

#[track_caller]
fn validate_cycles(sdl: &str, coordinates: &[&str], mock: MockRegistry) -> Result<(), Throwable> {
    let validator = RequiredSelectionsAreAcyclic::new(schema(sdl));
    let registry = registry(mock);
    coordinates.iter().try_for_each(|coordinate| {
        validator.validate(&RequiredSelectionsValidationCtx { coordinate: at(coordinate), registry: registry.clone() })
    })
}

/// Checkers start with `check`. `Query for Foo.c` is the resolver of `Foo.c` with selections on `Query`.
fn mock_of(entries: &[(&str, &str)]) -> MockRegistry {
    entries.iter().fold(MockRegistry::default(), |mock, (target, selections)| {
        if let Some(checker) = target.strip_prefix("check ") {
            return match checker.contains('.') {
                true => mock.field_checker(checker, selections, vec![]),
                false => mock.type_checker(checker, selections, vec![]),
            };
        }
        match target.split_once(" for ") {
            Some((on, coordinate)) => mock.field_resolver_on(on, coordinate, selections, vec![]),
            None => mock.field_resolver(target, selections, vec![]),
        }
    })
}

fn check_all(sdl: &str, entries: &[(&str, &str)]) -> Result<(), Throwable> {
    let coordinates: Vec<&str> = entries
        .iter()
        .map(|(target, _)| target.strip_prefix("check ").unwrap_or(target))
        .map(|target| target.split_once(" for ").map_or(target, |(_, coordinate)| coordinate))
        .collect();
    validate_cycles(sdl, &coordinates, mock_of(entries))
}

#[test]
fn acyclic_selections() {
    let foo = "extend type Query { i: Int f: Foo } type Foo { i: Int s: String }";
    let cases: &[(&str, &[(&str, &str)])] = &[
        ("type Subject { x: Int }", &[]),
        ("type Obj { x: Int } type Subject { x: Int obj: Obj }", &[("Subject.x", "obj { x }")]),
        (
            "type Obj { x: Int y: Int } type Subject { x: Int y: Int obj: Obj }",
            &[("Subject.x", "obj { x }"), ("Subject.y", "obj { y }")],
        ),
        (
            "type Obj { x: Int y: Int } type Subject { x: Int y: Int z: Int obj: Obj }",
            &[("Subject.x", "y z"), ("Subject.y", "obj { y }")],
        ),
        (
            "type Obj { a: Int } type Subject { x: Int y: Obj z: Int h: Int }",
            &[("Subject.x", "y { a } z"), ("Subject.y", "h")],
        ),
        ("type Subject { x: Int }", &[("Subject.x", "__typename")]),
        ("type Subject { subj: Subject x: Int }", &[("Subject.x", "subj { subj { subj { __typename } } }")]),
        (
            "type Other { subj: Subject } type Subject { other: Other, x: Int }",
            &[("Subject.x", "other { subj { other { subj { __typename } } } }")],
        ),
        (
            "type Obj { subj: Subject } type Subject { obj: Obj, x: Int, y: Int }",
            &[("Subject.x", "obj { subj { y } }"), ("Subject.y", "obj { subj { __typename } }")],
        ),
        ("type Subject { x: Int u: Union } union Union = Subject", &[("Subject.x", "u { __typename }")]),
        ("type Subject { x: Int foo: Foo } type Foo { y: String }", &[("check Subject", "x foo { y }")]),
        ("type Subject { x: Int s: Subject }", &[("check Subject", "s { x }")]),
        (foo, &[("check Foo", "s"), ("Query for Foo.s", "i"), ("check Query.i", "f { i }")]),
    ];
    for (sdl, entries) in cases {
        check_all(sdl, entries).unwrap_or_else(|error| panic!("{entries:?}: {error}"));
    }
}

#[test]
fn cyclic_selections() {
    let foo = "extend type Query { i: Int f: Foo b: Boolean } type Foo { i: Int s: String }";
    let interface = "type Subject implements Interface { x: Int, iface: Interface } interface Interface { x: Int }";
    let cases: &[(&str, &[(&str, &str)])] = &[
        ("type Subject { x: Int }", &[("Subject.x", "x")]),
        (interface, &[("Subject.x", "iface { x }")]),
        (interface, &[("Subject.x", "iface { ... on Subject { x } }")]),
        (
            "type Subject { x: Int, union: Union } union Union = Subject",
            &[("Subject.x", "union { ... on Subject { x } }")],
        ),
        (
            "extend type Query { i: Int, f: Foo } type Foo { c: Int }",
            &[("Query.i", "f { c }"), ("Query for Foo.c", "i")],
        ),
        (foo, &[("check Foo", "s"), ("Query for Foo.s", "i"), ("Query.i", "f { i }")]),
        (
            foo,
            &[("check Foo", "s"), ("Query for Foo.s", "i"), ("check Query.i", "b"), ("Query.b", "f { i }")],
        ),
        ("type Subject { x: Int s: Subject }", &[("check Subject", "x"), ("Subject.x", "s { x }")]),
        ("type Foo { a: Int, b: Int }", &[("check Foo", "a"), ("check Foo.a", "b"), ("Foo.b", "a")]),
    ];
    for (sdl, entries) in cases {
        let error = check_all(sdl, entries);
        assert!(error.is_err(), "{entries:?}");
        failure::<RequiredSelectionsCycleException>(error);
    }
}

fn from_object(type_name: &str, selections: &str, name: &str, path: &str) -> Variables {
    let variable = SelectionSetVariable::from_object_field(name, path);
    let selections = parse_selections(type_name, selections).unwrap();
    from_selection_set_variables(Some(&selections), None, &[variable], false, None).unwrap()
}
fn from_query(selections: &str, name: &str, path: &str) -> Variables {
    let variable = SelectionSetVariable::from_query_field(name, path);
    let selections = parse_selections("Query", selections).unwrap();
    from_selection_set_variables(None, Some(&selections), &[variable], false, None).unwrap()
}

#[test]
fn selections_of_variables_without_a_cycle() {
    let sdl = "extend type Query { data: Int } type Subject { field(x: Int): Int, otherField(x: Int): Int, data: Int }";
    for variables in [from_query("data", "varx", "data"), from_object("Subject", "data", "varx", "data")] {
        let mock = MockRegistry::default().field_resolver("Subject.field", "otherField(x: $varx)", variables);
        validate_cycles(sdl, &["Subject.field"], mock).unwrap();
    }
}

#[test]
fn cycles_through_the_selections_of_variables() {
    let mock = MockRegistry::default;
    let through_object = mock()
        .field_resolver("Subject.a", "c(x: $varx)", from_object("Subject", "b(x: 1)", "varx", "b"))
        .field_resolver("Subject.b", "c(x: $varx)", from_object("Subject", "a(x: 2)", "varx", "a"));
    let through_query = mock()
        .field_resolver("Subject.field", "field(x: $varx)", from_query("b(x: 1)", "varx", "b"))
        .field_resolver("Query.b", "a(x: $vary)", from_query("a(x: 2)", "vary", "a"));
    let mixed = mock()
        .field_resolver("Subject.a", "a(x: $varx)", from_query("b(x: 1)", "varx", "b"))
        .field_resolver("Query.b", "b(x: $vary)", from_object("Subject", "b(x: 2)", "vary", "b"))
        .field_resolver("Subject.b", "a(x: $varz)", from_object("Subject", "a(x: 3)", "varz", "a"));
    let with_checker = mock().field_checker("Subject.a", "b", vec![]).field_resolver(
        "Subject.b",
        "c(x: $varx)",
        from_object("Subject", "a(x: 1)", "varx", "a"),
    );
    let sdl = "extend type Query { a(x: Int): Int, b(x: Int): Int }
        type Subject { field(x: Int): Int, a(x: Int): Int, b(x: Int): Int, c(x: Int): Int }";
    for (coordinate, mock) in [
        ("Subject.a", through_object),
        ("Subject.field", through_query),
        ("Subject.a", mixed),
        ("Subject.a", with_checker),
    ] {
        failure::<RequiredSelectionsCycleException>(validate_cycles(sdl, &[coordinate], mock));
    }
}
