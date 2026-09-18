// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/graphqljava/ReadFilesTest.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;

// Kotlin line 11
pub struct ReadFilesTest {
    pub temp_dir: File,
}

impl ReadFilesTest {
    pub fn new() -> Self {
        Self { temp_dir: todo!("derive property at Kotlin line 12") }
    }

    pub fn read_types_from_files_tolerates_missing_trailing_newline_between_source_files(&self) {
        let first = File::new(self.temp_dir, "a.graphqls".to_owned())::todo!("translate CallExpression at Kotlin line 17");
        let second = File::new(self.temp_dir, "b.graphqls".to_owned())::todo!("translate CallExpression at Kotlin line 20");
        todo!("translate CallExpression at Kotlin line 31");
    }

    pub fn read_types_from_files_preserves_each_field_s_source_file(&self) {
        let base = File::new(self.temp_dir, "base.graphqls".to_owned())::todo!("translate CallExpression at Kotlin line 38");
        let extension = File::new(self.temp_dir, "extension.graphqls".to_owned())::todo!("translate CallExpression at Kotlin line 51");
        let registry = read_types_from_files(vec![base, extension]);
        let user_definition = registry.types().get_value("User".to_owned());
        assert_eq!(base.invariant_separators_path, user_definition.source_location.source_name);
        let user_extension = registry.object_type_extensions().get_value("User".to_owned()).single();
        assert_eq!(extension.invariant_separators_path, user_extension.source_location.source_name);
        assert_eq!(extension.invariant_separators_path, user_extension.field_definitions.single().source_location.source_name);
        let schema = ViaductSchema::from_type_definition_registry(registry);
        let user = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 70");
        assert_eq!(base.invariant_separators_path, todo!("translate SafeQualifiedExpression at Kotlin line 71"));
        assert_eq!(extension.invariant_separators_path, todo!("translate SafeQualifiedExpression at Kotlin line 72"));
    }

    pub fn invariant_source_name_normalizes_a_backslash_separated_path(&self) {
        let file = File::new("central-schema\\partition\\mymodule\\schema.graphqls".to_owned());
        assert_eq!("central-schema/partition/mymodule/schema.graphqls".to_owned(), file.invariant_source_name('\\'));
    }

    pub fn invariant_source_name_normalizes_a_path_with_mixed_separators(&self) {
        let file = File::new("central-schema/partition\\mymodule/schema.graphqls".to_owned());
        assert_eq!("central-schema/partition/mymodule/schema.graphqls".to_owned(), file.invariant_source_name('\\'));
    }

    pub fn invariant_source_name_does_not_rewrite_backslashes_that_are_not_the_separator(&self) {
        let file = File::new("weird\\name.graphqls".to_owned());
        assert_eq!("weird\\name.graphqls".to_owned(), file.invariant_source_name('/'));
    }
}
