use apollo_compiler::ast::Definition;
use cortenql_errors::throwable::IllegalArgumentException;

use crate::schema::schema_definition_reconciler::parse_sources;
use crate::type_definition_registry::TypeDefinitionRegistry;

const APPLICATION: &str = "schema/types.graphqls";
const MODULE: &str = "modules/catalog/schema/types.graphqls";
const OTHER: &str = "modules/orders/schema/types.graphqls";

fn location(definition: &Definition, registry: &TypeDefinitionRegistry) -> (String, i32, i32) {
    let location = registry.source_location(definition.location()).unwrap();
    (location.source_name.unwrap().to_string(), location.line, location.column)
}
fn type_names(registry: &TypeDefinitionRegistry) -> Vec<String> {
    let written = registry.type_definitions().into_iter().filter(|it| it.location().is_some());
    let names = written.map(|it| it.name().unwrap().to_string());
    names.collect()
}
fn extension_fields(registry: &TypeDefinitionRegistry, name: &str) -> Vec<String> {
    let fields = registry.object_type_extensions(name).flat_map(|it| &it.fields);
    fields.map(|field| field.name.to_string()).collect()
}
fn conflict(sources: &[(&str, &str)]) -> String {
    let error = parse_sources(sources.iter().copied()).err();
    let error = error.unwrap_or_else(|| panic!("no conflict in {sources:?}"));
    assert!(error.is::<IllegalArgumentException>());
    (*error).to_string()
}

#[test]
fn files_without_definitions_are_skipped() {
    assert!(type_names(&parse_sources(Vec::<(&str, &str)>::new()).unwrap()).is_empty());
    let registry = parse_sources([
        ("empty.graphqls", " \n"),
        ("comments.graphqls", "\u{FEFF}, # A source containing only comments\r\n\t# Another comment"),
        ("types.graphqls", "\n\ntype Query { value: String }"),
        ("carriage_return.graphqls", "# A comment\rtype Film { title: String }\r"),
    ])
    .unwrap();
    assert_eq!(type_names(&registry), ["Query", "Film"]);
    assert_eq!(location(registry.get_type("Query").unwrap(), &registry), ("types.graphqls".into(), 3, 1));
}

#[test]
fn definitions_and_extensions_keep_their_order() {
    let registry = parse_sources([
        ("z.graphqls", "type Zebra { value: String }\nextend type Query { first: String }"),
        ("a.graphqls", "type Query { zebra: Zebra }\nextend type Query { second: String }"),
    ])
    .unwrap();
    assert_eq!(type_names(&registry), ["Zebra", "Query"]);
    assert_eq!(extension_fields(&registry, "Query"), ["first", "second"]);
}

#[test]
fn many_files_and_extensions_are_fine() {
    let name = |i: usize| format!("modules/catalog/schema/type{i}.graphqls");
    let registry = parse_sources((1..=10_000).map(|i| (name(i), format!("\n\ntype Type{i} {{ value: String }}"))));
    let registry = registry.unwrap();
    let expected: Vec<_> = (1..=10_000).map(|i| format!("Type{i}")).collect();
    assert_eq!(type_names(&registry), expected);
    for i in [1, 5_000, 10_000] {
        assert_eq!(location(registry.get_type(&format!("Type{i}")).unwrap(), &registry), (name(i), 3, 1));
    }
    let extensions: String = (1..=10_000).map(|i| format!("extend type Query {{ field{i}: String }}\n")).collect();
    let registry = parse_sources([(MODULE, extensions)]).unwrap();
    let expected: Vec<_> = (1..=10_000).map(|i| format!("field{i}")).collect();
    assert_eq!(extension_fields(&registry, "Query"), expected);
}

#[test]
fn a_second_definition_is_a_conflict() {
    let shared = "type Shared { value: String }";
    for (left, right) in [
        (shared, shared),
        (shared, "enum Shared { VALUE }"),
        ("scalar Shared", "scalar Shared"),
        ("directive @Shared on OBJECT", "directive @Shared repeatable on OBJECT"),
    ] {
        let error = conflict(&[(APPLICATION, left), (MODULE, right)]);
        let expected = "Conflicting GraphQL definition 'Shared' supplied by \
                        schema/types.graphqls:1:1 and modules/catalog/schema/types.graphqls:1:1";
        assert_eq!(error, expected);
    }
    conflict(&[(APPLICATION, "schema { query: A }"), (MODULE, "schema { query: B }")]);
    // Types and directives have names of their own.
    parse_sources([(APPLICATION, "type Shared { value: String }"), (MODULE, "directive @Shared on OBJECT")]).unwrap();
}

#[test]
fn members_must_be_unique_across_files() {
    let error = conflict(&[(MODULE, "type Query { field: String }"), (OTHER, "extend type Query { field: Int }")]);
    for part in ["Query.field", &format!("{MODULE}:1:14"), &format!("{OTHER}:1:21")] {
        assert!(error.contains(part), "{error}");
    }
    let same = "extend type Query { shared: Int }";
    assert!(conflict(&[(MODULE, same), (OTHER, same)]).contains("Query.shared"));
}

#[test]
fn syntax_errors_name_the_file() {
    let error = conflict(&[(MODULE, "\n\ntype Broken { field: }\n")]);
    assert!(error.starts_with(&format!("Invalid SDL at {MODULE}:3:22: ")), "{error}");
}
