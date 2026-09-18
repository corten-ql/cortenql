// Ported from core/shared/scoping/src/test/kotlin/viaduct/scoping/SchemaScopingTest.kt
use std::collections::{BTreeMap, BTreeSet};

use crate::schema_scoping::SchemaScoping;

pub(crate) fn set(items: &[&str]) -> BTreeSet<String> {
    items.iter().map(|s| (*s).to_owned()).collect()
}
pub(crate) fn scoping(universe: &[&str], schemas: &[(&str, &[&str])]) -> SchemaScoping {
    let schemas: BTreeMap<_, _> =
        schemas.iter().map(|(id, scopes)| ((*id).to_owned(), set(scopes))).collect();
    SchemaScoping::new(set(universe), schemas)
}

#[test]
fn empty_has_no_universe_no_scoped_schemas_and_current_version() {
    let empty = SchemaScoping::empty();
    assert!(empty.scope_universe.is_empty());
    assert!(empty.scoped_schemas.is_empty());
    assert_eq!("1", empty.version);
}

#[test]
fn is_scoped_follows_the_universe_only() {
    assert!(!SchemaScoping::empty().is_scoped());
    assert!(!scoping(&[], &[("API", &[])]).is_scoped());
    assert!(scoping(&["public"], &[]).is_scoped());
    assert!(scoping(&["public", "internal"], &[("PUBLIC_API", &["public"])]).is_scoped());
}

#[test]
fn equality_compares_fields_by_value() {
    let a = scoping(&["public", "internal"], &[("PUBLIC_API", &["public"])]);
    let b = scoping(&["internal", "public"], &[("PUBLIC_API", &["public"])]);
    assert_eq!(a, b);
    assert_ne!(a, scoping(&["public"], &[("PUBLIC_API", &["public"])]));
}
