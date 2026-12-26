use apollo_compiler::ast::{Definition, DirectiveList, FieldDefinition, ObjectTypeDefinition, Type};
use apollo_compiler::Node;
use cortenql_errors::throwable::{IllegalStateException, Throwable};

use crate::default_schema_factory::{
    add_defaults, get_default_sdl, get_default_sdl_for_files, is_default_scalar, AddDefaults, DefaultDirective,
    DefaultSdlOptions, IncludeNodeSchema, DEFAULT_SCALARS,
};
use crate::graphql_schema::GraphQLSchema;
use crate::tests::registry;
use crate::type_definition_registry::TypeDefinitionRegistry;

const STRICT: AddDefaults = AddDefaults {
    include_node_definition: IncludeNodeSchema::IfUsed,
    include_node_queries: IncludeNodeSchema::IfUsed,
    force_add_root_types: false,
    allow_existing: false,
};
const ALLOW_EXISTING: AddDefaults = AddDefaults { allow_existing: true, ..STRICT };

fn try_defaults(sdl: &str, options: AddDefaults) -> Result<TypeDefinitionRegistry, Throwable> {
    let mut registry = registry(sdl);
    add_defaults(&mut registry, options)?;
    Ok(registry)
}

fn with_defaults(sdl: &str) -> TypeDefinitionRegistry {
    try_defaults(sdl, STRICT).unwrap()
}

fn assert_rejected(sdl: &str, options: AddDefaults, message_parts: &[&str]) {
    let error = try_defaults(sdl, options).err().expect("should be rejected");
    assert!(error.is::<IllegalStateException>());
    for part in message_parts {
        assert!(error.to_string().contains(part), "'{part}' should be in: {error}");
    }
}

fn object<'a>(registry: &'a TypeDefinitionRegistry, name: &str) -> &'a Node<ObjectTypeDefinition> {
    registry.get_type(name).unwrap_or_else(|| panic!("{name} is missing")).as_object_type_definition().unwrap()
}

