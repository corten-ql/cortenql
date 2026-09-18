// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/GetIncrementalEntryTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 12
pub struct GetIncrementalEntryTest {

}

impl GetIncrementalEntryTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn a_value_at_the_group_path_omits_subpath_and_empty_errors(&self) {
        let ctx = mk_execution_parameters();
        let path = ResultPath::root_path()::segment("hero".to_owned());
        let group = DeferDeliveryGroup::new(path, "details".to_owned(), None);
        let value = GroupValue::new(path, map_of(todo!("translate BinaryExpression at Kotlin line 18"), todo!("translate BinaryExpression at Kotlin line 18")), vec![]);
        let entry = GetIncrementalEntry::new(ctx, group, value);
        assert_null(entry.sub_path);
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 23"), todo!("translate BinaryExpression at Kotlin line 23")), entry.to_specification());
    }

    pub fn empty_object_data_is_retained(&self) {
        let ctx = mk_execution_parameters();
        let group = DeferDeliveryGroup::new(ResultPath::root_path(), None, None);
        let value = GroupValue::new(group.path, HashMap::new(), vec![]);
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 32"), todo!("translate BinaryExpression at Kotlin line 32")), GetIncrementalEntry::new(ctx, group, value)::to_specification());
    }

    pub fn subpath_removes_only_the_matching_prefix(&self) {
        let ctx = mk_execution_parameters();
        let group = DeferDeliveryGroup::new(ResultPath::root_path()::segment("node".to_owned()), None, None);
        let value = GroupValue::new(group.path.segment("node".to_owned()), map_of(todo!("translate BinaryExpression at Kotlin line 39")), vec![]);
        assert_eq!(vec!["node".to_owned()], todo!("translate SafeQualifiedExpression at Kotlin line 41"));
    }

    pub fn errors_retain_their_absolute_paths_metadata_and_order(&self) {
        let ctx = mk_execution_parameters();
        let group = DeferDeliveryGroup::new(ResultPath::root_path()::segment("items".to_owned()), None, None);
        let path = group.path.segment(1);
        let errors = vec![GraphQLError::new_error()::message("denied".to_owned())::path(path.segment("alias".to_owned()))::location(SourceLocation::new(2, 3))::extensions(map_of(todo!("translate BinaryExpression at Kotlin line 50")))::build(), GraphQLError::new_error()::message("missing".to_owned())::path(path.segment("other".to_owned()))::build()];
        let value = GroupValue::new(path, map_of(todo!("translate BinaryExpression at Kotlin line 53"), todo!("translate BinaryExpression at Kotlin line 53")), errors);
        let entry = GetIncrementalEntry::new(ctx, group, value);
        entry.errors.should_contain_exactly(errors);
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 59"), todo!("translate BinaryExpression at Kotlin line 59"), todo!("translate BinaryExpression at Kotlin line 59"), todo!("translate BinaryExpression at Kotlin line 59")), entry.to_specification());
    }

    pub fn values_outside_the_group_path_are_rejected(&self) {
        let ctx = mk_execution_parameters();
        let group = DeferDeliveryGroup::new(ResultPath::root_path()::segment("items".to_owned())::segment(1), None, None);
        let invalid_paths = vec![ResultPath::root_path()::segment("other".to_owned())::segment(1), ResultPath::root_path()::segment("items".to_owned())::segment(0), ResultPath::root_path()::segment("items".to_owned())];
        todo!("translate ForExpression at Kotlin line 74");
    }
}
