// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/IsResolverSelectiveTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::coordinate::Coordinate;
use vd_engine_api::tests::mocks::MockFieldUnbatchedResolverExecutor;
use crate::tests::mocks::create_dispatcher_registry;

// Kotlin line 10
pub struct IsResolverSelectiveTest {
    coordinate: Inferred,
}

impl IsResolverSelectiveTest {
    pub fn new() -> Self {
        Self { coordinate: Coordinate::new("TestType".to_owned(), "testField".to_owned()) }
    }

    pub fn never_always_returns_false(&self) {
        assert_false(IsResolverSelective::Never::new(self.coordinate));
    }

    pub fn always_always_returns_true(&self) {
        assert!(IsResolverSelective::Always::new(self.coordinate));
    }

    pub fn const_false_always_returns_false(&self) {
        let is_resolver_selective = IsResolverSelective::const_(false);
        assert_false(is_resolver_selective(self.coordinate));
    }

    pub fn const_true_always_returns_true(&self) {
        let is_resolver_selective = IsResolverSelective::const_(true);
        assert!(is_resolver_selective(self.coordinate));
    }

    pub fn or_returns_true_when_first_predicate_returns_true(&self) {
        let is_resolver_selective = IsResolverSelective::const_(true)::or(IsResolverSelective::const_(false));
        assert!(is_resolver_selective(self.coordinate));
    }

    pub fn or_returns_true_when_second_predicate_returns_true(&self) {
        let is_resolver_selective = IsResolverSelective::const_(false)::or(IsResolverSelective::const_(true));
        assert!(is_resolver_selective(self.coordinate));
    }

    pub fn or_returns_false_when_both_predicates_return_false(&self) {
        let is_resolver_selective = IsResolverSelective::const_(false)::or(IsResolverSelective::const_(false));
        assert_false(is_resolver_selective(self.coordinate));
    }

    pub fn from_registry_returns_true_for_selective_resolver(&self) {
        let dispatcher_registry = dispatcher_registry_with_field_resolver(true);
        let is_resolver_selective = IsResolverSelective::from_registry(dispatcher_registry);
        assert!(is_resolver_selective(self.coordinate));
    }

    pub fn from_registry_returns_false_when_resolver_is_missing(&self) {
        let is_resolver_selective = IsResolverSelective::from_registry(DispatcherRegistry::empty);
        assert_false(is_resolver_selective(self.coordinate));
    }

    pub fn from_registry_returns_false_for_non_selective_resolver(&self) {
        let dispatcher_registry = dispatcher_registry_with_field_resolver(false);
        let is_resolver_selective = IsResolverSelective::from_registry(dispatcher_registry);
        assert_false(is_resolver_selective(self.coordinate));
    }

    fn dispatcher_registry_with_field_resolver(&self, is_selective: bool) -> DispatcherRegistry { create_dispatcher_registry(map_of(todo!("translate BinaryExpression at Kotlin line 86"))) }
}
