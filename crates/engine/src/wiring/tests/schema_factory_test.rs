use std::sync::{Arc, Mutex};

use cortenql_errors::throwable::Throwable;
use cortenql_graphql::graphql_schema::SchemaProblem;
use cortenql_graphql::type_definition_registry::TypeDefinitionRegistry;
use serde_json::{json, Value as JsonValue};

use super::harness::{Module, Resolver};
use crate::api::engine_schema::EngineSchema;
use crate::wiring::schema_factory::{
    from_files, from_prebuilt_type_definition_registry, from_sdl, from_sources, CortenQLSchemaLoadException,
};

const MODULE: &str = "cortenql/final-schema/module/catalog/source/types.graphqls";
const GENERATED: &str = "cortenql/final-schema/module/catalog/generated/dev.generator/types.graphqls";
const PLUGIN: &str = "cortenql/final-schema/plugin/dev.plugin/source/types.graphqls";

fn load_all(files: &[(&str, &str)]) -> Result<EngineSchema, Throwable> {
    from_sources(files.iter().map(|(name, content)| (name.to_string(), content.to_string())).collect())
}
/// The message of a load error and, if there is one, of its cause.
fn load_error(result: Result<EngineSchema, Throwable>) -> (String, String) {
    let error = result.expect_err("the schema is invalid");
    let error = error.downcast_ref::<CortenQLSchemaLoadException>().unwrap_or_else(|| panic!("{error}"));
    let cause = error.cause.as_ref().map(|cause| (**cause).to_string());
    (error.message.clone(), cause.unwrap_or_default())
}
fn fields_of_query(schema: &EngineSchema) -> Vec<String> {
    let query = schema.schema().schema_definition.query.clone().unwrap();
    schema.schema().get_object(&query).unwrap().fields.keys().map(ToString::to_string).collect()
}

#[test]
fn sdl_gets_the_default_definitions() {
    for (sdl, has_node, has_mutation, has_subscription) in [
        ("extend type Query { hello: String }", false, false, false),
        ("type User implements Node { id: ID! }  extend type Query { users: [User] }", true, false, false),
        ("type User { name: String }  type Product { title: String }", false, false, false),
        (
            "extend type Query { a: Int }  extend type Mutation { b: Int }  extend type Subscription { c: Int }",
            false,
            true,
            true,
        ),
    ] {
        let schema = from_sdl(sdl).unwrap();
        let schema = schema.schema();
        let roots = &schema.schema_definition;
        assert_eq!(roots.query.as_ref().unwrap().name, "Query", "{sdl}");
        assert_eq!(roots.mutation.is_some(), has_mutation, "{sdl}");
        assert_eq!(roots.subscription.is_some(), has_subscription, "{sdl}");
        assert_eq!(schema.types.contains_key("Node"), has_node, "{sdl}");
        assert!(schema.types.contains_key("BackingData"), "{sdl}");
        for directive in ["resolver", "backingData", "scope"] {
            assert!(schema.directive_definitions.contains_key(directive), "{directive} in {sdl}");
        }
    }
}

#[test]
fn directives_of_the_schema_itself_are_kept() {
    let sdl = "directive @one on SCHEMA  directive @two on SCHEMA  schema @one { query: Query }
        extend schema @two  type Query { hello: String }";
    let schema = from_sdl(sdl).unwrap();
    let directives = &schema.schema().schema_definition.directives;
    assert!(directives.has("one") && directives.has("two"));
}

#[test]
fn a_prebuilt_registry_is_used_as_it_is() {
    let sdl = "directive @resolver on FIELD_DEFINITION  type Query { hello: String @resolver }";
    let registry = TypeDefinitionRegistry::parse(sdl, "prebuilt.graphqls").unwrap();
    let schema = from_prebuilt_type_definition_registry(registry).unwrap();
    assert!(schema.schema().get_object("Query").unwrap().fields["hello"].directives.has("resolver"));
    assert!(!schema.schema().types.contains_key("BackingData"));
}

#[test]
fn sdl_that_does_not_load_is_a_load_error() {
    for sdl in ["", "   \n\t   "] {
        let (message, _) = load_error(from_sdl(sdl));
        assert!(message.contains("GraphQL schema SDL is empty or contains only whitespace"), "{message}");
        assert!(message.contains("Please provide a valid GraphQL schema definition"), "{message}");
    }
    let (message, _) = load_error(from_sdl("invalid graphql syntax {"));
    assert!(message.starts_with("Failed to parse GraphQL schema. Original error: "), "{message}");
    for (sdl, expected) in [
        ("directive @resolver on FIELD_DEFINITION  extend type Query { a: Int }", "cannot be redefined"),
        ("type Query { a: Int }", "Root type Query cannot be manually defined"),
        ("type Query { a: Int }  extend type Query { b: Int }", "Root type Query cannot be manually defined"),
    ] {
        let (message, cause) = load_error(from_sdl(sdl));
        assert_eq!(message, "Failed to add default schema components.");
        assert!(cause.contains(expected), "{cause}");
    }
}

