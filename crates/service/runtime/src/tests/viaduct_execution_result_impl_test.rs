// Draft only. Source core/service/runtime/src/test/kotlin/viaduct/service/runtime/ViaductExecutionResultImplTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::incremental_execution_result::CompletedEntry;
use vd_engine_api::incremental_execution_result::IncrementalEntry;
use vd_engine_api::incremental_execution_result::IncrementalExecutionResult;
use vd_engine_api::incremental_execution_result::PendingEntry;
use vd_engine_runtime::incremental_execution_result_impl::IncrementalExecutionResultImpl;
use vd_engine_runtime::incremental_execution_result_impl::UpdateExecutionResultImpl;
use vd_service_api::execution_result::ExecutionResult;
use vd_service_api::execution_result::IncrementalEntry;

// Kotlin line 29
pub struct ViaductExecutionResultImplTest {
    path: Inferred,
    error: Inferred,
    error_specification: Inferred,
}

impl ViaductExecutionResultImplTest {
    pub fn new() -> Self {
        Self { path: ResultPath::root_path()::segment("users".to_owned())::segment(0), error: GJGraphQLError::new_error()::message("Test error".to_owned())::path(vec!["users".to_owned(), 0, "name".to_owned()])::location(SourceLocation::new(2, 3, "query.graphql".to_owned()))::error_type(ErrorType::validation_error)::extensions(map_of(todo!("translate BinaryExpression at Kotlin line 37")))::build(), error_specification: map_of(todo!("translate BinaryExpression at Kotlin line 41"), todo!("translate BinaryExpression at Kotlin line 42"), todo!("translate BinaryExpression at Kotlin line 43"), todo!("translate BinaryExpression at Kotlin line 44")) }
    }

    pub fn standard_execution_rejects_and_cancels_an_unexpected_incremental_result(&self) {
        let mut cancelled = false;
        let result = todo!("translate ObjectLiteralExpression at Kotlin line 50");
        todo!("translate CallExpression at Kotlin line 55");
        assert!(cancelled);
    }

    pub fn update_failures_propagate_and_release_execution(&self) { todo!("translate CallExpression at Kotlin line 61") }

    pub fn converts_standard_results_with_data_errors_and_extensions(&self) {
        let result = mk_execution_result(map_of(todo!("translate BinaryExpression at Kotlin line 81")), vec![self.error], map_of(todo!("translate BinaryExpression at Kotlin line 83"))).to_execution_result();
        let sync = assert_instance_of(todo!("translate ClassLiteralExpression at Kotlin line 86").java, result);
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 87")), sync.get_data());
        assert_eq!(true, sync.is_data_present);
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 89")), sync.extensions);
        assert_eq!(self.error.message, sync.errors.single().message);
        assert_eq!(self.error.path, sync.errors.single().path);
        assert_eq!("query.graphql".to_owned(), todo!("translate PostfixExpression at Kotlin line 92").single().source_name);
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 93")), sync.errors.single().extensions);
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 96"), todo!("translate BinaryExpression at Kotlin line 97"), todo!("translate BinaryExpression at Kotlin line 98")), result.to_specification());
    }

    pub fn distinguishes_absent_data_from_explicit_null_for_both_adapters(&self) {
        let absent = mk_execution_result(None, vec![self.error], false);
        let explicit_null = mk_execution_result(None, vec![self.error]);
        let gj_absent = GJExecutionResultImpl::new_execution_result()::add_error(self.error)::build();
        let gj_null = GJExecutionResultImpl::new_execution_result()::data(None)::add_error(self.error)::build();
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 111")), absent.to_execution_result().to_specification());
        assert_eq!(absent.to_execution_result().to_specification(), gj_absent.to_execution_result().to_specification());
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 114"), todo!("translate BinaryExpression at Kotlin line 114")), explicit_null.to_execution_result().to_specification());
        assert_eq!(explicit_null.to_execution_result().to_specification(), gj_null.to_execution_result().to_specification());
    }

