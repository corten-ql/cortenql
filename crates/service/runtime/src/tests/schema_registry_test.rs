// Ported from EngineRegistryTest.kt and SchemaConfigurationDeclaredScopesTest.kt
use std::sync::Mutex;

use vd_shared_errors::throwable::IllegalArgumentException;
use vd_shared_graphql::scoped_schema_builder::SchemaScopingMode;

use super::*;
use crate::engine_registry::INTERNAL_FULL_SCHEMA;
use crate::schema_configuration::{scoping_mode, ScopeConfig};
use crate::schema_registry::SchemaNotFoundException;

const SCOPED: &str = r#"
    extend type Query @scope(to: ["admin", "public"]) { hello: String  hidden: String @tenantLocal }
    extend type Query @scope(to: ["admin"]) { secret: String }"#;
const WILDCARD: &str = r#"extend type Query @scope(to: ["*"]) { hello: String }"#;

fn scoped(scope: &str) -> ScopeConfig {
    ScopeConfig::scoped(format!("{scope}-schema"), [scope]).unwrap()
}
fn id(scope: &str) -> SchemaId {
    scoped(scope).schema_id()
}
/// The base schema and one for each scope.
fn with_scopes(sdl: &str, scopes: &[&str]) -> SchemaConfiguration {
    let scopes = scopes.iter().map(|scope| scoped(scope));
    SchemaConfiguration::from_sdl(sdl).with_scopes([ScopeConfig::Base].into_iter().chain(scopes))
}

#[test]
fn clients_do_not_see_tenant_local_fields_nor_other_scopes() {
    let schemas = schemas(&with_scopes(SCOPED, &["admin", "public"])).unwrap();
    let fields = |id: &SchemaId| fields_of_query(&schemas.schema(id).unwrap());
    assert_eq!(["hello", "hidden", "secret"], fields_of_query(schemas.full_schema())[..]);
    assert_eq!(["hello", "secret"], fields(&SchemaId::Base)[..]);
    assert_eq!(["hello", "secret"], fields(&id("admin"))[..]);
    assert_eq!(["hello"], fields(&id("public"))[..]);
}

#[test]
fn only_configured_schemas_exist() {
    let only_public = SchemaConfiguration::from_sdl(SCOPED).with_scopes([scoped("public")]);
    let schemas = schemas(&only_public).unwrap();
    assert_eq!(vec![&id("public")], schemas.schema_ids().collect::<Vec<_>>());
    let other = SchemaId::scoped("public-schema", ["admin"]).unwrap();
    for (missing, text) in [
        (SchemaId::Base, "SchemaId(id='BASE')"),
        (SchemaId::None, "SchemaId(id='NONE')"),
        (other, "Scoped(id=public-schema, scopeIds=[admin])"),
    ] {
        let error = schemas.schema(&missing).unwrap_err();
        assert_eq!(Some(&SchemaNotFoundException(missing)), error.downcast_ref());
        assert_eq!(format!("No schema registered for schema ID: {text}"), (*error).to_string());
    }
    assert_eq!(["hello", "secret"], fields_of_query(&schemas.base_schema().unwrap())[..]);
}

#[test]
fn a_schema_without_scopes_has_no_scoped_schemas() {
    for sdl in ["extend type Query { hello: String }", WILDCARD] {
        let error = schemas(&with_scopes(sdl, &["public"])).err().unwrap();
        assert!(error.is::<IllegalArgumentException>());
        assert!(error.to_string().contains("Cannot build a scoped schema view from an unscoped schema."), "{error}");
        // The error of a lazy schema comes when it is used, and each time.
        let lazy = schemas(&with_scopes(sdl, &["public"]).with_lazy_scopes()).unwrap();
        assert!(lazy.schema(&id("public")).is_err() && lazy.schema(&id("public")).is_err());
        assert!(lazy.schema(&SchemaId::Base).is_ok());
    }
    let error = ScopeConfig::scoped("id", Vec::<String>::new()).unwrap_err();
    assert!(error.is::<IllegalArgumentException>());
}

#[test]
fn schemas_are_created_once() {
    for configuration in [with_scopes(SCOPED, &["public"]), with_scopes(SCOPED, &["public"]).with_lazy_scopes()] {
        let schemas = schemas(&configuration).unwrap();
        for id in [SchemaId::Base, id("public")] {
            assert_eq!(schemas.schema(&id).unwrap(), schemas.schema(&id).unwrap());
        }
        assert_ne!(schemas.schema(&SchemaId::Base).unwrap(), schemas.schema(&id("public")).unwrap());
    }
}

#[test]
fn an_existing_schema_is_used_as_it_is() {
    let full = schemas(&SchemaConfiguration::from_sdl("extend type Query { hello: String }")).unwrap();
    let schemas = schemas(&SchemaConfiguration::from_schema((**full.full_schema()).clone())).unwrap();
    assert_eq!(full.full_schema(), schemas.full_schema());
    // There is nothing to hide from clients.
    assert_eq!(**full.full_schema(), schemas.schema(&SchemaId::Base).unwrap());
}

#[test]
fn scopes_that_can_be_used() {
    let mode = |sdl: &str| {
        let schemas = schemas(&SchemaConfiguration::from_sdl(sdl)).unwrap();
        match scoping_mode(schemas.full_schema()).unwrap() {
            SchemaScopingMode::Unscoped => vec![],
            SchemaScopingMode::ScopeAware(scopes) => scopes.get().iter().cloned().collect(),
        }
    };
    assert_eq!(["admin", "public"], mode(SCOPED)[..]);
    assert!(mode(WILDCARD).is_empty());
}

#[test]
fn each_schema_has_one_engine() {
    let schemas = Arc::new(schemas(&with_scopes(SCOPED, &["admin", "public"]).with_lazy_scopes()).unwrap());
    let created = Arc::new(Mutex::new(vec![]));
    let add = created.clone();
    let engines = EngineRegistry::new(schemas.clone(), move |id, schema| {
        add.lock().unwrap().push(id.clone());
        Arc::new(FakeEngine { schema, execute: Arc::new(|_, _| unimplemented!()) })
    });
    assert!(created.lock().unwrap().is_empty());
    let ids = [SchemaId::Base, id("admin"), id("public")];
    for id in &ids {
        let engine = engines.engine(id).unwrap();
        assert!(Arc::ptr_eq(&engine, &engines.engine(id).unwrap()));
        assert_eq!(&schemas.schema(id).unwrap(), engine.schema());
    }
    let full = engines.full_schema_engine().unwrap();
    assert!(Arc::ptr_eq(&full, &engines.full_schema_engine().unwrap()));
    assert_eq!(&**schemas.full_schema(), full.schema());
    assert_eq!([&ids[..], &[INTERNAL_FULL_SCHEMA]].concat(), *created.lock().unwrap());

    let missing = SchemaId::scoped("nonexistent", ["test"]).unwrap();
    for id in [missing, INTERNAL_FULL_SCHEMA] {
        assert!(engines.engine(&id).err().unwrap().is::<SchemaNotFoundException>());
    }
}
