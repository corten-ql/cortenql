// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/SyncProxyEngineObjectDataTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::tests::mocks::create_schema;
use vd_shared_errors::unset_field_exception::UnsetFieldException;
use vd_shared_errors::exceptions::handle_framework_errors;
use vd_shared_errors::exceptions::null_on_data_failure;

// Kotlin line 19
pub struct SyncProxyEngineObjectDataTest {
    schema: Inferred,
    obj: Inferred,
}

impl SyncProxyEngineObjectDataTest {
    pub fn new() -> Self {
        Self { schema: create_schema(todo!("translate StringTemplateExpression at Kotlin line 21").trim_indent()), obj: self.schema.schema.get_object_type("Obj".to_owned()) }
    }

    pub fn get_returns_stored_values(&self) {
        let eod = SyncProxyEngineObjectData::new(self.obj, map_of(todo!("translate BinaryExpression at Kotlin line 36"), todo!("translate BinaryExpression at Kotlin line 36")));
        assert_eq!(1, eod.get("x".to_owned()));
        assert_eq!("hello".to_owned(), eod.get("y".to_owned()));
    }

    pub fn get_returns_null_for_null_values(&self) {
        let eod = SyncProxyEngineObjectData::new(self.obj, map_of(todo!("translate BinaryExpression at Kotlin line 47")));
        assert_eq!(None, eod.get("x".to_owned()));
    }

    pub fn get_throws_unset_field_exception_for_missing_selection(&self) {
        let eod = SyncProxyEngineObjectData::new(self.obj, map_of(todo!("translate BinaryExpression at Kotlin line 57")));
        todo!("translate CallExpression at Kotlin line 60");
    }

    pub fn get_uses_custom_error_message_template(&self) {
        let custom_message = "add it to @Resolver's objectValueFragment".to_owned();
        let eod = SyncProxyEngineObjectData::new(self.obj, map_of(todo!("translate BinaryExpression at Kotlin line 70")), custom_message);
        let exception = todo!("translate CallExpression at Kotlin line 74");
        todo!("translate CallExpression at Kotlin line 77");
    }

    pub fn get_or_null_returns_stored_values(&self) {
        let eod = SyncProxyEngineObjectData::new(self.obj, map_of(todo!("translate BinaryExpression at Kotlin line 86")));
        assert_eq!(1, eod.get_or_null("x".to_owned()));
    }

    pub fn get_or_null_returns_null_for_missing_selection(&self) {
        let eod = SyncProxyEngineObjectData::new(self.obj, map_of(todo!("translate BinaryExpression at Kotlin line 96")));
        assert_eq!(None, eod.get_or_null("missing".to_owned()));
    }

    pub fn get_selections_returns_all_keys(&self) {
        let eod = SyncProxyEngineObjectData::new(self.obj, map_of(todo!("translate BinaryExpression at Kotlin line 106"), todo!("translate BinaryExpression at Kotlin line 106")));
        assert_eq!(set_of("x".to_owned(), "y".to_owned()), eod.get_selections().to_set());
    }

    pub fn is_present_distinguishes_stored_null_from_an_unset_selection(&self) {
        let eod = SyncProxyEngineObjectData::new(self.obj, map_of(todo!("translate BinaryExpression at Kotlin line 116"), todo!("translate BinaryExpression at Kotlin line 116")));
        assert!(eod.is_present("x".to_owned()));
        assert!(eod.is_present("y".to_owned()));
        assert_false(eod.is_present("missing".to_owned()));
    }

    pub fn type_returns_the_object_type(&self) {
        let eod = SyncProxyEngineObjectData::new(self.obj, map_of(todo!("translate BinaryExpression at Kotlin line 128")));
        assert_same(self.obj, eod.type_);
    }

    pub fn is_present_returns_true_when_reading_the_selection_throws_a_stored_exception(&self) {
        let stored_exception = IllegalStateException::new("test error".to_owned());
        let eod = SyncProxyEngineObjectData::new(self.obj, map_of(todo!("translate BinaryExpression at Kotlin line 143")));
        assert!(eod.is_present("x".to_owned()));
        let thrown = todo!("translate CallExpression at Kotlin line 147");
        assert_same(stored_exception, thrown);
    }

    pub fn get_throws_stored_field_errors_exception(&self) {
        let stored_exception = FieldErrorsException::new(vec![]);
        let eod = SyncProxyEngineObjectData::new(self.obj, map_of(todo!("translate BinaryExpression at Kotlin line 158")));
        let thrown = todo!("translate CallExpression at Kotlin line 161");
        assert_same(stored_exception, thrown);
    }

    pub fn soft_accessor_handling_returns_null_for_stored_field_errors(&self) {
        let eod = SyncProxyEngineObjectData::new(self.obj, map_of(todo!("translate BinaryExpression at Kotlin line 171")));
        let result = todo!("translate CallExpression at Kotlin line 174");
        assert_null(result);
    }