fn assert_scope_to_all(directives: &DirectiveList) {
    assert_eq!(directives.get("scope").unwrap().to_string(), r#"@scope(to: ["*"])"#);
}

fn query_node_fields(registry: &TypeDefinitionRegistry) -> Vec<Node<FieldDefinition>> {
    let base = registry.get_type("Query").map(|_| object(registry, "Query").fields.clone()).unwrap_or_default();
    let extensions = registry.object_type_extensions("Query").flat_map(|e| e.fields.clone());
    base.into_iter().chain(extensions).filter(|f| f.name == "node" || f.name == "nodes").collect()
}

fn assert_node_schema(registry: &TypeDefinitionRegistry, expected: bool) {
    assert_eq!(registry.get_type("Node").is_some(), expected);
    assert_eq!(query_node_fields(registry).len(), if expected { 2 } else { 0 });
}

fn root_operations(registry: &TypeDefinitionRegistry) -> Vec<String> {
    let definition = registry.schema_definition().expect("a schema definition");
    definition.root_operations.iter().map(|op| format!("{}: {}", op.0.name(), op.1)).collect()
}

#[test]
fn adds_all_default_schema_components() {
    let registry = with_defaults("type Foo implements Node { id: ID! }");
    for directive in DefaultDirective::VALUES {
        let name = directive.directive_name();
        assert!(!registry.directive_definition(name).expect(name).locations.is_empty());
    }
    for scalar in DEFAULT_SCALARS {
        assert!(registry.get_type(scalar).unwrap().as_scalar_type_definition().unwrap().description.is_some());
        assert!(is_default_scalar(scalar));
    }
    let node = registry.get_type("Node").unwrap().as_interface_type_definition().unwrap();
    assert_eq!(node.fields.iter().map(|f| f.to_string()).collect::<Vec<_>>(), ["id: ID!"]);
    assert_scope_to_all(&node.directives);

    let fields = query_node_fields(&registry);
    let signature = |f: &Node<FieldDefinition>| (f.ty.to_string(), f.arguments[0].name.to_string());
    assert_eq!(signature(&fields[0]), ("Node".to_owned(), "id".to_owned()));
    assert_eq!(signature(&fields[1]), ("[Node]!".to_owned(), "ids".to_owned()));

    assert!(registry.get_type("Mutation").is_none());
    assert!(registry.get_type("Subscription").is_none());
    assert_eq!(root_operations(&registry), ["query: Query"]);
}

#[test]
fn default_directives_have_the_expected_arguments_and_locations() {
    let registry = with_defaults("");
    let definition = |name: &str| registry.directive_definition(name).unwrap().clone();
    let locations = |name: &str| definition(name).locations.iter().map(|l| l.name()).collect::<Vec<_>>();
    assert_eq!(definition("scope").argument_by_name("to").unwrap().ty.to_string(), "[String!]!");
    assert!(definition("scope").repeatable);
    for argument in ["isSelective", "isBatching"] {
        assert_eq!(
            definition("resolver").argument_by_name(argument).unwrap().to_string(),
            format!("{argument}: Boolean! = false")
        );
    }
    assert_eq!(locations("connection"), ["OBJECT"]);
    assert_eq!(locations("edge"), ["OBJECT"]);
    assert_eq!(locations("namespaceType"), ["OBJECT"]);
    assert_eq!(locations("inaccessible"), ["FIELD_DEFINITION"]);
    assert_eq!(locations("parent"), ["FIELD_DEFINITION"]);
}

#[test]
fn a_bare_resolver_directive_is_not_selective() {
    let is_selective = |directive: &str| {
        let registry = with_defaults(&format!("extend type Query {{ foo: Foo {directive} }} type Foo {{ id: ID! }}"));
        let schema = GraphQLSchema::make_unexecutable_schema(registry).unwrap();
        let resolver = schema.get_object("Query").unwrap().fields["foo"].directives.get("resolver").unwrap().clone();
        let value = resolver.argument_by_name("isSelective", &schema).unwrap().to_bool().unwrap();
        value
    };
    assert!(!is_selective("@resolver"));
    assert!(!is_selective("@resolver(isSelective: false)"));
    assert!(is_selective("@resolver(isSelective: true)"));
}

#[test]
fn rejects_redefined_defaults() {
    assert_rejected(
        "scalar BackingData",
        STRICT,
        &["Standard CortenQL scalar", "BackingData", "cannot be redefined", "test.graphqls:1:1"],
    );
    for name in ["resolver", "connection", "edge"] {
        let sdl = format!("directive @{name} on FIELD_DEFINITION");
        assert_rejected(&sdl, STRICT, &[&format!("@{name}"), "cannot be redefined", "test.graphqls:1:1"]);
    }
    let node = "interface Node { customId: String } type User implements Node { customId: String }";
    assert_rejected(node, STRICT, &["Node interface", "cannot be redefined", "test.graphqls:1:1"]);
    let node_query = "extend type Query { node(id: ID!): Node }";
    assert_rejected(node_query, STRICT, &["Node query fields", "cannot be redefined", "test.graphqls:1:21"]);
}

#[test]
fn the_node_fields_are_in_the_query_type_of_the_schema() {
    let types =
        "type Q { user: User }  type User implements Node { id: ID! }  type Query { a: Int }  type M { a: Int }";
    for definition in ["schema { query: Q }", "schema { mutation: M }  extend schema { query: Q }"] {
        let registry = with_defaults(&format!("{definition}  {types}"));
        assert!(query_node_fields(&registry).is_empty());
        let schema = GraphQLSchema::make_unexecutable_schema(registry).unwrap();
        let fields = &schema.get_object("Q").unwrap().fields;
        assert!(["user", "node", "nodes"].iter().all(|field| fields.contains_key(*field)), "{definition}");
    }
}

#[test]
fn rejects_manually_defined_root_types() {
    let query = "type Query { existingField: String }";
    assert_rejected(query, STRICT, &["Root type Query", "cannot be manually defined"]);
    let extended = format!("{query} extend type Query {{ extendedField: String }}");
    assert_rejected(&extended, STRICT, &["Root type Query", "cannot be manually defined"]);
    let mutation = "type Mutation { createUser: String }";
    assert_rejected(mutation, STRICT, &["Root type Mutation", "cannot be manually defined", "test.graphqls:1:1"]);
}

#[test]
fn allow_existing_keeps_what_is_there() {
    let sdl = "
        directive @resolver on FIELD_DEFINITION
        scalar BackingData
        interface Node { customId: String! }
        type Query { existingField: String }
        type Mutation { existingMutation: String }
        type Subscription { existingSubscription: String }
    ";
    let registry = try_defaults(sdl, AddDefaults { force_add_root_types: true, ..ALLOW_EXISTING }).unwrap();
    assert!(registry.directive_definition("resolver").unwrap().arguments.is_empty());
    assert_eq!(registry.get_type("Node").unwrap().as_interface_type_definition().unwrap().fields[0].name, "customId");
    for name in ["Query", "Mutation", "Subscription"] {
        assert!(object(&registry, name).fields[0].name.starts_with("existing"));
    }
    for directive in DefaultDirective::VALUES {
        assert!(registry.directive_definition(directive.directive_name()).is_some());
    }

    let sdl = "
        extend type Query { node(id: ID!): Node nodes(ids: [ID!]!): [Node]! }
        type Foo implements Node { id: ID! }
    ";
    assert_node_schema(&try_defaults(sdl, ALLOW_EXISTING).unwrap(), true);
}

#[test]
fn root_types_follow_their_extensions() {
    let registry = with_defaults("type User { name: String }");
    assert_eq!(object(&registry, "Query").fields[0].name, "_", "a placeholder, as nothing extends Query");
    assert_scope_to_all(&object(&registry, "Query").directives);
    assert_eq!(root_operations(&registry), ["query: Query"]);

    let registry = with_defaults(
        "
        extend type Query { users: String }
        extend type Mutation { createUser(name: String!): String }
        extend type Subscription { userUpdated: String }
        ",
    );
    for name in ["Query", "Mutation", "Subscription"] {
        assert!(object(&registry, name).fields.is_empty());
        assert_scope_to_all(&object(&registry, name).directives);
    }
    let all = ["query: Query", "mutation: Mutation", "subscription: Subscription"];
    assert_eq!(root_operations(&registry), all);

    let forced = AddDefaults { force_add_root_types: true, ..STRICT };
    let mut registry = try_defaults("", forced).unwrap();
    assert_eq!(root_operations(&registry), all);
    add_defaults(&mut registry, AddDefaults { allow_existing: true, ..forced }).unwrap();
    assert_eq!(root_operations(&registry), all, "adding the defaults twice changes nothing");
}

#[test]
fn node_is_added_when_used() {
    let unused = ["", "type User { name: String }"];
    let used = [
        "type User implements Node { id:ID! }",
        "type User { empty:Int } extend type User implements Node { id:ID! }",
        "interface I implements Node { empty:Int }",
        "interface I { empty:Int } extend interface I implements Node { id:ID! }",
        "type O { nodes:[Node!]! }",
        "extend type Query { x:Node }",
        "interface I { empty:Int } extend type I { node:Node }",
    ];
    unused.iter().for_each(|sdl| assert_node_schema(&with_defaults(sdl), false));
    used.iter().for_each(|sdl| assert_node_schema(&with_defaults(sdl), true));
}

#[test]
fn node_can_be_forced_or_left_out() {
    let (always, never) = (IncludeNodeSchema::Always, IncludeNodeSchema::Never);
    let user = "type User implements Node { id:ID! }";
    let none = AddDefaults { include_node_definition: never, include_node_queries: never, ..STRICT };
    assert_node_schema(&try_defaults(user, none).unwrap(), false);
    assert_node_schema(&try_defaults("", AddDefaults { include_node_definition: always, ..STRICT }).unwrap(), true);
    assert_node_schema(&try_defaults("", AddDefaults { include_node_queries: always, ..STRICT }).unwrap(), true);

    let no_queries = try_defaults(user, AddDefaults { include_node_queries: never, ..STRICT }).unwrap();
    assert!(no_queries.get_type("Node").is_some());
    assert!(query_node_fields(&no_queries).is_empty());
}

#[test]
fn adds_a_page_info_type_that_follows_relay() {
    let registry = with_defaults("");
    let page_info = object(&registry, "PageInfo");
    let fields: Vec<(&str, String)> = page_info.fields.iter().map(|f| (f.name.as_str(), f.ty.to_string())).collect();
    let expected = [
        ("hasNextPage", "Boolean!"),
        ("hasPreviousPage", "Boolean!"),
        ("startCursor", "String"),
        ("endCursor", "String"),
    ];
    assert_eq!(fields, expected.map(|(name, ty)| (name, ty.to_owned())));
    assert!(matches!(page_info.fields[2].ty, Type::Named(_)));
    assert_scope_to_all(&page_info.directives);
}

#[test]
fn validates_an_existing_page_info_type() {
    let full = ["hasNextPage: Boolean!", "hasPreviousPage: Boolean!", "startCursor: String", "endCursor: String"];
    let sdl = |fields: &[&str]| format!("type PageInfo {{ {} }}", fields.join(" "));
    let replaced = |index: usize, field: &'static str| {
        let mut fields = full;
        fields[index] = field;
        sdl(&fields)
    };
    let check = |sdl: &str, parts: &[&str]| assert_rejected(sdl, ALLOW_EXISTING, parts);

    try_defaults(&sdl(&full), ALLOW_EXISTING).unwrap();
    try_defaults(&replaced(2, "startCursor: String!"), ALLOW_EXISTING).expect("stricter cursors are fine");

    for (index, name) in ["hasNextPage", "hasPreviousPage", "startCursor", "endCursor"].into_iter().enumerate() {
        check(&replaced(index, ""), &["PageInfo", &format!("Missing required field '{name}'")]);
    }
    check(&replaced(0, "hasNextPage: Boolean"), &["hasNextPage", "non-nullable"]);
    check(&replaced(1, "hasPreviousPage: Boolean"), &["hasPreviousPage", "non-nullable"]);
    check(&replaced(2, "startCursor: Int"), &["'startCursor' must be of type String, found: Int"]);
    check(
        &sdl(&["hasNextPage: Boolean", "customField: String"]),
        &["hasNextPage", "hasPreviousPage", "startCursor", "endCursor", "does not conform to Relay", "'customField'"],
    );

    let extra = sdl(&[&full[..], &["totalCount: Int"]].concat());
    check(&extra, &["extra fields: 'totalCount'"]);
}

