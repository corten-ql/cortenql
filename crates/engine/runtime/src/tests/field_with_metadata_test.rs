// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/rewriter/FieldWithMetadataTest.kt
use std::collections::{HashMap, HashSet};
use crate::field_with_metadata::FieldMetadata;
use crate::field_with_metadata::FieldWithMetadata;

// Kotlin line 16
pub struct FieldWithMetadataTest {

}

impl FieldWithMetadataTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn test_field_with_metadata_properties(&self) {
        let name = "testField".to_owned();
        let alias = "aliasField".to_owned();
        let arguments = vec![];
        let directives = vec![];
        let selection_set: Option<SelectionSet> = None;
        let source_location: Option<SourceLocation> = None;
        let comments = vec![];
        let ignored_chars = IgnoredChars::empty;
        let additional_data = map_of();
        let metadata = vec![];
        let field_with_metadata = FieldWithMetadata::new(name, alias, arguments, directives, selection_set, source_location, comments, ignored_chars, additional_data, metadata);
        assert_eq!(name, field_with_metadata.name);
        assert_eq!(alias, field_with_metadata.alias);
        assert_eq!(arguments, field_with_metadata.arguments);
        assert_eq!(directives, field_with_metadata.directives);
        assert_eq!(selection_set, field_with_metadata.selection_set);
        assert_eq!(source_location, field_with_metadata.source_location);
        assert_eq!(comments, field_with_metadata.comments);
        assert_eq!(ignored_chars, field_with_metadata.ignored_chars);
        assert_eq!(additional_data, field_with_metadata.additional_data);
        assert_eq!(metadata, field_with_metadata.metadata);
    }

    pub fn test_field_with_metadata_deep_copy(&self) {
        let name = "testField".to_owned();
        let alias = "aliasField".to_owned();
        let arguments = vec![];
        let directives = vec![];
        let selection_set: Option<SelectionSet> = None;
        let source_location: Option<SourceLocation> = None;
        let comments = vec![];
        let ignored_chars = IgnoredChars::empty;
        let additional_data = map_of();
        let metadata = vec![];
        let field_with_metadata = FieldWithMetadata::new(name, alias, arguments, directives, selection_set, source_location, comments, ignored_chars, additional_data, metadata);
        let copied_field = field_with_metadata.deep_copy();
        assert_eq!(field_with_metadata.name, copied_field.name);
        assert_eq!(field_with_metadata.alias, copied_field.alias);
        assert_eq!(field_with_metadata.arguments, copied_field.arguments);
        assert_eq!(field_with_metadata.directives, copied_field.directives);
        assert_eq!(field_with_metadata.selection_set, copied_field.selection_set);
        assert_eq!(field_with_metadata.source_location, copied_field.source_location);
        assert_eq!(field_with_metadata.comments, copied_field.comments);
        assert_eq!(field_with_metadata.ignored_chars, copied_field.ignored_chars);
        assert_eq!(field_with_metadata.additional_data, copied_field.additional_data);
        assert_eq!(field_with_metadata.metadata, copied_field.metadata);
    }

    pub fn test_field_with_metadata_from_field_with_metadata_single_metadata(&self) {
        let field = Field::new("testField".to_owned());
        let metadata = todo!("translate ObjectLiteralExpression at Kotlin line 98");
        let field_with_metadata = FieldWithMetadata::from_field_with_metadata(field, metadata);
        assert_eq!(field.name, field_with_metadata.name);
        assert_eq!(vec![metadata], field_with_metadata.metadata);
    }

    pub fn test_field_with_metadata_from_field_with_metadata_multiple_metadata(&self) {
        let field = Field::new("testField".to_owned());
        let metadata1 = todo!("translate ObjectLiteralExpression at Kotlin line 109");
        let metadata2 = todo!("translate ObjectLiteralExpression at Kotlin line 110");
        let field_with_metadata = FieldWithMetadata::from_field_with_metadata(field, vec![metadata1, metadata2]);
        assert_eq!(field.name, field_with_metadata.name);
        assert_eq!(vec![metadata1, metadata2], field_with_metadata.metadata);
    }

    pub fn test_field_with_metadata_to_string(&self) {
        let name = "testField".to_owned();
        let alias = "aliasField".to_owned();
        let arguments = vec![];
        let directives = vec![];
        let selection_set: Option<SelectionSet> = None;
        let source_location: Option<SourceLocation> = None;
        let comments = vec![];
        let ignored_chars = IgnoredChars::empty;
        let additional_data = map_of();
        let metadata = vec![];
        let field_with_metadata = FieldWithMetadata::new(name, alias, arguments, directives, selection_set, source_location, comments, ignored_chars, additional_data, metadata);
        let expected_string = "FieldWithMetadata{name='testField', alias='aliasField', arguments=[], directives=[], selectionSet=null, metadata=[]}".to_owned();
        assert_eq!(expected_string, field_with_metadata.to_string());
    }

    pub fn test_field_with_metadata_transform(&self) {
        let name = "testField".to_owned();
        let alias = "aliasField".to_owned();
        let arguments = vec![];
        let directives = vec![];
        let selection_set: Option<SelectionSet> = None;
        let source_location: Option<SourceLocation> = None;
        let comments = vec![];
        let ignored_chars = IgnoredChars::empty;
        let additional_data = map_of();
        let metadata = vec![];
        let field_with_metadata = FieldWithMetadata::new(name, alias, arguments, directives, selection_set, source_location, comments, ignored_chars, additional_data, metadata);
        let transformed_field = field_with_metadata.transform(todo!("translate CallExpression at Kotlin line 174"));
        assert_eq!("newName".to_owned(), transformed_field.name);
        assert_eq!(metadata, (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 177")).metadata);
    }

    pub fn test_field_with_metadata_from_field_with_metadata_with_existing_metadata(&self) {
        let field = FieldWithMetadata::new("testField".to_owned(), "aliasField".to_owned(), vec![], vec![], None, None, vec![], IgnoredChars::empty, map_of(), vec![todo!("translate ObjectLiteralExpression at Kotlin line 192")]);
        let new_metadata = todo!("translate ObjectLiteralExpression at Kotlin line 194");
        let field_with_metadata = FieldWithMetadata::from_field_with_metadata(field, new_metadata);
        assert_eq!(field.name, field_with_metadata.name);
        assert_eq!(field.metadata + new_metadata, field_with_metadata.metadata);
    }
}
