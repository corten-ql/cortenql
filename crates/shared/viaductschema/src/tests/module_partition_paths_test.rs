// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/validation/rules/ModulePartitionPathsTest.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;

// Kotlin line 10
pub struct ModulePartitionPathsTest {
    prefix: String,
}

impl ModulePartitionPathsTest {
    pub fn new() -> Self {
        Self { prefix: "partition/".to_owned() }
    }

    fn location(&self, source_name: String) -> Inferred { ViaductSchema::SourceLocation::new(source_name) }

    pub fn is_under_module_partition_detects_a_partition_in_a_backslash_separated_path(&self) {
        let windows_path = "central-schema\\partition\\mymodule\\graphql\\schema.graphqls".to_owned();
        assert!(is_under_module_partition(location(windows_path), self.prefix));
    }

    pub fn is_under_module_partition_detects_a_partition_in_a_slash_separated_path(&self) {
        let posix_path = "central-schema/partition/mymodule/graphql/schema.graphqls".to_owned();
        assert!(is_under_module_partition(location(posix_path), self.prefix));
    }

    pub fn is_under_module_partition_detects_a_partition_when_separators_are_mixed(&self) {
        let mixed_path = "central-schema/partition\\mymodule/graphql\\schema.graphqls".to_owned();
        assert!(is_under_module_partition(location(mixed_path), self.prefix));
    }

    pub fn is_under_module_partition_returns_false_for_an_application_level_path(&self) {
        let application_path = "central-schema\\application\\graphql\\schema.graphqls".to_owned();
        assert_false(is_under_module_partition(location(application_path), self.prefix));
    }

    pub fn is_under_module_partition_returns_false_for_a_null_location(&self) {
        assert_false(is_under_module_partition(None, self.prefix));
    }

    pub fn tenant_from_location_extracts_the_module_from_a_backslash_separated_path(&self) {
        let windows_path = "central-schema\\partition\\mymodule\\graphql\\schema.graphqls".to_owned();
        assert_eq!("mymodule".to_owned(), tenant_from_location(location(windows_path), self.prefix));
    }

    pub fn tenant_from_location_extracts_the_module_from_a_slash_separated_path(&self) {
        let posix_path = "central-schema/partition/mymodule/graphql/schema.graphqls".to_owned();
        assert_eq!("mymodule".to_owned(), tenant_from_location(location(posix_path), self.prefix));
    }

    pub fn tenant_from_location_stops_at_the_module_segment_in_a_backslash_separated_path(&self) {
        let windows_path = "central-schema\\partition\\mymodule\\graphql\\nested\\schema.graphqls".to_owned();
        let tenant = tenant_from_location(location(windows_path), self.prefix);
        assert_eq!("mymodule".to_owned(), tenant);
        assert_false(todo!("translate PostfixExpression at Kotlin line 83").contains('\\'), "module name should not carry trailing path segments".to_owned());
    }

    pub fn tenant_from_location_returns_null_for_an_application_level_path(&self) {
        let application_path = "central-schema\\application\\graphql\\schema.graphqls".to_owned();
        assert_null(tenant_from_location(location(application_path), self.prefix));
    }

    pub fn tenant_from_location_returns_null_for_a_null_location(&self) {
        assert_null(tenant_from_location(None, self.prefix));
    }
}
