//! Upstream: `ParsedSelectionsTest`, `SelectionsParserUtilsTest` and `DeferUsageTest`.
use apollo_compiler::ast::{Document, OperationType};
use cortenql_errors::throwable::{IllegalArgumentException, IllegalStateException, Throwable};

use crate::ast_node::{parse_document, InvalidSyntaxException};
use crate::defer_usage::find_defer_usages;
use crate::extensions::add_type_name;
use crate::parsed_selections::{FragmentDefinitions, ParsedSelections};
use crate::selections_parser::{
    classify, classify_requirement, find_entry_point_fragment, inline_reachable_fragments, is_shorthand_form,
    normalize_to_fragment_document, parse_operation_selections, wrap_shorthand_as_fragment, SelectionsForm,
};

fn try_parse(type_name: &str, document: &str) -> Result<ParsedSelections, Throwable> {
    ParsedSelections::from_document(type_name, &parse_document(document)?)
}

fn parse(document: &str) -> ParsedSelections {
    try_parse("Query", document).unwrap()
}

fn compact(document: &Document) -> String {
    document.serialize().no_indent().to_string().split_whitespace().collect::<Vec<_>>().join(" ")
}

fn assert_same_document(actual: &Document, expected: &str) {
    assert_eq!(compact(actual), compact(&parse_document(expected).unwrap()));
}

fn sorted(names: impl IntoIterator<Item = impl ToString>) -> Vec<String> {
    let mut names: Vec<String> = names.into_iter().map(|name| name.to_string()).collect();
    names.sort();
    names
}

// ---- ParsedSelections ----

#[test]
fn empty() {
    let empty = ParsedSelections::empty("Query");
    assert!(empty.selections.is_empty());
    assert!(empty.fragments.is_empty());
    assert!(empty.to_document().definitions.is_empty());
    assert!(empty.collect_variable_references().is_empty());
    assert_eq!(empty.filter_to_path::<&str>(&[]).unwrap(), None);
}

#[test]
fn collect_variable_references_follows_fragments() {
    let cases: [(&str, &[&str]); 3] = [
        (
            "fragment Main on Query { ...Part @include(if: $include) ...Part @skip(if: $skip) }
             fragment Part on Query { field(value: $value) }
             fragment Unused on Query { field(value: $ignored) }",
            &["include", "skip", "value"],
        ),
        (
            "fragment Main on Query { ...First }
             fragment First on Query { field(value: $first) ...Second }
             fragment Second on Query { field(value: $second) ...First }",
            &["first", "second"],
        ),
        (
            "fragment Main on Query { ...Missing @include(if: $include) ...Known }
             fragment Known on Query { field(value: $value) }",
            &["include", "value"],
        ),
    ];
    for (document, expected) in cases {
        assert_eq!(sorted(parse(document).collect_variable_references()), expected);
    }
}

#[test]
fn from_document_rejects_documents_that_are_not_selections() {
    let rejected = [
        ("fragment Main on Bar { x }", "must be on type Query"),
        (
            "fragment X on X { a } fragment X on X { b } fragment Main on Query { c }",
            "repeated definitions for fragments with names: [X]",
        ),
        ("fragment Query on Query { x } query Q { ...Query }", "may only contain fragment definitions"),
    ];
    for (document, message) in rejected {
        let error = try_parse("Query", document).unwrap_err();
        assert!(error.is::<IllegalArgumentException>() && error.to_string().contains(message), "{error}");
    }
    assert!(try_parse("Query", "fragment Main on {").unwrap_err().is::<InvalidSyntaxException>());
}

#[test]
fn to_document_contains_every_fragment() {
    for document in [
        "fragment Main on Query { field }",
        "fragment Main on Query { field ...Other } fragment Other on Foo { field }",
    ] {
        assert_same_document(&parse(document).to_document(), document);
    }
}

