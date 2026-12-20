use cortenql_graphql::source_location::SourceLocation;
use cortenql_graphql::validation::{ValidationError, ValidationErrorType};

use super::plain_schema;
use crate::api::engine_schema::EngineSchema;
use crate::runtime::incremental::directive_validation::validate_incremental_directives;

fn schema() -> EngineSchema {
    plain_schema(
        "directive @namespaceType on OBJECT
        type Query { item: IncrementalItem, shared: Shared }
        type Mutation { item: IncrementalItem, admin: Admin, admins: [Admin!]!, shared: Shared }
        type Admin @namespaceType { item: IncrementalItem, billing: Billing }
        type Billing @namespaceType { item: IncrementalItem }
        type Shared @namespaceType { item: IncrementalItem }
        type IncrementalItem { value: Int }",
    )
}
fn validate(query: &str) -> Vec<ValidationError> {
    let document = apollo_compiler::ast::Document::parse(query, "query.graphql").unwrap();
    validate_incremental_directives(&document, &schema())
}
#[track_caller]
fn assert_paths(expected: &[&[&str]], query: &str) -> Vec<ValidationError> {
    let errors = validate(query);
    let paths: Vec<_> = errors.iter().map(|error| &error.query_path).collect();
    assert_eq!(expected, paths, "{query}: {errors:?}");
    errors
}

#[test]
fn label_errors_have_the_path_of_the_containing_field() {
    let variable = r#"query($label: String = "details")"#;
    assert_paths(&[&["item"]], &format!("{variable} {{ item {{ ... @defer(label: $label) {{ value }} }} }}"));
    let spread = "{ item { ...Details @defer(label: $label) } } fragment Details on IncrementalItem { value }";
    assert_paths(&[&["item"]], &format!("{variable} {spread}"));
    let nested = "{ renamedItem: item { renamedChild: child { ... @defer(label: $label) { value } } } }";
    assert_paths(&[&["item", "child"]], &format!("{variable} {nested}"));
    let reused = "{ item { ...Details ...Details } }
        fragment Details on IncrementalItem { child { ... @defer(label: $label) { value } } }";
    assert_paths(&[&["Details", "child"]], &format!("{variable} {reused}"));
    assert_paths(&[&[]], &format!("{variable} {{ ... @defer(label: $label) {{ item {{ value }} }} }}"));
}

#[test]
fn duplicate_label_errors_point_to_the_second_use() {
    let experimental = r#"child @useExperimental { ... @defer(label: "same") { value } }"#;
    let stable = r#"... @defer(label: "same") { value }"#;
    assert_paths(&[&["item"]], &format!("{{ item {{ {experimental} {stable} }} }}"));
    assert_paths(&[&["item", "child"]], &format!("{{ item {{ {stable} {experimental} }} }}"));
}

#[test]
fn defer_is_not_allowed_on_mutation_and_subscription_roots() {
    for (operation, root) in [("mutation", "Mutation"), ("subscription", "Subscription")] {
        let check = |expected: &[&[&str]], query: &str| {
            assert_paths(expected, &query.replace("ROOT", root).replace("OPERATION", operation));
        };
        check(&[&[]], "OPERATION { ... @defer { item { value } } }");
        check(&[&[]], "OPERATION { ...Root @defer } fragment Root on ROOT { item { value } }");
        check(&[&[]], "OPERATION { ... { ...Root @defer } } fragment Root on ROOT { item { value } }");
        check(
            &[&["Inner"]],
            "OPERATION { ...Outer }
            fragment Outer on ROOT { ...Inner }
            fragment Inner on ROOT { ... { ... @defer { item { value } } } }",
        );
        check(
            &[&["Outer"]],
            "OPERATION { ...Outer }
            fragment Outer on ROOT { ...Inner @defer }
            fragment Inner on ROOT { item { value } }",
        );
        check(
            &[&["Inner"], &["Outer"]],
            "OPERATION { ...Outer }
            fragment Outer on ROOT { ...Inner ...Inner @defer(if: false) }
            fragment Inner on ROOT { ... @defer { item { value } } }",
        );
    }
}

