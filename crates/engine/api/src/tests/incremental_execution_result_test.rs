// Draft only. Source core/engine/api/src/test/kotlin/viaduct/engine/api/IncrementalExecutionResultTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 9
pub struct IncrementalExecutionResultTest {

}

impl IncrementalExecutionResultTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn pending_entries_omit_absent_labels_and_preserve_the_root_path(&self) {
        let entry = PendingEntry::new("pending-id".to_owned(), ResultPath::root_path(), None);
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 14"), todo!("translate BinaryExpression at Kotlin line 14")), entry.to_specification());
    }

    pub fn pending_entries_preserve_labels_and_mixed_field_and_list_paths(&self) {
        let path = ResultPath::root_path()::segment("aliasedItems".to_owned())::segment(2)::segment("details".to_owned());
        todo!("translate ForExpression at Kotlin line 21");
    }

    pub fn object_entries_preserve_data_and_omit_absent_errors_and_subpaths(&self) {
        let data = map_of(todo!("translate BinaryExpression at Kotlin line 33"), todo!("translate BinaryExpression at Kotlin line 33"));
        let entry = IncrementalEntry::Object::new("object-id".to_owned(), data, vec![], None);
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 36"), todo!("translate BinaryExpression at Kotlin line 36")), entry.to_specification());
    }

    pub fn object_entries_serialize_errors_and_subpaths(&self) {
        let sub_path = ResultPath::root_path()::segment("items".to_owned())::segment(1);
        let errors = vec![GraphQLError::new_error()::message("denied".to_owned())::path(sub_path.segment("name".to_owned()))::location(SourceLocation::new(2, 3))::extensions(map_of(todo!("translate BinaryExpression at Kotlin line 47")))::build(), GraphQLError::new_error()::message("missing".to_owned())::path(sub_path.segment("other".to_owned()))::build()];
        let entry = IncrementalEntry::Object::new("object-id".to_owned(), HashMap::new(), errors, sub_path);
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 55"), todo!("translate BinaryExpression at Kotlin line 56"), todo!("translate BinaryExpression at Kotlin line 57"), todo!("translate BinaryExpression at Kotlin line 58")), entry.to_specification());
    }

    pub fn successful_completions_contain_only_an_id(&self) {
        let entry = CompletedEntry::new("completed-id".to_owned(), vec![]);
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 68")), entry.to_specification());
    }

    pub fn failed_completions_serialize_all_errors_in_order(&self) {
        let errors = vec![GraphQLError::new_error()::message("first failure".to_owned())::build(), GraphQLError::new_error()::message("second failure".to_owned())::build()];
        let entry = CompletedEntry::new("completed-id".to_owned(), errors);
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 80"), todo!("translate BinaryExpression at Kotlin line 80")), entry.to_specification());
    }
}
