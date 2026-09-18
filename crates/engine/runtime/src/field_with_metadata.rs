// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/FieldWithMetadata.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 12
pub trait FieldMetadata {

}

// Kotlin line 17
pub struct FieldWithMetadata {
    pub name: String,
    pub alias: Option<String>,
    pub arguments: Vec<Argument>,
    pub directives: Vec<Directive>,
    pub selection_set: Option<SelectionSet>,
    pub source_location: Option<SourceLocation>,
    pub comments: Vec<Comment>,
    pub ignored_chars: IgnoredChars,
    pub additional_data: HashMap<String, String>,
    pub metadata: Vec<FieldMetadata>,
}

impl FieldWithMetadata {
    pub fn new(name: String, alias: Option<String>, arguments: Vec<Argument>, directives: Vec<Directive>, selection_set: Option<SelectionSet>, source_location: Option<SourceLocation>, comments: Vec<Comment>, ignored_chars: IgnoredChars, additional_data: HashMap<String, String>, metadata: Vec<FieldMetadata>) -> Self {
        Self { name, alias, arguments, directives, selection_set, source_location, comments, ignored_chars, additional_data, metadata }
    }

    pub fn deep_copy(&self) -> FieldWithMetadata {
        return FieldWithMetadata::new(self.name, self.alias, deep_copy(self.arguments), deep_copy(self.directives), deep_copy(self.selection_set), self.source_location, self.comments, self.ignored_chars, self.additional_data, self.metadata);
    }

    pub fn to_string(&self) -> String {
        return "FieldWithMetadata{".to_owned() + "name='".to_owned() + self.name + '\'' + ", alias='".to_owned() + self.alias + '\'' + ", arguments=".to_owned() + self.arguments + ", directives=".to_owned() + self.directives + ", selectionSet=".to_owned() + self.selection_set + ", metadata=".to_owned() + self.metadata + '}';
    }

    pub fn transform(&self, builder_consumer: Consumer<Builder>) -> Field {
        return todo!("translate SuperExpression at Kotlin line 62").transform(builder_consumer).todo!("translate CallExpression at Kotlin line 62");
    }
}

pub struct FieldWithMetadata_Companion {

}

impl FieldWithMetadata_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn from_field_with_metadata(&self, field: Field, metadata: FieldMetadata) -> FieldWithMetadata {
        return from_field_with_metadata(field, vec![metadata]);
    }

    pub fn from_field_with_metadata(&self, field: Field, metadata: Vec<FieldMetadata>) -> FieldWithMetadata {
        let all_metadata = if todo!("translate IsExpression at Kotlin line 80") {
            field.metadata + metadata;
        } else {
            metadata;
        };
        return FieldWithMetadata::new(field.name, field.alias, field.arguments, field.directives, field.selection_set, field.source_location, field.comments, field.ignored_chars, field.additional_data, all_metadata);
    }
}
