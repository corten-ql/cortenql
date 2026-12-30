// Ported from UtilsTest.kt
use apollo_compiler::ast::Type;

use crate::runtime::module_loading::type_compatibility::{are_types_compatible, TypeInfo};

fn type_info(text: &str) -> TypeInfo {
    TypeInfo::new(Type::parse(text, "type.graphql").unwrap())
}
fn nullable_path(text: &str) -> TypeInfo {
    TypeInfo { nullable_traversal_path: true, ..type_info(text) }
}
fn with_default(text: &str) -> TypeInfo {
    TypeInfo { has_default: true, ..type_info(text) }
}

#[track_caller]
fn assert_compatible(expected: bool, location: TypeInfo, variable: TypeInfo) {
    assert_eq!(expected, are_types_compatible(location.clone(), variable.clone()), "{variable} in {location}");
}

#[test]
fn effectively_nullable() {
    assert!(type_info("Int").effectively_nullable());
    assert!(!type_info("Int!").effectively_nullable());
    assert!(nullable_path("Int!").effectively_nullable());
}

#[test]
fn types_without_properties() {
    for (expected, location, variable) in [
        (true, "Int", "Int!"),
        (true, "Int!", "Int!"),
        (false, "Int!", "Int"),
        // A single value becomes a list.
        (true, "[Int]", "Int"),
        (false, "[Int]", "String"),
        (true, "[[String!]!]!", "String!"),
        (true, "[[String!]!]!", "[String!]!"),
        (true, "[[String]]!", "String!"),
        (false, "[[String]]!", "String"),
        // A null becomes the whole list, not an item of it.
        (true, "[String!]", "String"),
        (true, "[[String]!]", "String"),
        (false, "[String!]", "[String]"),
        (false, "[Boolean!]!", "[Boolean!]"),
        (false, "String", "[String]"),
    ] {
        assert_compatible(expected, type_info(location), type_info(variable));
    }
}

#[test]
fn values_reached_through_a_nullable_path() {
    for (expected, location, variable) in [
        (true, "Int", "Int!"),
        (false, "Int!", "Int!"),
        // The list may be null, but not its elements.
        (true, "[String!]", "[String!]"),
        (true, "[[Int!]!]", "[[Int!]!]"),
        (false, "[String!]", "[String]"),
        (false, "[Boolean!]!", "[Boolean!]"),
        (false, "[Boolean!]!", "[Boolean!]!"),
    ] {
        assert_compatible(expected, type_info(location), nullable_path(variable));
    }
}

#[test]
fn locations_with_a_default_value() {
    for (expected, location, variable) in [
        (true, "Int", "Int"),
        (true, "Int!", "Int"),
        (false, "Int", "String"),
        (false, "[String]!", "Int"),
        // The default value is used in place of the list, not of its items.
        (true, "[String!]", "[String!]"),
        (false, "[String!]", "[String]"),
        (false, "[String!]!", "[String]!"),
    ] {
        assert_compatible(expected, with_default(location), type_info(variable));
    }
}