#[test]
fn default_sdl_round_trips() {
    let sdl = get_default_sdl(DefaultSdlOptions::default(), None).unwrap();
    let parsed = registry(&sdl);
    for directive in DefaultDirective::VALUES {
        assert!(parsed.directive_definition(directive.directive_name()).is_some());
    }
    for name in ["Query", "Mutation", "Subscription", "PageInfo"] {
        object(&parsed, name);
    }
    assert_node_schema(&parsed, false);
    GraphQLSchema::make_unexecutable_schema(parsed).unwrap();

    let bare = DefaultSdlOptions { include_page_info: false, include_root_types: false, ..Default::default() };
    let parsed = registry(&get_default_sdl(bare, None).unwrap());
    assert!(parsed.get_type("PageInfo").is_none());
    assert!(parsed.get_type("Query").is_none());
}

#[test]
fn default_sdl_complements_existing_files() {
    let directory = std::env::temp_dir().join(format!("cortenql-default-sdl-{}", std::process::id()));
    std::fs::create_dir_all(&directory).unwrap();
    let (existing, defaults) = (directory.join("existing.graphqls"), directory.join("defaults.graphqls"));

    std::fs::write(&existing, "type User implements Node { id:ID! }").unwrap();
    let sdl = get_default_sdl_for_files(DefaultSdlOptions::default(), &[&existing]).unwrap();
    assert_node_schema(&registry(&sdl), true);

    std::fs::write(&existing, "extend type Query { x:Int }").unwrap();
    let sdl = get_default_sdl_for_files(DefaultSdlOptions::default(), &[&existing]).unwrap();
    std::fs::write(&defaults, sdl).unwrap();
    let combined = TypeDefinitionRegistry::parse_files(&[&existing, &defaults]).unwrap();
    std::fs::remove_dir_all(&directory).unwrap();
    let schema = GraphQLSchema::make_unexecutable_schema(combined).unwrap();
    assert_eq!(schema.get_object("Query").unwrap().fields.keys().map(|k| k.as_str()).collect::<Vec<_>>(), ["x"]);
}

#[test]
fn page_info_must_be_an_object() {
    assert_rejected("scalar PageInfo", ALLOW_EXISTING, &["PageInfo must be an object type"]);
    assert!(matches!(registry("scalar PageInfo").get_type("PageInfo"), Some(Definition::ScalarTypeDefinition(_))));
}