    pub fn converts_initial_results_with_pending_work(&self) {
        let result = mk_incremental_execution_result(map_of(todo!("translate BinaryExpression at Kotlin line 123")), vec![self.error], vec![PendingEntry::new("0".to_owned(), self.path, "details".to_owned()), PendingEntry::new("1".to_owned(), ResultPath::root_path(), None)], true, map_of(todo!("translate BinaryExpression at Kotlin line 127"))).to_execution_result();
        let initial = assert_instance_of(todo!("translate ClassLiteralExpression at Kotlin line 130").java, result);
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 131")), initial.get_data());
        assert_eq!(true, initial.has_next);
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 133")), initial.extensions);
        assert_eq!(self.error.message, initial.errors.single().message);
        assert_eq!(vec!["0".to_owned(), "1".to_owned()], initial.pending.todo!("translate CallExpression at Kotlin line 135"));
        assert_eq!(vec![vec!["users".to_owned(), 0], vec![]], initial.pending.todo!("translate CallExpression at Kotlin line 136"));
        assert_eq!(vec!["details".to_owned(), None], initial.pending.todo!("translate CallExpression at Kotlin line 137"));
        assert_eq!(vec![map_of(todo!("translate BinaryExpression at Kotlin line 140"), todo!("translate BinaryExpression at Kotlin line 140"), todo!("translate BinaryExpression at Kotlin line 140")), map_of(todo!("translate BinaryExpression at Kotlin line 141"), todo!("translate BinaryExpression at Kotlin line 141"))], initial.pending.todo!("translate CallExpression at Kotlin line 143"));
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 147"), todo!("translate BinaryExpression at Kotlin line 148"), todo!("translate BinaryExpression at Kotlin line 149"), todo!("translate BinaryExpression at Kotlin line 153"), todo!("translate BinaryExpression at Kotlin line 154")), result.to_specification());
    }