#[test]
fn filter_to_path() {
    let nested = "fragment Main on Query { a1 { b1 { c1 c2 } b2 { c3 c4 } } a2 }";
    let fragments = "
        fragment Main on Query { a { ...A } }
        fragment A on A { a1, a2, b { ...B } }
        fragment B on B { b1, b2 }
    ";
    let directives = "fragment Main on Query { a @dir(a:1) { b @dir(b:2) } }";
    let alias = "fragment Main on Query { myAlias: original { sub } }";
    let cases: &[(&str, &[&str], Option<&str>)] = &[
        ("fragment Main on Query { field }", &[], Some("{ field }")),
        ("fragment Main on Query { foo }", &["bar"], None),
        ("fragment Main on Query { foo }", &["foo", "bar"], None),
        (nested, &["a1", "b2", "c4"], Some("{ a1 { b2 { c4 } } }")),
        (nested, &["a1", "b2"], Some("{ a1 { b2 { c3 c4 } } }")),
        (fragments, &["a", "b", "b1"], Some("{ a { ... on A { b { ... on B { b1 } } } } }")),
        (fragments, &["a"], Some("{ a { ... on A { a1 a2 b { ... on B { b1 b2 } } } } }")),
        (directives, &["a", "b"], Some("{ a @dir(a:1) { b @dir(b:2) } }")),
        (
            "fragment Main on Query { ...A @dir(foo:1) } fragment A on A { a1 }",
            &["a1"],
            Some("{ ... on A @dir(foo:1) { a1 } }"),
        ),
        (alias, &["myAlias", "sub"], Some("{ myAlias: original { sub } }")),
        (alias, &["original"], None),
    ];
    for (document, path, expected) in cases {
        let expected = expected.map(|selections| parse(&format!("fragment Main on Query {selections}")));
        assert_eq!(parse(document).filter_to_path(path).unwrap(), expected, "{document} {path:?}");
    }
}

#[test]
fn filter_to_path_fails_for_missing_and_cyclic_fragments() {
    for document in [
        "fragment Main on Query { ...Missing }",
        "fragment Main on Query { ...A } fragment A on Query { ...B } fragment B on Query { ...A }",
        "fragment Main on Query { ...A } fragment A on Query { a { ...A } }",
    ] {
        let error = parse(document).filter_to_path(&["a"]).unwrap_err();
        assert!(error.is::<IllegalStateException>(), "{error}");
    }
}

#[test]
fn equality_compares_content() {
    let parse = |type_name: &str, document: &str| try_parse(type_name, document).unwrap();
    let a = parse("A", "fragment Main on A { a ...B } fragment B on B { b1 }");
    assert_eq!(a, parse("A", "fragment Main on A { a ...B } fragment B on B { b1 }"));
    assert_eq!(a, parse("A", "fragment B on B { b1 } fragment Main on A { a, ...B }"), "in any order");
    for different in [
        parse("B", "fragment Main on B { a ...B } fragment B on B { b1 }"),
        parse("A", "fragment Main on A { b ...B } fragment B on B { b1 }"),
        parse("A", "fragment Main on A { a ...B } fragment C on B { b1 }"),
        parse("A", "fragment Main on A { a ...B } fragment B on B { b2 }"),
        parse("A", "fragment Main on A { a ...B }"),
    ] {
        assert_ne!(a, different);
    }
}

/// Not covered upstream.
#[test]
fn add_type_name_to_every_selection_set() {
    let selections =
        parse("fragment Main on Query { a { b { c } __typename } ... on Query { d } ...F } fragment F on Query { e }");
    let mut with_type_name = ParsedSelections::empty("Query").to_document();
    let mut definition = selections.entry_fragment().unwrap().clone();
    definition.make_mut().selection_set = add_type_name(&selections.selections);
    with_type_name.definitions.push(definition.into());
    assert_same_document(
        &with_type_name,
        "fragment Main on Query { a { b { c __typename } __typename } ... on Query { d __typename } ...F __typename }",
    );
}

// ---- Parsing ----

fn known(documents: &str) -> FragmentDefinitions {
    FragmentDefinitions::of_document(&parse_document(documents).unwrap())
}

