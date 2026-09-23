use apollo_compiler::ast::Definition;
use vd_shared_errors::throwable::IllegalArgumentException;
use vd_shared_graphql::source_location::SourceLocation;
use vd_shared_graphql::type_definition_registry::TypeDefinitionRegistry;

use crate::schema_definition_reconciler::{
    parse, parse_sources, parse_sources_with_locations, SchemaDefinitionException,
};

const APPLICATION: &str = "viaduct/schema/application/source/schemabase/types.graphqls";
const MODULE: &str = "viaduct/schema/module/catalog/source/types.graphqls";
const FIRST: &str = "viaduct/schema/module/first/generated/dev.defaults/types.graphqls";
const SECOND: &str = "viaduct/schema/module/second/generated/dev.defaults/types.graphqls";
const OTHER_GENERATOR: &str = "viaduct/schema/module/second/generated/dev.other/types.graphqls";
const PLUGIN: &str = "viaduct/schema/plugin/dev.first/source/types.graphqls";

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
fn conflict(sources: &[(&str, &str)]) -> SchemaDefinitionException {
    let error = parse_sources_with_locations(sources.iter().copied()).err();
    let error = error.unwrap_or_else(|| panic!("no conflict in {sources:?}"));
    let plain = parse_sources(sources.iter().copied()).err().unwrap();
    assert!(plain.is::<IllegalArgumentException>());
    assert_eq!((*plain).to_string(), (*error).to_string());
    error.downcast_ref::<SchemaDefinitionException>().unwrap().clone()
}