    pub fn converts_updates_with_incremental_pending_and_completed_entries(&self) {
        let result = mk_execution_update(true, vec![IncrementalEntry::Object::new("0".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 164")), vec![self.error], ResultPath::root_path()::segment("profile".to_owned()))], vec![CompletedEntry::new("0".to_owned(), vec![]), CompletedEntry::new("1".to_owned(), vec![self.error])], vec![PendingEntry::new("2".to_owned(), self.path.segment("profile".to_owned()), "".to_owned())]).to_execution_result();
        let update = assert_instance_of(todo!("translate ClassLiteralExpression at Kotlin line 169").java, result);
        assert_eq!(true, update.has_next);
        let entry = assert_instance_of(todo!("translate ClassLiteralExpression at Kotlin line 171").java, update.incremental.single());
        assert_eq!("0".to_owned(), entry.id);
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 173")), entry.data);
        assert_eq!(vec!["profile".to_owned()], entry.sub_path);
        assert_eq!(self.error.message, entry.errors.single().message);
        assert_eq!(vec!["0".to_owned(), "1".to_owned()], update.completed.todo!("translate CallExpression at Kotlin line 176"));
        assert_eq!(vec![], update.completed.first().errors);
        assert_eq!(self.error.message, update.completed.last().errors.single().message);
        assert_eq!("2".to_owned(), update.pending.single().id);
        assert_eq!(vec!["users".to_owned(), 0, "profile".to_owned()], update.pending.single().path);
        assert_eq!("".to_owned(), update.pending.single().label);
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 184"), todo!("translate BinaryExpression at Kotlin line 185"), todo!("translate BinaryExpression at Kotlin line 188"), todo!("translate BinaryExpression at Kotlin line 189")), result.to_specification());
    }

    pub fn omits_optional_empty_entries_and_preserves_empty_data(&self) {
        let result = mk_execution_update(false, vec![IncrementalEntry::Object::new("0".to_owned(), HashMap::new(), vec![], None)], vec![CompletedEntry::new("0".to_owned(), vec![])], vec![]).to_execution_result();
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 206"), todo!("translate BinaryExpression at Kotlin line 207"), todo!("translate BinaryExpression at Kotlin line 208")), result.to_specification());
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 213")), mk_execution_update(false, vec![], vec![], vec![]).to_execution_result().to_specification());
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 217")), mk_execution_result(HashMap::new(), vec![]).to_execution_result().to_specification());
    }

    pub fn preserves_engine_error_and_entry_order_in_properties_and_serialization(&self) {
        let a = GJGraphQLError::new_error()::message("a".to_owned())::path(vec!["x".to_owned()])::build();
        let b = GJGraphQLError::new_error()::message("b".to_owned())::path(vec!["x".to_owned()])::build();
        let z = GJGraphQLError::new_error()::message("a".to_owned())::path(vec!["z".to_owned()])::build();
        let errors = vec![z, b, a];
        let expected = errors.todo!("translate CallExpression at Kotlin line 228");
        let expected_paths = errors.todo!("translate CallExpression at Kotlin line 229");
        let expected_messages = errors.todo!("translate CallExpression at Kotlin line 230");
        let sync = mk_execution_result(None, errors).to_standard_execution_result();
        let initial = mk_incremental_execution_result(None, errors, vec![], false).to_execution_result();
        let legacy = GJExecutionResultImpl::new_execution_result()::errors(errors)::build()::to_standard_execution_result();
        assert_eq!(expected, sync.to_specification()["errors".to_owned()]);
        assert_eq!(expected, initial.to_specification()["errors".to_owned()]);
        assert_eq!(expected, legacy.to_specification()["errors".to_owned()]);
        let result = mk_execution_update(false, vec![IncrementalEntry::Object::new("1".to_owned(), HashMap::new(), errors, ResultPath::root_path())], vec![CompletedEntry::new("1".to_owned(), errors), CompletedEntry::new("0".to_owned(), vec![])], vec![]).to_execution_result();
        todo!("translate ForExpression at Kotlin line 247");
        assert_eq!(expected, result.incremental.single().to_specification()["errors".to_owned()]);
        assert_eq!(vec![], assert_instance_of(todo!("translate ClassLiteralExpression at Kotlin line 253").java, result.incremental.single()).sub_path);
        assert_eq!(expected, result.completed.first().to_specification()["errors".to_owned()]);
        assert_eq!(vec!["1".to_owned(), "0".to_owned()], result.completed.todo!("translate CallExpression at Kotlin line 255"));
    }

    pub fn delegates_custom_error_serialization_without_normalization(&self) {
        let specification = self.error_specification + map_of(todo!("translate BinaryExpression at Kotlin line 260"), todo!("translate BinaryExpression at Kotlin line 260"));
        let custom_error = todo!("translate ObjectLiteralExpression at Kotlin line 261");
        let errors = vec![custom_error];
        let sync = mk_execution_result(None, errors);
        let initial = mk_incremental_execution_result(None, errors, vec![PendingEntry::new("0".to_owned(), self.path, None)], true);
        let incremental = IncrementalEntry::Object::new("0".to_owned(), HashMap::new(), errors, None);
        let completed = CompletedEntry::new("0".to_owned(), errors);
        let update = mk_execution_update(false, vec![incremental], vec![completed], vec![]);
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 273")), sync.to_standard_execution_result().errors.single().extensions);
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 274")), initial.to_execution_result().errors.single().extensions);
        assert_eq!(sync.to_specification(), sync.to_execution_result().to_specification());
        assert_eq!(initial.to_specification(), initial.to_execution_result().to_specification());
        assert_eq!(update.to_specification(), update.to_execution_result().to_specification());
        let adapted_update = update.to_execution_result();
        assert_eq!(incremental.to_specification(), adapted_update.incremental.single().to_specification());
        assert_eq!(completed.to_specification(), adapted_update.completed.single().to_specification());
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 281")), adapted_update.incremental.single().errors.single().extensions);
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 282")), adapted_update.completed.single().errors.single().extensions);
        assert_eq!(vec![specification], GJExecutionResultImpl::new_execution_result()::errors(errors)::build()::to_execution_result()::to_specification()["errors".to_owned()]);
    }

    pub fn legacy_adapter_retains_non_map_data_and_extensions_without_rewriting_serialization(&self) {
        let result = GJExecutionResultImpl::new_execution_result()::data(vec!["value".to_owned()])::extensions(map_of(todo!("translate BinaryExpression at Kotlin line 293")))::build()::to_standard_execution_result();
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 297")), result.get_data());
        assert_eq!(true, result.is_data_present);
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 299")), result.extensions);
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 301"), todo!("translate BinaryExpression at Kotlin line 301")), result.to_specification());
    }

    pub fn legacy_adapter_rejects_graphql_java_incremental_results(&self) {
        let result = IncrementalExecutionResultImpl::new_incremental_execution_result()::build();
        todo!("translate CallExpression at Kotlin line 310");
    }

    fn mk_execution_result(&self, data: Option<HashMap<String, Option<KotlinAny>>>, errors: Vec<GJGraphQLError>, extensions: Option<HashMap<KotlinAny, Option<KotlinAny>>>, is_data_present: bool) -> GJExecutionResult { GJExecutionResult::new_execution_result()::todo!("translate CallExpression at Kotlin line 320")::errors(errors)::extensions(extensions)::build() }

    fn mk_incremental_execution_result(&self, data: Option<HashMap<String, Option<KotlinAny>>>, errors: Vec<GJGraphQLError>, pending: Vec<PendingEntry>, has_next: bool, extensions: Option<HashMap<KotlinAny, Option<KotlinAny>>>) -> IncrementalExecutionResult { EngineIncrementalExecutionResultImpl::new(mk_execution_result(data, errors, extensions), pending, has_next, empty_flow()) }

    fn mk_execution_update(&self, has_next: bool, incremental: Vec<IncrementalEntry>, completed: Vec<CompletedEntry>, pending: Vec<PendingEntry>) -> Update { UpdateExecutionResultImpl::new(has_next, incremental, completed, pending) }
}
