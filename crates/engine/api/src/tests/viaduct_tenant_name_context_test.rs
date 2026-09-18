// Draft only. Source core/engine/api/src/test/kotlin/viaduct/engine/api/instrumentation/ViaductTenantNameContextTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 15
pub struct ViaductTenantNameContextTest {

}

impl ViaductTenantNameContextTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn get_current_returns_null_when_no_context_has_been_set_on_the_current_thread(&self) {
        let fresh_thread_result = todo!("translate CallExpression at Kotlin line 18");
        assert_null(fresh_thread_result);
    }

    pub fn tenant_name_stores_and_returns_a_non_null_string_value(&self) {
        let context = ViaductTenantNameContext::new("my-tenant".to_owned());
        assert_eq!("my-tenant".to_owned(), context.tenant_name);
    }

    pub fn tenant_name_stores_and_returns_a_null_value(&self) {
        let context = ViaductTenantNameContext::new(None);
        assert_null(context.tenant_name);
    }

    pub fn as_coroutine_context_makes_get_current_return_the_given_context_inside_the_coroutine(&self) {
        let tenant_context = ViaductTenantNameContext::new("coroutine-tenant".to_owned());
        let captured_context = todo!("translate CallExpression at Kotlin line 41");
        assert_eq!(tenant_context, captured_context);
    }

    pub fn as_coroutine_context_with_null_tenant_name_makes_get_current_return_context_with_null_tenant_name_inside_the_coroutine(&self) {
        let tenant_context = ViaductTenantNameContext::new(None);
        let captured_context = todo!("translate CallExpression at Kotlin line 54");
        assert_eq!(tenant_context, captured_context);
        assert_null(todo!("translate SafeQualifiedExpression at Kotlin line 61"));
    }

    pub fn get_current_returns_null_on_a_new_thread_even_after_context_was_set_via_coroutine_on_another_thread(&self) {
        let tenant_context = ViaductTenantNameContext::new("other-thread-tenant".to_owned());
        todo!("translate CallExpression at Kotlin line 69");
        let result_on_new_thread = todo!("translate CallExpression at Kotlin line 76");
        assert_null(result_on_new_thread);
    }

    pub fn get_current_returns_null_after_exiting_the_coroutine_context_scope(&self) {
        let tenant_context = ViaductTenantNameContext::new("scoped-tenant".to_owned());
        todo!("translate CallExpression at Kotlin line 85");
        let result_after_scope = todo!("translate CallExpression at Kotlin line 93");
        assert_null(result_after_scope);
    }

    pub fn failures_on_a_new_thread_are_reported_to_the_test_thread(&self) {
        let failure = AssertionError::new("worker failed".to_owned());
        let thrown = todo!("translate CallExpression at Kotlin line 101");
        assert_same(failure, thrown.cause);
    }

    fn run_on_new_thread<T>(&self, block: Box<dyn Fn() -> T>) -> T {
        let task = todo!("translate CallExpression at Kotlin line 110");
        Thread::new(task)::start();
        return task.get();
    }
}
