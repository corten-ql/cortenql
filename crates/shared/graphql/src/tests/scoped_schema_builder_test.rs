use crate::graph_ql_schema::GraphQLSchema;
use crate::scoped_schema_builder::{SchemaScopingMode, SchemaView, ScopedSchemaBuilder};
use crate::tests::schema;

const BOILERPLATE: &str = r#"
    schema {
        query: Query
    }

    directive @scope(
      to: [String!]!
    ) repeatable on OBJECT | INPUT_OBJECT | ENUM | INTERFACE | UNION | SCALAR

    type Query @scope(to:["*"]) {
        placeholder: Int
    }

    enum MyEnum @scope(to:["*"]) {
        Foo
    }

    directive @dirWithEnum(x: MyEnum) on OBJECT
"#;

fn scoped(sdl: &str) -> GraphQLSchema {
    ScopedSchemaBuilder::new(schema(sdl), SchemaScopingMode::scope_aware(["myscope"]).unwrap())
        .build(&SchemaView::scoped(["myscope"]).unwrap())
        .unwrap()
        .filtered
}

#[test]
fn keeps_types_used_in_directive_definitions() {
    assert!(scoped(BOILERPLATE).get_enum("MyEnum").is_some());
}

#[test]
fn keeps_types_used_in_directives_applied_to_objects() {
    let filtered = scoped(&format!(
        r#"
        {BOILERPLATE}
        type MyObject @dirWithEnum(x: Foo) @scope(to: ["*"]) {{
          placeholder: Int
        }}
        extend type Query @scope(to: ["*"]) {{
          obj: MyObject
          enm: MyEnum
        }}
        "#
    ));
    assert!(filtered.get_object("MyObject").unwrap().directives.has("dirWithEnum"));
    assert_eq!(filtered.get_object("Query").unwrap().fields.len(), 3);
}

#[test]
fn full_view_preserves_directive_definitions_and_extension_directives() {
    let source = schema(
        r#"
        directive @serviceBackedNode(service: String!, backend: Backend = FIRST, ttl: Int = 42) repeatable on OBJECT
        enum Backend { FIRST SECOND }
        type Query { item: Item }
        type Item @serviceBackedNode(service: "first") { id: ID }
        extend type Item @serviceBackedNode(service: "second", backend: SECOND, ttl: 7) { name: String }
        "#,
    );
    let transformed = ScopedSchemaBuilder::new(source.clone(), SchemaScopingMode::Unscoped)
        .build(&SchemaView::Full)
        .unwrap()
        .filtered;
    assert!(transformed.same(&source), "an unfiltered view is the schema itself");
    assert_eq!(
        transformed.registry().type_extensions("Item")[0].directives(),
        source.registry().type_extensions("Item")[0].directives()
    );
}
