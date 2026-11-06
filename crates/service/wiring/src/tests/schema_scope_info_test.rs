// Ported from SchemaScopeInfoFromResourcesTest.kt and BasicViaductFactoryTest.kt
use std::collections::{BTreeMap, BTreeSet};

use vd_service_api::schema_id::SchemaId;
use vd_shared_errors::throwable::{IllegalArgumentException, IllegalStateException, Throwable};
use vd_shared_scoping::schema_scoping::SchemaScoping;
use vd_shared_scoping::schema_scoping_manifest::SchemaScopingManifest;
use vd_shared_utils::class_loader::EmbeddedClassLoader;

use crate::schema_scope_info::SchemaScopeInfo;

fn set(ids: &[&str]) -> BTreeSet<String> {
    ids.iter().map(|id| id.to_string()).collect()
}
fn resources() -> EmbeddedClassLoader {
    let schemas = [("withExtras", set(&["default", "extras"])), ("public", set(&["default"]))];
    let schemas = BTreeMap::from(schemas.map(|(id, scopes)| (id.to_owned(), scopes)));
    let manifest = SchemaScopingManifest::encode(&SchemaScoping::new(set(&["default", "extras"]), schemas));
    let mut resources = EmbeddedClassLoader::new();
    resources.add(SchemaScopingManifest::RESOURCE_PATH, manifest.as_bytes());
    resources
}

#[test]
fn declared_schemas_are_sorted_by_id() {
    let public = SchemaScopeInfo::scoped("public", ["default"]).unwrap();
    let with_extras = SchemaScopeInfo::scoped("withExtras", ["default", "extras"]).unwrap();
    let resources = resources();
    assert_eq!([public.clone(), with_extras], SchemaScopeInfo::from_resources(&resources).unwrap()[..]);
    let select = |ids: &[&str]| SchemaScopeInfo::from_resources_with_ids(&resources, ids.iter().copied());
    assert_eq!([public], select(&["public"]).unwrap()[..]);
    assert!(select(&[]).unwrap().is_empty());
    // It fails if any is unknown, and names all of those.
    let error = select(&["nope", "public", "alsoNope"]).unwrap_err();
    assert!(error.is::<IllegalArgumentException>());
    assert!(error.to_string().contains("[alsoNope, nope]"), "{error}");
    assert!(error.to_string().contains("Declared: [public, withExtras]"), "{error}");
}

#[test]
fn an_application_without_scopes_is_told_where_to_declare_them() {
    let error = SchemaScopeInfo::from_resources(&EmbeddedClassLoader::new()).unwrap_err();
    assert!(error.is::<IllegalStateException>());
    for part in [SchemaScopingManifest::RESOURCE_PATH, "scopes.yaml", "with_scoped_schemas"] {
        assert!(error.to_string().contains(part), "{error}");
    }
}

#[test]
fn ids_of_schemas() {
    let scoped = SchemaScopeInfo::scoped("test", ["admin", "user"]).unwrap();
    assert_eq!(SchemaId::scoped("test", ["user", "admin"]).unwrap(), scoped.schema_id());
    assert_eq!(SchemaId::Base, SchemaScopeInfo::BASE.schema_id());
    let is_invalid = |info: Result<SchemaScopeInfo, Throwable>| info.unwrap_err().is::<IllegalArgumentException>();
    assert!(is_invalid(SchemaScopeInfo::scoped("   ", ["public"])));
    assert!(is_invalid(SchemaScopeInfo::scoped("scoped", Vec::<String>::new())));
}
