// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/GetCompletedEntryTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 10
pub struct GetCompletedEntryTest {

}

impl GetCompletedEntryTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn successful_completion_contains_only_an_id(&self) {
        let ctx = mk_execution_parameters();
        let group = DeferDeliveryGroup::new(ResultPath::root_path()::segment("hero".to_owned()), "details".to_owned(), None);
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 16")), GetCompletedEntry::new(ctx, group, vec![])::to_specification());
    }

    pub fn completion_reuses_the_id_from_pending_and_incremental_entries(&self) {
        let ctx = mk_execution_parameters();
        let first = DeferDeliveryGroup::new(ResultPath::root_path(), None, None);
        let second = DeferDeliveryGroup::new(ResultPath::root_path(), None, None);
        let pending = GetPendingEntries::new(ctx, vec![first, second]);
        let incremental = GetIncrementalEntry::new(ctx, second, GroupValue::new(second.path, map_of(todo!("translate BinaryExpression at Kotlin line 25")), vec![]));
        let completed = GetCompletedEntry::new(ctx, second, vec![]);
        assert_eq!(pending[1].id, completed.id);
        assert_eq!(incremental.id, completed.id);
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 31")), completed.to_specification());
    }

    pub fn completion_preserves_all_errors_in_order(&self) {
        let ctx = mk_execution_parameters();
        let group = DeferDeliveryGroup::new(ResultPath::root_path()::segment("items".to_owned())::segment(1), None, None);
        let errors = vec![GraphQLError::new_error()::message("denied".to_owned())::path(group.path.segment("alias".to_owned()))::location(SourceLocation::new(2, 3))::extensions(map_of(todo!("translate BinaryExpression at Kotlin line 39")))::build(), GraphQLError::new_error()::message("missing".to_owned())::path(group.path.segment("other".to_owned()))::build()];
        let completed = GetCompletedEntry::new(ctx, group, errors);
        completed.errors.should_contain_exactly(errors);
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 46"), todo!("translate BinaryExpression at Kotlin line 46")), completed.to_specification());
    }
}
