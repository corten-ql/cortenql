// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/ObjectEngineResultImpl.kt
use std::collections::{HashMap, HashSet};
use vd_shared_deferred::deferred_extensions::completed_deferred;
use vd_engine_api::checker_result::CheckerResult;
use vd_engine_api::checker_result_context::CheckerResultContext;
use vd_engine_api::field_directives::FieldDirectives;
use crate::object_engine_result::ObjectEngineResult;

// Kotlin line 16
pub struct ObjectEngineResultImpl {
    pub type_: GraphQLObjectType,
    pub pending: bool,
    pub mat_source: Option<MatSource>,
    storage: Inferred,
    pub lazy_resolution_state: CompletableDeferred<LazyResolutionResult>,
    pub field_resolution_state: CompletableDeferred<()>,
}

impl ObjectEngineResultImpl {
    pub fn new(type_: GraphQLObjectType, pending: bool, mat_source: Option<MatSource>) -> Self {
        Self { type_, pending, mat_source, storage: ConcurrentHashMap::new(), lazy_resolution_state: todo!("translate CallExpression at Kotlin line 77"), field_resolution_state: CompletableDeferred::new() }
    }

    pub async fn fetch(&self, key: Key, slot_no: i32) -> Option<KotlinAny> {
        return get_value(key, slot_no).await_();
    }

    pub fn get_value(&self, key: Key, slot_no: i32) -> Value<KotlinAny> {
        if self.lazy_resolution_state.is_completed {
            todo!("translate SafeQualifiedExpression at Kotlin line 120");
            if is_resolved_to_null() {
                return Value::null_value;
            };
        };
        return maybe_initialize_key(key).get_value(slot_no);
    }

    pub fn compute_if_absent(&self, key: Key, block: Box<dyn Fn(SlotSetter) -> ()>) -> Value<KotlinAny> {
        return maybe_initialize_key(key).compute_if_absent(block).get_value(RAW_VALUE_SLOT);
    }

    pub async fn resolved_exception_or_null(&self) -> Option<KotlinError> {
        return todo!("translate CallExpression at Kotlin line 161").exception_or_null();
    }

    pub fn is_resolved_to_null(&self) -> bool {
        todo!("translate CallExpression at Kotlin line 168");
        return self.lazy_resolution_state.get_completed() == LazyResolutionResult::null;
    }

    fn maybe_initialize_key(&self, key: Key) -> Cell { self.storage.todo!("translate CallExpression at Kotlin line 178") }

    pub fn get_cell_optimistically(&self, key: Key) -> Cell { maybe_initialize_key(key) }

    pub fn resolve_exceptionally(&self, exception: KotlinError) {
        if !self.lazy_resolution_state.complete_exceptionally(exception) {
            let completion_exception = self.lazy_resolution_state.get_completion_exception_or_null();
            if completion_exception == exception {
                return;
            };
            todo!("map exception to Result at Kotlin line 204");
        };
    }

    pub fn resolve_to_value(&self) {
        if !self.lazy_resolution_state.complete(LazyResolutionResult::value) {
            todo!("translate SafeQualifiedExpression at Kotlin line 217");
            todo!("translate CallExpression at Kotlin line 220");
        };
    }

    pub fn resolve_to_null(&self) {
        if !self.lazy_resolution_state.complete(LazyResolutionResult::null) {
            todo!("translate SafeQualifiedExpression at Kotlin line 236");
            todo!("translate CallExpression at Kotlin line 239");
        };
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ObjectEngineResultImpl_LazyResolutionResult {
    VALUE,
    NULL
}

pub struct ObjectEngineResultImpl_Companion {
    default_slot_count: i32,
    pub raw_value_slot: i32,
    pub access_check_slot: i32,
}

impl ObjectEngineResultImpl_Companion {
    pub fn new() -> Self {
        Self { default_slot_count: 2, raw_value_slot: 0, access_check_slot: 1 }
    }

    pub fn new_cell(&self) -> Inferred { Cell::create(self.default_slot_count) }

    pub fn new_cell(&self, block: Box<dyn Fn(SlotSetter) -> ()>) -> Inferred { Cell::create(self.default_slot_count, block) }

    pub fn set_raw_value(&self, value: Value<FieldResolutionResult>) {
        self.set(self.raw_value_slot, value);
    }

    pub fn set_checker_value(&self, value: Value<Option<CheckerResult>>) {
        self.set(self.access_check_slot, value);
    }

    pub fn new_for_type(&self, type_: GraphQLObjectType, mat_source: Option<MatSource>) -> Inferred { ObjectEngineResultImpl::new(type_, mat_source) }

    pub fn new_pending_for_type(&self, type_: GraphQLObjectType, mat_source: Option<MatSource>) -> Inferred { ObjectEngineResultImpl::new(type_, true, mat_source) }
}

// Kotlin line 282
pub async fn fetch_field_result_for_resolver(receiver: ObjectEngineResultImpl, key: Key, field_directives: Option<FieldDirectives>) -> FieldResolutionResult {
    let field_result = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 292").unwrap_or_else(|| error(format!("Expected raw slot for `{}` to contain a FieldResolutionResult", key)));
    if field_result.errors.is_not_empty() {
        todo!("map exception to Result at Kotlin line 295");
    };
    todo!("translate SafeQualifiedExpression at Kotlin line 297");
    return field_result;
}

// Kotlin line 304
pub fn extract_resolver_checker_exception(checker_result: Option<KotlinAny>, field_directives: Option<FieldDirectives>) -> Option<KotlinError> {
    checker_result.unwrap_or_else(|| return None);
    if todo!("translate IsExpression at Kotlin line 312") {
        return IllegalStateException::new(format!("Expected access check slot to contain a CheckerResult, got {}", checker_result));
    };
    return todo!("translate SafeQualifiedExpression at Kotlin line 317");
}