    pub fn get_or_null_throws_stored_exception(&self) {
        let stored_exception = RuntimeException::new("access denied".to_owned());
        let eod = SyncProxyEngineObjectData::new(self.obj, map_of(todo!("translate BinaryExpression at Kotlin line 186")));
        let thrown = todo!("translate CallExpression at Kotlin line 189");
        assert_same(stored_exception, thrown);
    }

    pub fn get_stored_exception_preserves_original_stack_trace(&self) {
        let stored_exception = IllegalAccessException::new("no access".to_owned());
        let original_stack_trace = stored_exception.stack_trace;
        let eod = SyncProxyEngineObjectData::new(self.obj, map_of(todo!("translate BinaryExpression at Kotlin line 203")));
        let thrown = todo!("translate CallExpression at Kotlin line 206");
        assert_eq!(original_stack_trace.to_list(), thrown.stack_trace.to_list());
    }

    pub fn mixed_values_and_errors_only_errors_throw_on_access(&self) {
        let stored_exception = RuntimeException::new("error on y".to_owned());
        let eod = SyncProxyEngineObjectData::new(self.obj, map_of(todo!("translate BinaryExpression at Kotlin line 220"), todo!("translate BinaryExpression at Kotlin line 221")));
        assert_eq!(42, eod.get("x".to_owned()));
        let thrown = todo!("translate CallExpression at Kotlin line 229");
        assert_same(stored_exception, thrown);
    }

    pub fn get_selections_includes_keys_with_stored_exceptions(&self) {
        let eod = SyncProxyEngineObjectData::new(self.obj, map_of(todo!("translate BinaryExpression at Kotlin line 240"), todo!("translate BinaryExpression at Kotlin line 241")));
        assert_eq!(set_of("x".to_owned(), "y".to_owned()), eod.get_selections().to_set());
    }

    pub fn fetch_delegates_to_get(&self) -> Inferred { todo!("translate CallExpression at Kotlin line 255") }

    pub fn fetch_throws_unset_field_exception_for_missing_selection(&self) { todo!("translate CallExpression at Kotlin line 267") }

    pub fn fetch_throws_stored_exception(&self) -> Inferred { todo!("translate CallExpression at Kotlin line 280") }

    pub fn fetch_or_null_delegates_to_get_or_null(&self) -> Inferred { todo!("translate CallExpression at Kotlin line 295") }

    pub fn fetch_or_null_throws_stored_exception(&self) -> Inferred { todo!("translate CallExpression at Kotlin line 307") }

    pub fn fetch_selections_delegates_to_get_selections(&self) -> Inferred { todo!("translate CallExpression at Kotlin line 322") }

    pub fn get_returns_null_for_excluded_key_instead_of_throwing_unset_field_exception(&self) {
        let eod = SyncProxyEngineObjectData::new(self.obj, map_of(todo!("translate BinaryExpression at Kotlin line 340")), set_of("y".to_owned()));
        assert_null(eod.get("y".to_owned()));
    }

    pub fn is_present_returns_true_for_a_conditionally_excluded_selection(&self) {
        let eod = SyncProxyEngineObjectData::new(self.obj, HashMap::new(), set_of("y".to_owned()));
        assert!(eod.is_present("y".to_owned()));
        assert_false(eod.is_present("missing".to_owned()));
    }

    pub fn get_throws_unset_field_exception_for_key_absent_from_both_data_and_excluded_keys(&self) {
        let eod = SyncProxyEngineObjectData::new(self.obj, map_of(todo!("translate BinaryExpression at Kotlin line 363")), set_of("y".to_owned()));
        todo!("translate CallExpression at Kotlin line 367");
    }

    pub fn get_multiple_excluded_keys_all_return_null(&self) {
        let eod = SyncProxyEngineObjectData::new(self.obj, HashMap::new(), set_of("x".to_owned(), "y".to_owned()));
        assert_null(eod.get("x".to_owned()));
        assert_null(eod.get("y".to_owned()));
    }

    pub fn fetch_returns_null_for_excluded_key(&self) -> Inferred { todo!("translate CallExpression at Kotlin line 386") }

    pub fn checker_wrapper_preserves_presence_semantics(&self) {
        let delegate = SyncProxyEngineObjectData::new(self.obj, map_of(todo!("translate BinaryExpression at Kotlin line 398")));
        let eod = CheckerSyncEngineObjectData::new(mockk(), delegate);
        assert!(eod.is_present("x".to_owned()));
        assert_false(eod.is_present("missing".to_owned()));
    }

    pub fn to_string_includes_type_name_and_data(&self) {
        let eod = SyncProxyEngineObjectData::new(self.obj, map_of(todo!("translate BinaryExpression at Kotlin line 413"), todo!("translate BinaryExpression at Kotlin line 413")));
        let str = eod.to_string();
        todo!("translate CallExpression at Kotlin line 417");
        todo!("translate CallExpression at Kotlin line 418");
    }
}