#[test]
fn parse_operation_selections_normalizes_and_adds_reachable_fragments() {
    let fragments =
        known("fragment A on User { ...B } fragment B on User { id @defer } fragment Unused on User { ...Missing }");
    let operation = "query Q($id: ID!) { user(id: $id) { ...A } }";
    let parsed = parse_operation_selections("ReadRoot", OperationType::Query, operation, &fragments, parse_document)
        .unwrap()
        .selections;
    assert_eq!(parsed.type_name, "ReadRoot");
    assert_same_document(
        &parsed.to_document(),
        "fragment Main on ReadRoot { user(id: $id) { ...A } }
         fragment A on User { ...B }
         fragment B on User { id @defer }",
    );
    let usage = &parsed.find_defer_usages()[0];
    assert_eq!(usage.source_location.as_ref().unwrap().line, 1, "locations in known fragments still resolve");
}

#[test]
fn a_single_fragment_can_use_known_fragments() {
    let fragments = known("fragment A on User { id }");
    let text = "fragment Own on ReadRoot { user { ...A } }";
    let parsed =
        parse_operation_selections("ReadRoot", OperationType::Query, text, &fragments, parse_document).unwrap();
    assert_same_document(&parsed.document, "{ user { ...A } } fragment A on User { id }");
}

#[test]
fn parse_operation_selections_passes_on_parser_failures() {
    let failure = Throwable::message("parser failure");
    let fail = |_: &str| Err(failure.clone());
    let error =
        parse_operation_selections("ReadRoot", OperationType::Query, "query {", &Default::default(), fail).unwrap_err();
    assert!(error.same(&failure));
}

#[test]
fn normalizes_every_form_to_fragments() {
    let cases = [
        ("id name", "fragment Main on Query { id name }"),
        ("fragment Main on Query { id name }", "fragment Main on Query { id name }"),
        ("{ user { id } }", "fragment Main on Query { user { id } }"),
        (
            "query Q($id: ID!) { user(id: $id) { ...F } } fragment F on User { id }",
            "fragment Main on Query { user(id: $id) { ...F } } fragment F on User { id }",
        ),
    ];
    for (selections, expected) in cases {
        let form = classify(selections);
        let document = normalize_to_fragment_document(selections, form, "Query", parse_document).unwrap();
        assert_same_document(&document, expected);
    }
    let error = normalize_to_fragment_document(
        "query A { x } query B { y }",
        SelectionsForm::Operation,
        "Query",
        parse_document,
    )
    .unwrap_err();
    assert!(error.to_string().contains("exactly one operation"), "{error}");
}

#[test]
fn inlines_only_reachable_and_undefined_fragments() {
    let cases = [
        (
            "fragment Main on Query { user { ...A } }",
            "fragment A on User { ...B } fragment B on User { id }",
            "fragment Main on Query { user { ...A } } fragment A on User { ...B } fragment B on User { id }",
        ),
        (
            "fragment Main on Query { user { ...F } } fragment F on User { id }",
            "fragment F on User { name } fragment Unused on User { name }",
            "fragment Main on Query { user { ...F } } fragment F on User { id }",
        ),
    ];
    for (document, fragments, expected) in cases {
        let inlined = inline_reachable_fragments(parse_document(document).unwrap(), &known(fragments));
        assert_same_document(&inlined, expected);
    }
}

#[test]
fn classifies_selections() {
    use SelectionsForm::*;
    let cases = [
        ("id\nname\nemail", Shorthand),
        ("obj { field }", Shorthand),
        ("... on Fragment { x }", Shorthand),
        ("fragmentary fragment_count", Shorthand),
        ("queryCount", Shorthand),
        ("# only a comment", Shorthand),
        ("fragment _ on User { id }", Fragments),
        ("# comment\nfragment _ on User { id }\n# comment", Fragments),
        ("\n fragment Main on User { id }", Fragments),
        ("fragment\nMain on User { id }", Fragments),
        ("name\nfragment { id }", Shorthand),
        ("{ user { id } }", Operation),
        ("query Q($id: ID!) { user(id: $id) { id } }", Operation),
        ("mutation { send { ok } }", Operation),
        ("# lead\nquery { ...F }\nfragment F on Query { x }", Operation),
    ];
    for (selections, form) in cases {
        assert_eq!(classify(selections), form, "{selections}");
        if form != Operation {
            assert_eq!(is_shorthand_form(selections), form == Shorthand, "{selections}");
        }
    }
    // What a resolver requires can only be a query, so the other keywords are names of fields.
    for (selections, on_query, on_other_types) in [
        ("subscription { plan }", Shorthand, Shorthand),
        ("mutation name", Shorthand, Shorthand),
        ("query { id }", Operation, Shorthand),
        ("{ query { id } }", Operation, Operation),
        ("fragment _ on User { id }", Fragments, Fragments),
    ] {
        assert_eq!(classify_requirement(selections, true), on_query, "{selections}");
        assert_eq!(classify_requirement(selections, false), on_other_types, "{selections}");
    }
}

