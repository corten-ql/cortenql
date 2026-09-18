// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/context/CompositeLocalContextTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 12
pub struct CompositeLocalContextTest {

}

impl CompositeLocalContextTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn can_get_context_object_from_composite_local_context(&self) {
        let ctx = CompositeLocalContext::with_contexts(TestContext::new(map_of(todo!("translate BinaryExpression at Kotlin line 19"))));
        let test_ctx = ctx.get();
        assert_not_null(test_ctx);
    }

    pub fn adds_new_context_in_composite_local_context(&self) {
        let ctx = CompositeLocalContext::empty;
        let updated_ctx = ctx.add_or_update(TestContext::new(map_of(todo!("translate BinaryExpression at Kotlin line 27"))));
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 28")), todo!("translate SafeQualifiedExpression at Kotlin line 28"));
    }

    pub fn can_update_existing_context_in_composite_local_context(&self) {
        let ctx = CompositeLocalContext::with_contexts(TestContext::new(map_of(todo!("translate BinaryExpression at Kotlin line 33"))));
        let updated_ctx = ctx.add_or_update(TestContext::new(map_of(todo!("translate BinaryExpression at Kotlin line 34"))));
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 35")), todo!("translate SafeQualifiedExpression at Kotlin line 35"));
    }

    pub fn can_update_existing_context_in_composite_local_context_with_multiple_contexts(&self) {
        let ctx = CompositeLocalContext::with_contexts(TestContext::new(map_of(todo!("translate BinaryExpression at Kotlin line 42"))), OtherTestContext::new(map_of(todo!("translate BinaryExpression at Kotlin line 43"))));
        let updated_ctx = ctx.add_or_update(TestContext::new(map_of(todo!("translate BinaryExpression at Kotlin line 45"))));
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 46")), todo!("translate SafeQualifiedExpression at Kotlin line 46"));
    }

    pub fn composite_local_context_is_immutable(&self) {
        let base = CompositeLocalContext::empty;
        let next = base.add_or_update(TestContext::new());
        assert_not_equals(base, next);
        assert_not_same(base, next);
    }

    pub fn find_will_throw_if_there_is_no_context(&self) {
        let subject = new_data_fetching_environment().build();
        todo!("translate CallExpression at Kotlin line 60");
    }

    pub fn find_will_throw_if_the_context_is_not_composite(&self) {
        let subject = new_data_fetching_environment().local_context("Hi".to_owned()).build();
        todo!("translate CallExpression at Kotlin line 68");
    }

    pub fn find_will_throw_if_the_context_does_not_contain_type_requested(&self) {
        let subject = new_data_fetching_environment().local_context(CompositeLocalContext::empty).build();
        todo!("translate CallExpression at Kotlin line 76");
    }

    pub fn find_works_in_expected_case(&self) {
        let ctx = TestContext::new();
        let composite_ctx = CompositeLocalContext::with_contexts(ctx);
        let subject = new_data_fetching_environment().local_context(composite_ctx).build();
        assert_same(ctx, subject.find_local_context_for_type());
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct CompositeLocalContextTest_TestContext {
    pub data: HashMap<String, String>,
}

impl CompositeLocalContextTest_TestContext {
    pub fn new(data: HashMap<String, String>) -> Self {
        Self { data }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct CompositeLocalContextTest_OtherTestContext {
    pub data: HashMap<String, String>,
}

impl CompositeLocalContextTest_OtherTestContext {
    pub fn new(data: HashMap<String, String>) -> Self {
        Self { data }
    }
}