#[test]
fn files_without_definitions_are_skipped() {
    assert!(type_names(&parse_sources(Vec::<(&str, &str)>::new()).unwrap()).is_empty());
    let registry = parse_sources([
        ("empty.graphqls", " \n"),
        ("comments.graphqls", "\u{FEFF}, # A source containing only comments\r\n\t# Another comment"),
        ("types.graphqls", "\n\ntype Query { value: String }"),
    ])
    .unwrap();
    assert_eq!(type_names(&registry), ["Query"]);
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
    let name = |i: usize| format!("viaduct/schema/module/catalog/source/type{i}.graphqls");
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
fn equal_generated_definitions_are_kept_once() {
    let directive = "directive @shared(value: String, limit: Int) on FIELD_DEFINITION";
    let reordered = "# Default\ndirective @shared(limit: Int, value: String) on FIELD_DEFINITION";
    for (left, right) in [
        ("type Shared { a: Int b: String }", "type Shared { b: String a: Int }"),
        (
            "type Shared { first(before: Int, after: Int): String second: ID }",
            "type Shared { second: ID first(after: Int, before: Int): String }",
        ),
        (
            "type Shared @tag(value: 1) @tag(value: 2) { a(x: Int, y: Int): Int b: ID }",
            "type Shared @tag(value: 1) @tag(value: 2) { b: ID a(y: Int, x: Int): Int }",
        ),
        ("enum Shared { SECOND FIRST }", "enum Shared { SECOND FIRST }"),
        ("union Shared = Zebra | Alpha", "union Shared = Zebra | Alpha"),
        ("scalar Shared", "scalar Shared"),
        (directive, reordered),
    ] {
        let swapped = [(SECOND, right), (FIRST, left)];
        for (order, sources) in [[(FIRST, left), (SECOND, right)], swapped].iter().enumerate() {
            let registry = parse_sources(sources.iter().copied()).unwrap_or_else(|e| panic!("{left}: {e}"));
            let kept = match registry.directive_definition("shared") {
                Some(it) => registry.source_location(it.location()).unwrap().source_name.unwrap().to_string(),
                None => location(registry.get_type("Shared").unwrap(), &registry).0,
            };
            assert_eq!(kept, FIRST, "{left} in order {order}");
        }
    }
}

#[test]
fn what_developers_wrote_wins_over_generated_definitions() {
    let registry = parse_sources([
        (FIRST, "type Shared { b: String a: Int }\n\ntype Extra { value: String }"),
        (APPLICATION, "\n\ntype Shared { a: Int b: String }"),
    ])
    .unwrap();
    assert_eq!(location(registry.get_type("Shared").unwrap(), &registry), (APPLICATION.into(), 3, 1));
    assert_eq!(location(registry.get_type("Extra").unwrap(), &registry), (FIRST.into(), 3, 1));
}

#[test]
fn extensions_add_up_unless_they_are_generated_and_equal() {
    let registry = parse_sources([
        (SECOND, "extend type Shared { first(limit: Int, value: ID): String }"),
        (
            FIRST,
            "extend type Shared { first(value: ID, limit: Int): String }\nextend schema { mutation: Mutation }",
        ),
        (OTHER_GENERATOR, "extend type Shared { second: String }\nextend schema { subscription: Subscription }"),
    ])
    .unwrap();
    assert_eq!(extension_fields(&registry, "Shared"), ["first", "second"]);
    let first = registry.type_extensions("Shared")[0].clone();
    assert_eq!(location(&first, &registry).0, FIRST);
    assert_eq!(registry.schema_extensions().len(), 2);
}

#[test]
fn scalars_of_different_plugins_are_not_the_same() {
    let sources = [(PLUGIN, "scalar FieldSet"), (OTHER_GENERATOR, "scalar FieldSet")];
    let error = conflict(&sources);
    assert!(error.to_string().contains(PLUGIN) && error.to_string().contains(OTHER_GENERATOR), "{error}");
    let expected = [PLUGIN, OTHER_GENERATOR].map(|it| SourceLocation::new(1, 1, Some(it.into())));
    assert_eq!(error.locations, expected);
    let registry = parse_sources([(FIRST, "scalar JSON"), (APPLICATION, "scalar JSON")]).unwrap();
    assert_eq!(type_names(&registry), ["JSON"]);
}

#[test]
fn definitions_that_differ_conflict() {
    for (left, right) in [
        ("type Shared { value: String }", "enum Shared { VALUE }"),
        ("enum Shared { FIRST SECOND }", "enum Shared { SECOND FIRST }"),
        ("union Shared = First | Second", "union Shared = Second | First"),
        ("type Shared @first @second { value: String }", "type Shared @second @first { value: String }"),
        (
            "type Shared @tag(value: 1) @tag(value: 2) { value: String }",
            "type Shared @tag(value: 2) @tag(value: 1) { value: String }",
        ),
        (
            "extend type Shared { value: String @first @second }",
            "extend type Shared { value: String @second @first }",
        ),
        ("directive @Shared on OBJECT", "directive @Shared repeatable on OBJECT"),
        ("\"First\" directive @Shared on OBJECT", "\"Second\" directive @Shared on OBJECT"),
        (
            "directive @Shared(value: [Int] = [1, 2]) on OBJECT",
            "directive @Shared(value: [Int] = [2, 1]) on OBJECT",
        ),
    ] {
        let message = conflict(&[(FIRST, left), (SECOND, right)]).to_string();
        for part in ["Shared", FIRST, SECOND] {
            assert!(message.contains(part), "{message}");
        }
    }
    let same = "type Shared { value: String }";
    conflict(&[(PLUGIN, same), ("viaduct/schema/plugin/dev.second/source/types.graphqls", same)]);
    conflict(&[(APPLICATION, same), (MODULE, same)]);
}

#[test]
fn members_must_be_unique_across_files() {
    let error = conflict(&[(MODULE, "type Query { field: String }"), (FIRST, "extend type Query { field: Int }")]);
    for part in ["Query.field", MODULE, FIRST] {
        assert!(error.to_string().contains(part), "{error}");
    }
    let expected = [(14, MODULE), (21, FIRST)].map(|(column, name)| SourceLocation::new(1, column, Some(name.into())));
    assert_eq!(error.locations, expected);

    let sources = [
        (FIRST, "extend type Query { shared: Int a: Int }"),
        (OTHER_GENERATOR, "extend type Query { shared: Int b: Int }"),
    ];
    let message = conflict(&sources).to_string();
    let places = ["dev.defaults/types.graphqls:1:", "dev.other/types.graphqls:1:"];
    for part in ["Query.shared", "Internal framework/plugin error"].iter().chain(&places) {
        assert!(message.contains(part), "{message}");
    }
}

#[test]
fn syntax_errors_name_the_file_and_the_plugin_to_blame() {
    for name in [PLUGIN, FIRST] {
        let error = conflict(&[(name, "\n\ntype Broken { field: }\n")]);
        let message = error.to_string();
        assert!(message.contains("Internal framework/plugin error"), "{message}");
        assert!(message.contains(&format!("{name}:3:")), "{message}");
        assert_eq!(error.locations, [SourceLocation::new(3, 22, Some(name.into()))]);
    }
    let message = conflict(&[(MODULE, "type Broken { field: }")]).to_string();
    assert!(message.starts_with("Invalid developer SDL"), "{message}");
    assert!((*parse("type {").err().unwrap()).to_string().contains("null:1:"));
}