#[test]
fn defer_is_not_allowed_in_mutation_namespaces() {
    let query = "mutation { admin { renamed: billing { ... @defer { item { value } } } } }";
    let error = assert_paths(&[&["admin", "billing"]], query).remove(0);
    assert_eq!(ValidationErrorType::MisplacedDirective, error.error_type);
    assert_eq!(vec![SourceLocation::new(1, 43, Some("query.graphql".into()))], error.locations);
    let message = "The @defer directive cannot be used on a selection of mutation namespace type 'Billing'.";
    assert_eq!(message, error.message);

    assert_paths(
        &[&["AdminFields", "billing"]],
        "mutation { admin { ...AdminFields ...AdminFields } }
        fragment AdminFields on Admin { billing { ... @defer { item { value } } } }",
    );
    // A fragment counts once for each type of namespace.
    assert_paths(
        &[&["Fields"], &["Fields"]],
        "mutation { admin { ...Fields ...Fields } shared { ...Fields } }
        fragment Fields on Namespace { ... @defer { item { value } } }",
    );
    let list = "mutation { admins { ...Fields @defer } } fragment Fields on Admin { item { value } }";
    assert_paths(&[&["admins"]], list);
    for query in [
        "mutation { admin { ... @defer(if: false) { item { value } } } }",
        "mutation($enabled: Boolean! = false) { admin { ... @defer(if: $enabled) { item { value } } } }",
        "mutation { admin { item { value } ... @defer @skip(if: true) { item { value } } } }",
    ] {
        assert_paths(&[&["admin"]], query);
    }
    assert_paths(
        &[&["AdminFields"], &["AdminFields"]],
        "mutation First { admin { ...AdminFields } }
        mutation Second { admin { ...AdminFields } }
        fragment AdminFields on Admin { ... @defer { item { value } } }",
    );
}

#[test]
fn mutation_results_queries_and_unknown_fields_can_have_defer() {
    for query in [
        "mutation { admin { billing { item { ... @defer { value } } } } }",
        "mutation { admin { item { ...Details @defer } } } fragment Details on IncrementalItem { value }",
        "{ shared { ... @defer { item { value } } } }",
        "mutation { missing { ... @defer { value } } }",
    ] {
        assert_paths(&[], query);
    }
}

#[test]
fn defer_is_not_allowed_below_a_subscription() {
    assert_paths(
        &[&["item", "child"]],
        "subscription { renamedItem: item { renamedChild: child { ... @defer { value } } } }",
    );
    assert_paths(
        &[&["item", "child"]],
        "subscription { item { child { ...Details @defer } } } fragment Details on IncrementalItem { value }",
    );
    assert_paths(
        &[&["Inner", "child"]],
        "subscription { item { ...Outer } }
        fragment Outer on IncrementalItem { ...Inner }
        fragment Inner on IncrementalItem { renamedChild: child { ... @defer { value } } }",
    );
}

#[test]
fn defer_below_a_subscription_can_be_turned_off() {
    for directives in ["@defer(if: false)", "@skip(if: true) @defer", "@include(if: false) @defer"] {
        assert_paths(&[], &format!("subscription {{ item {{ ... {directives} {{ value }} }} }}"));
    }
    for directives in ["@defer(if: true)", "@skip(if: false) @defer", "@include(if: true) @defer"] {
        assert_paths(&[&["item"]], &format!("subscription {{ item {{ ... {directives} {{ value }} }} }}"));
    }
}

/// First the directive, and then the spreads around it, from the inside out.
#[test]
fn subscription_errors_point_to_the_spreads() {
    let query = "subscription { item {\n...Outer } }
fragment Outer on IncrementalItem { child {
...Inner } }
fragment Inner on IncrementalItem {
... @defer { value } }";
    let errors = assert_paths(&[&["Inner"]], query);
    let lines: Vec<_> = errors[0].locations.iter().map(|location| location.line).collect();
    assert_eq!([6, 4, 2], lines[..]);
}

#[test]
fn errors_of_different_kinds_do_not_hide_each_other() {
    let query = "subscription { ... @defer(label: 1) { item { ... @defer { value } } } }";
    let errors = assert_paths(&[&[], &[], &["item"]], query);
    let count = |text: &str| errors.iter().filter(|error| error.message.contains(text)).count();
    assert_eq!((1, 1), (count("root subscription"), count("not supported on subscription")));

    let query = "subscription { ...Root item { ...Root } }
        fragment Root on Subscription { ... @defer { item { value } } }";
    let errors = assert_paths(&[&["Root"], &["Root"]], query);
    assert_eq!(1, errors.iter().filter(|error| error.message.contains("not supported on subscription")).count());
}
