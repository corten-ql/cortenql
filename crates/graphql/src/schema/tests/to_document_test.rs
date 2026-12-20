// Ported from BlackBoxToRegistryTest.kt
use super::*;
use crate::graphql_schema::GraphQLSchema;
use crate::schema::cortenql_schema::SchemaData;
use crate::schema::to_document::DocumentOptions;

/// Between them they have every kind of definition, in all its forms.
const SCHEMAS: [&str; 6] = [
    r#"
    "what a tag is" directive @tag(value: String = "fallback", other: [Int!], "doc" level: Level! = LOW)
        repeatable on OBJECT | INTERFACE | UNION | SCALAR | ENUM | ENUM_VALUE | INPUT_OBJECT |
        INPUT_FIELD_DEFINITION | FIELD_DEFINITION | ARGUMENT_DEFINITION
    directive @plain on QUERY | FIELD
    directive @onArg(arg: Int @deprecated(reason: "old")) on SCALAR
    "a level" enum Level { "low" LOW HIGH @tag(value: "x") @tag }
    extend enum Level @tag { HIGHER }
    extend enum Level { HIGHEST @deprecated }
    type Query @tag(value: null) @tag(other: null) @tag(other: [1, 2]) { level: Level }
    scalar Date @specifiedBy(url: "https://example.com") @onArg
    extend scalar Date @tag
    scalar String scalar Int
    "#,
    r#"
    "an input" input Filter @tag {
        "text to find" text: String = "a \"quoted\"\n\\ text" ids: [[Int!]]! = [[1, -2], null]
    }
    extend input Filter { nested: Filter = { text: "b", ids: [] } @tag none: Int = null ratio: Float = 1.50e3 }
    extend input Filter @tag
    input One @oneOf { a: Int b: Boolean }
    directive @tag on INPUT_OBJECT | INPUT_FIELD_DEFINITION
    type Query { find("the filter" filter: Filter = { ids: [[]] } @deprecated, flag: Boolean = true): [String!]! }
    scalar String scalar Int scalar Float scalar Boolean
    "#,
    "
    directive @tag(value: String) repeatable on OBJECT | INTERFACE | UNION
    interface Item { name: String }
    interface Named { name: String }
    type ConcreteItem { name: String }
    extend type ConcreteItem implements Named @tag(value: \"object\")
    extend interface Item @tag(value: \"interface\")
    extend interface Item { size: Int }
    interface SubItem implements Item & Named { name: String size: Int }
    union Result = ConcreteItem
    extend union Result @tag(value: \"union\")
    extend union Result = Other | Query
    type Other { name: String }
    type Query { item: Item result: Result }
    scalar String scalar Int
    ",
    "schema { query: Root mutation: Change } type Root { a: String } type Change { a: String } scalar String",
    "schema { query: Root } type Root { a: String } type Mutation { a: String } scalar String",
    "type Query { a: String } type Mutation { a: String } type Subscription { a: String } scalar String",
];

/// All schemas of TestSchemas.kt, and the ones above.
pub(super) fn all_schemas() -> Vec<String> {
    let mut parts = include_str!("../../../testdata/schemas.graphqls").split("#== ").skip(1);
    let base = parts.next().unwrap().split_once('\n').unwrap().1;
    let schemas: Vec<_> = parts.map(|part| format!("{base}\n# {part}")).collect();
    assert_eq!(135, schemas.len());
    schemas.into_iter().chain(SCHEMAS.map(Into::into)).collect()
}

/// Written schemas do not know the files that definitions came from.
fn without_sources(schema: &CortenQLSchema) -> SchemaData {
    let mut data = schema.data().clone();
    data.types.values_mut().flat_map(|it| &mut it.extensions).for_each(|it| it.source_name = None);
    data.directives.values_mut().for_each(|it| it.source_name = None);
    data
}

#[test]
fn written_schemas_can_be_read_again() {
    for sdl in all_schemas() {
        let original = schema(&sdl);
        for add_stubs in [false, true] {
            let written = original.to_sdl(DocumentOptions { add_stubs, merge_extensions: false });
            assert_eq!(add_stubs, written.contains("CORTENQL_IGNORE"), "{written}");
            let copy = try_schema(&written).unwrap_or_else(|error| panic!("{error} in {written}"));
            assert_eq!(without_sources(&original), without_sources(&copy), "{written}");
        }
    }
}

#[test]
fn extensions_can_be_merged() {
    for sdl in all_schemas() {
        let original = schema(&sdl);
        let written = original.to_sdl(DocumentOptions { merge_extensions: true, add_stubs: false });
        assert!(!written.contains("extend "), "{written}");
        let copy = schema(&written);
        for def in original.types() {
            let merged = get(&copy, def.name());
            assert_eq!(1, merged.extensions().count());
            assert_eq!(def.applied_directives(), merged.applied_directives());
            assert_eq!(names(def.supers()), names(merged.supers()));
            let members: Vec<_> = def.extensions().flat_map(|it| it.member_names()).collect();
            assert_eq!(members, merged.base().member_names());
        }
    }
}

#[test]
fn empty_types_need_a_stub_to_be_valid() {
    let empty = "type Query { a: Nothing b: Empty } type Nothing interface Empty union Never scalar String";
    let schema = try_schema(empty).unwrap();
    let errors = |add_stubs| {
        let sdl = schema.to_sdl(DocumentOptions { add_stubs, merge_extensions: false });
        let result = GraphQLSchema::parse(&sdl, "schema.graphqls");
        result.err().map(|error| error.to_string()).unwrap_or_default()
    };
    assert_ne!("", errors(false));
    assert_eq!("", errors(true));
}