#[test]
fn an_invalid_schema_is_a_schema_problem() {
    for (sdl, expected) in [
        ("extend type Query { hello: UnknownType }", "UnknownType"),
        ("scalar Custom  extend type Query { field(value: Custom): String }", "'Custom' scalar type"),
    ] {
        for result in [from_sdl(sdl), load_all(&[(MODULE, sdl)])] {
            let error = result.unwrap_err();
            assert!(error.is::<SchemaProblem>(), "{error}");
            assert!(error.to_string().contains(expected), "{error}");
        }
    }
}

#[test]
fn files_are_read() {
    let directory = std::env::temp_dir().join(format!("cortenql_schema_factory_{}", std::process::id()));
    std::fs::create_dir_all(&directory).unwrap();
    let [first, second, empty] = ["a", "b", "c"].map(|name| directory.join(format!("{name}.graphqls")));
    std::fs::write(&first, "extend type Query { a: String }").unwrap();
    std::fs::write(&second, "extend type Query { b: String }").unwrap();
    std::fs::write(
        &empty, " 
",
    )
    .unwrap();
    assert_eq!(fields_of_query(&from_files(&[&first, &second, &empty]).unwrap()), ["a", "b"]);
    let (message, _) = load_error(from_files(&[&empty]));
    assert!(message.starts_with("All GraphQL schema files are empty. Found files: "), "{message}");
    let (message, _) = load_error(from_files(&[directory.join("missing.graphqls")]));
    assert!(message.starts_with("Could not read GraphQL schema file "), "{message}");
    let (message, _) = load_error(from_files::<&str>(&[]));
    assert_eq!("No GraphQL schema files were given.", message);
    std::fs::remove_dir_all(&directory).unwrap();
}

#[test]
fn errors_in_files_name_them_all_and_the_plugin_to_blame() {
    for (plugin, generated) in [
        ("\n\ntype Broken { value: }", "type Extra { value: String }"),
        ("\n\ntype Shared { value: String }", "type Shared { value: Int }"),
    ] {
        let (message, cause) = load_error(load_all(&[(PLUGIN, plugin), (GENERATED, generated)]));
        let place = "cortenql/final-schema/plugin/dev.plugin/source/types.graphqls:3:";
        for part in [PLUGIN, GENERATED, "Internal framework/plugin error", place] {
            assert!(message.contains(part), "{part} in {message}");
        }
        assert!(message.ends_with(&cause) && !cause.is_empty(), "{cause}");
    }
}

#[tokio::test]
async fn scalars_of_plugins_accept_any_value() {
    let sdl = "\n\nscalar FieldSet\nextend type Query { echo(value: FieldSet): String }";
    let schema = load_all(&[(PLUGIN, sdl)]).unwrap();
    let registry = schema.schema().registry();
    let location = registry.source_location(registry.get_type("FieldSet").unwrap().location()).unwrap();
    assert_eq!((location.source_name.as_deref(), location.line), (Some(PLUGIN), 3));

    let seen = Arc::new(Mutex::new(Vec::<JsonValue>::new()));
    let add = seen.clone();
    let resolver = Resolver::new(move |call| {
        add.lock().unwrap().push(call.args["value"].clone());
        async { Ok(json!("ok")) }
    });
    let runner = Module::of(schema).field("Query.echo", resolver).engine();
    runner.assert_data("{ echo(value: {items: [1, null, ENUM, true]}) }", json!({"echo": "ok"})).await;
    let value = json!({"items": [1, null, "ENUM", true]});
    let result = runner.run_with("query($v: FieldSet) { echo(value: $v) }", json!({ "v": value })).await;
    assert!(result.errors.is_empty(), "{:?}", result.errors);
    assert_eq!(*seen.lock().unwrap(), [value.clone(), value]);
}

#[test]
fn scalars_of_plugins_are_only_for_the_plugin() {
    let error = load_all(&[(PLUGIN, "scalar FieldSet"), (MODULE, "extend type Query { a(b: FieldSet): Int }")]);
    let (message, cause) = load_error(error);
    assert!(message.contains("FieldSet"), "{message}");
    assert!(cause.starts_with("cortenql/final-schema/module/catalog/source/types.graphqls:Query.a"), "{cause}");
}
