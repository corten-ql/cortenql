use crate::graphql_schema::GraphQLSchema;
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

#[test]
fn a_view_cannot_hide_what_is_required() {
    let build = |arguments: &str, hidden: &str| {
        let sdl = format!(
            r#"directive @scope(to: [String!]!) repeatable on OBJECT | INPUT_OBJECT | ENUM | INTERFACE | UNION
            type Query @scope(to: ["*"]) {{ report({arguments}): String }}
            input Options @scope(to: ["*"]) {{ size: Int }}
            extend input Options @scope(to: ["ADMIN"]) {{ {hidden} }}
            input Key @scope(to: ["ADMIN"]) {{ x: Int }}"#
        );
        let builder =
            ScopedSchemaBuilder::new(schema(&sdl), SchemaScopingMode::scope_aware(["PUBLIC", "ADMIN"]).unwrap());
        builder.build(&SchemaView::scoped(["ADMIN"]).unwrap()).unwrap();
        builder.build(&SchemaView::scoped(["PUBLIC"]).unwrap()).map(|_| ()).map_err(|error| error.to_string())
    };
    let argument = "Clients with the scopes 'PUBLIC' can see the field 'Query.report' but not its required argument 'key', \
                    so they could never use it. Hide the field 'Query.report' from them too, or let the argument be null \
                    or have a default value.";
    let field =
        "Clients with the scopes 'PUBLIC' can see the input type 'Options' but not its required field 'secret', \
                 so they could never use it.";
    for (arguments, hidden, expected) in [
        ("options: Options, key: Key!", "secret: Int", Some(argument)),
        ("options: Options, key: Key", "secret: Int! = 1", None),
        ("options: Options, key: Key! = {}", "secret: Int", None),
        ("options: Options", "secret: Int!", Some(field)),
    ] {
        match (expected, build(arguments, hidden)) {
            (Some(expected), Err(error)) => assert!(error.contains(expected), "{error}"),
            (expected, result) => assert_eq!((None, Ok(())), (expected, result), "{arguments} | {hidden}"),
        }
    }
}
