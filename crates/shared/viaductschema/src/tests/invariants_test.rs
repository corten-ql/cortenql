use vd_shared_invariants::failure_collector::FailureCollector;

use super::try_schema;
use crate::invariants::{check_viaduct_schema_invariants, SchemaInvariantOptions};

fn labels(sdl: &str, options: SchemaInvariantOptions) -> Vec<String> {
    let mut check = FailureCollector::new();
    check_viaduct_schema_invariants(&try_schema(sdl).unwrap(), &mut check, options);
    check.iter().map(|failure| failure.label().to_owned()).collect()
}

#[test]
fn members_must_not_be_repeated() {
    let repeated = "EXTENSION_MEMBERS_NO_DUPLICATES";
    let supers = "EXTENSION_SUPERS_NO_DUPLICATES";
    for (sdl, expected) in [
        ("type Query { a: Int }", vec![]),
        ("type Query { a: Int }  extend type Query { a: Int }", vec![repeated]),
        ("enum E { A }  extend enum E { A }", vec![repeated]),
        ("type A { a: Int }  union U = A  extend union U = A", vec![repeated]),
        ("interface I { a: Int }  type A implements I { a: Int }  extend type A implements I", vec![supers]),
    ] {
        assert_eq!(labels(sdl, SchemaInvariantOptions::default()), expected, "{sdl}");
    }
}

#[test]
fn types_without_members_have_to_be_allowed() {
    for sdl in ["type T", "interface I", "input I", "union U"] {
        assert!(!labels(sdl, SchemaInvariantOptions::default()).is_empty(), "{sdl}");
        assert!(labels(sdl, SchemaInvariantOptions { allow_empty_types: true }).is_empty(), "{sdl}");
    }
}