#[test]
fn wraps_shorthand() {
    assert_eq!(wrap_shorthand_as_fragment("id name", "User"), "fragment Main on User {\n    id name\n}");
}

#[test]
fn finds_the_entry_point_fragment() {
    let entry =
        |document: &str| find_entry_point_fragment(known(document).iter()).map(|fragment| fragment.name.to_string());
    assert_eq!(entry("fragment MyFragment on User { x }").unwrap(), "MyFragment");
    for other in ["User", "Image"] {
        let fragments = format!("fragment A on User {{ x }} fragment B on {other} {{ x }}");
        assert_eq!(entry(&format!("{fragments} fragment Main on User {{ x }}")).unwrap(), "Main");
        let error = entry(&fragments).unwrap_err();
        assert!(error.is::<IllegalArgumentException>() && error.to_string().contains("Main"));
    }
}

// ---- @defer ----

#[test]
fn finds_defer_whatever_its_condition() {
    for selections in [
        "... on Query @defer { __typename }",
        "... on Query @defer(if: false) { __typename }",
        "nested { ... on Query @defer(if: $later) { __typename } }",
        "... on Query @skip(if: true) @defer { __typename }",
    ] {
        let usages = parse(&format!("fragment Main on Query {{ {selections} }}")).find_defer_usages();
        let [usage] = &usages[..] else { panic!("{usages:?}") };
        assert_eq!(usage.fragment_name.as_deref(), Some("Main"));
        assert!(usage.to_string().starts_with("@defer in fragment 'Main' at 1:"), "{usage}");
    }
}

#[test]
fn finds_defer_in_repeated_and_cyclic_fragments_but_not_in_unused_ones() {
    let usages = parse(
        "fragment Main on Query { ...Outer ...Outer @defer }
         fragment Outer on Query { ...Inner }
         fragment Inner on Query { ...Main ... on Query @defer { __typename } }
         fragment Unused on Query { ... on Query @defer { __typename } }",
    )
    .find_defer_usages();
    assert_eq!(sorted(usages.iter().map(|usage| usage.fragment_name.clone().unwrap())), ["Inner", "Main"]);

    let none = parse("fragment Main on Query {\n field(value: \"@defer\") @include(if: true)\n # @defer\n }");
    assert!(none.find_defer_usages().is_empty());
    let after_missing = parse("fragment Main on Query { ...Missing ... on Query @defer { __typename } }");
    assert_eq!(after_missing.find_defer_usages().len(), 1);
}

#[test]
fn finds_defer_without_a_fragment() {
    let selections = parse("fragment Main on Query { ... on Query @defer { __typename } }").selections;
    let parsed = ParsedSelections { selections, ..ParsedSelections::empty("Query") };
    let usages = parsed.find_defer_usages();
    assert_eq!(usages.len(), 1);
    assert_eq!(usages[0].to_string(), "@defer", "without the fragments there are no sources either");
    assert!(ParsedSelections::empty("Query").find_defer_usages().is_empty());
}

#[test]
fn finds_defer_in_an_operation_and_its_fragments() {
    let document = parse_document(
        "query Q { ... on Query @defer { __typename } ...Details }\n\
         fragment Details on Query { ... on Query @defer { __typename } }\n\
         fragment Unused on Query { ... on Query @defer { __typename } }",
    )
    .unwrap();
    let operation = document.definitions[0].as_operation_definition().unwrap();
    let fragments = FragmentDefinitions::of_document(&document);
    let usages: Vec<String> = find_defer_usages(operation, &fragments).iter().map(|usage| usage.to_string()).collect();
    assert_eq!(usages, ["@defer at 1:24", "@defer in fragment 'Details' at 2:42"]);
}
