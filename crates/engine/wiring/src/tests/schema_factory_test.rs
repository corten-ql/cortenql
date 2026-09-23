use std::sync::{Arc, Mutex};

use serde_json::{json, Value as JsonValue};
use vd_engine_api::engine_schema::EngineSchema;
use vd_shared_bootstrap::viaduct_resource_indexes::ViaductResourceIndexes;
use vd_shared_errors::throwable::{IllegalArgumentException, Throwable};
use vd_shared_graphql::graph_ql_schema::SchemaProblem;
use vd_shared_graphql::type_definition_registry::TypeDefinitionRegistry;
use vd_shared_utils::class_loader::EmbeddedClassLoader;

use super::harness::{Module, Resolver};
use crate::schema_factory::{
    from_prebuilt_type_definition_registry, from_resources, from_sdl, SchemaFiles, ViaductSchemaLoadException,
};

const MODULE: &str = "META-INF/viaduct/final-schema/module/catalog/source/types.graphqls";
const GENERATED: &str = "META-INF/viaduct/final-schema/module/catalog/generated/dev.generator/types.graphqls";
const PLUGIN: &str = "META-INF/viaduct/final-schema/plugin/dev.plugin/source/types.graphqls";

fn load(files: &[(&str, &str)], filter: &SchemaFiles) -> Result<EngineSchema, Throwable> {
    let mut paths: Vec<_> = files.iter().map(|(path, _)| *path).collect();
    paths.sort_unstable();
    let mut loader = EmbeddedClassLoader::new();
    loader.add(ViaductResourceIndexes::SCHEMA, paths.join("\n").as_bytes());
    files.iter().for_each(|(path, content)| _ = loader.add(*path, content.as_bytes()));
    from_resources(filter, Arc::new(loader))
}
fn load_all(files: &[(&str, &str)]) -> Result<EngineSchema, Throwable> {
    load(files, &SchemaFiles::default())
}
/// The message of a load error and, if there is one, of its cause.
fn load_error(result: Result<EngineSchema, Throwable>) -> (String, String) {
    let error = result.expect_err("the schema is invalid");
    let error = error.downcast_ref::<ViaductSchemaLoadException>().unwrap_or_else(|| panic!("{error}"));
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
fn indexed_files_are_filtered() {
    let files = [
        (MODULE, "extend type Query { module: String }"),
        (PLUGIN, "extend type Query { plugin: String }"),
        ("META-INF/viaduct/final-schema/module/catalog/source/empty.graphqls", ""),
    ];
    let fields = |package_prefix: Option<&str>, included: Option<&str>| {
        let filter = SchemaFiles {
            package_prefix: package_prefix.map(Into::into),
            included: included.map(Into::into),
        };
        load(&files, &filter).map(|schema| fields_of_query(&schema))
    };
    assert_eq!(fields(None, None).unwrap(), ["module", "plugin"]);
    assert_eq!(fields(Some("META-INF.viaduct.final-schema"), Some(".*\\.graphqls")).unwrap(), ["module", "plugin"]);
    assert_eq!(fields(Some("META-INF.viaduct.final-schema.module"), None).unwrap(), ["module"]);
    assert_eq!(fields(None, Some(".*/plugin/.*")).unwrap(), ["plugin"]);
    // The pattern has to match the whole path, and the prefix whole directories.
    for (prefix, pattern) in [(None, Some("plugin")), (Some("META-INF.viaduct.final"), None)] {
        let error = fields(prefix, pattern).unwrap_err().to_string();
        assert!(error.contains("No GraphQL schema files found matching pattern"), "{error}");
        assert!(error.contains("Please ensure your .graphqls files are available in the classpath"), "{error}");
    }
    let (message, _) = load_error(load_all(&[(MODULE, " \n")]));
    assert!(message.starts_with("All GraphQL schema files are empty. Found files: "), "{message}");
}

#[test]
fn resources_need_an_index_of_schema_files() {
    let error = from_resources(&SchemaFiles::default(), Arc::new(EmbeddedClassLoader::new())).unwrap_err();
    assert!(error.is::<IllegalArgumentException>());
    for part in ["includeViaductApplication in settings.gradle.kts", "supply schema SDL explicitly"] {
        assert!(error.to_string().contains(part), "{error}");
    }
    let error = load_all(&[("META-INF/viaduct/schema/module/a/source/a.graphqls", "type A { a: Int }")]).unwrap_err();
    assert!(error.to_string().contains("Invalid indexed final-schema resource"), "{error}");
}

#[test]
fn errors_in_files_name_them_all_and_the_plugin_to_blame() {
    for (plugin, generated) in [
        ("\n\ntype Broken { value: }", "type Extra { value: String }"),
        ("\n\ntype Shared { value: String }", "type Shared { value: Int }"),
    ] {
        let (message, cause) = load_error(load_all(&[(PLUGIN, plugin), (GENERATED, generated)]));
        let place = "viaduct/final-schema/plugin/dev.plugin/source/types.graphqls:3:";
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
    let file = PLUGIN.strip_prefix("META-INF/").unwrap();
    assert_eq!((location.source_name.as_deref(), location.line), (Some(file), 3));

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
    assert!(cause.starts_with("viaduct/final-schema/module/catalog/source/types.graphqls:Query.a"), "{cause}");
}
