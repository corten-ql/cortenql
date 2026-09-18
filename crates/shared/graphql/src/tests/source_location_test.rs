use crate::source_location::SourceLocation;
use crate::tests::{registry, schema_with_defaults};

#[test]
fn equality_covers_all_fields() {
    let location = SourceLocation::new(5, 10, Some("test.graphql".to_owned()));
    assert_eq!(location, SourceLocation::new(5, 10, Some("test.graphql".to_owned())));
    assert_ne!(location, SourceLocation::new(5, 11, Some("test.graphql".to_owned())));
    assert_ne!(location, SourceLocation::new(5, 10, None));
}

#[test]
fn locations_come_from_the_parsed_source() {
    let registry = registry("type A { x: Int }\n\n  type B { x: Int }");
    let location = registry.source_location(registry.get_type("B").unwrap().location()).unwrap();
    assert_eq!(location, SourceLocation::new(3, 3, Some("test.graphqls".to_owned())));
}

#[test]
fn default_definitions_have_no_real_position() {
    let schema = schema_with_defaults("extend type Query { x: Int }");
    let page_info = schema.registry().get_type("PageInfo").unwrap();
    let location = schema.registry().source_location(page_info.location()).unwrap();
    assert_eq!(location, SourceLocation::new(-1, -1, Some("@@viaduct_default_schema.graphqls".to_owned())));
}
