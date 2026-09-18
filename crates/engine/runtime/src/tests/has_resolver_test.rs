// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/HasResolverTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::tests::mocks::MockFieldUnbatchedResolverExecutor;
use vd_engine_api::tests::mocks::MockSchema;
use crate::tests::mocks::create_dispatcher_registry;

// Kotlin line 10
pub struct HasResolverTest {
    type_: Inferred,
}

impl HasResolverTest {
    pub fn new() -> Self {
        Self { type_: MockSchema::mk("extend type Query { testField: String }".to_owned())::schema::query_type }
    }

    pub fn never_always_returns_false(&self) {
        assert_false(HasResolver::Never::new(self.type_, "testField".to_owned()));
    }

    pub fn always_always_returns_true(&self) {
        assert!(HasResolver::Always::new(self.type_, "testField".to_owned()));
    }

    pub fn const_returns_configured_value(&self) {
        assert_false(HasResolver_const_false::new(self.type_, "testField".to_owned()));
        assert!(HasResolver_const_true::new(self.type_, "testField".to_owned()));
    }

    pub fn or_returns_true_when_either_check_returns_true(&self) {
        assert_false(has_resolver_never_or_has_resolver_never(self.type_, "testField".to_owned()));
        assert!(has_resolver_never_or_has_resolver_always(self.type_, "testField".to_owned()));
        assert!(has_resolver_always_or_has_resolver_never(self.type_, "testField".to_owned()));
        assert!(has_resolver_always_or_has_resolver_always(self.type_, "testField".to_owned()));
    }

    pub fn from_registry_returns_true_for_registered_resolver(&self) {
        let has_resolver = HasResolver::from_registry(registry_with_field_resolver());
        assert!(has_resolver(self.type_, "testField".to_owned()));
    }

    pub fn from_registry_returns_false_for_missing_resolver(&self) {
        let has_resolver = HasResolver::from_registry(registry_with_field_resolver());
        assert_false(has_resolver(self.type_, "otherField".to_owned()));
    }

    fn registry_with_field_resolver(&self) -> DispatcherRegistry { create_dispatcher_registry(map_of(todo!("translate BinaryExpression at Kotlin line 54"))) }
}
