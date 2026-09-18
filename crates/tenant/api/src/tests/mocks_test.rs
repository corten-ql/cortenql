// Draft only. Source core/tenant/api/src/test/kotlin/viaduct/api/mocks/MocksTest.kt
use std::collections::{HashMap, HashSet};
use crate::execution_context::ExecutionContext;
use crate::root_field_call::RootFieldCall;
use crate::global_id::GlobalID;
use crate::root_object_field_impl::RootObjectFieldImpl;
use crate::internal_context::internal;
use crate::type_::Type;
use crate::selection_set::SelectionSet;
use crate::arguments::Arguments;
use crate::grt::GRT;
use crate::object::Object;
use crate::query::Query;
use vd_shared_arbitrary::graph_ql_strings::graph_ql_name;
use vd_engine_api::tests::mocks::MockSchema;

// Kotlin line 29
pub struct MocksTest {
    foo_parent: Inferred,
    foo_result: Inferred,
}

impl MocksTest {
    pub fn new() -> Self {
        Self { foo_parent: Type::of_class(todo!("translate ClassLiteralExpression at Kotlin line 86")), foo_result: Type::of_class(todo!("translate ClassLiteralExpression at Kotlin line 87")) }
    }

    pub fn internal_context_execution_context(&self) {
        let ec = MockExecutionContext::create();
        assert_same(ec, ec.internal.execution_context);
    }

    pub fn internal_context_resolver_execution_context(&self) {
        let ec = MockResolverExecutionContext::create();
        assert_same(ec, ec.internal.resolver_execution_context);
    }

    pub fn internal_context_execution_context_not_an_execution_context(&self) {
        let ic = MockInternalContext::new(MockSchema::minimal);
        let ec = ic.resolver_execution_context;
        assert_same(ec, ec.internal);
    }

    pub fn mock_type_mk_node_object(&self) { todo!("translate CallExpression at Kotlin line 51") }

    pub fn global_id_equals(&self) { todo!("translate CallExpression at Kotlin line 59") }

    pub fn mock_reflection_loader(&self) {
        let foo = MockType::new("Foo".to_owned(), todo!("translate ClassLiteralExpression at Kotlin line 71"));
        let bar = MockType::new("Bar".to_owned(), todo!("translate ClassLiteralExpression at Kotlin line 72"));
        let loader = MockReflectionLoader::new(foo, bar);
        Assertions::assert_eq!(foo, loader.reflection_for("Foo".to_owned()));
        Assertions::assert_eq!(bar, loader.reflection_for("Bar".to_owned()));
        todo!("translate CallExpression at Kotlin line 77");
    }

    fn call_of<T>(&self, object_field: RootObjectFieldImpl<KotlinAny, T, KotlinAny>) -> RootFieldCall<T> { todo!("translate ObjectLiteralExpression at Kotlin line 90") }

    pub fn ref_throws_when_no_reference_spy_is_provided(&self) {
        let ctx = MockResolverExecutionContext::create();
        let field = RootObjectFieldImpl::new("foo".to_owned(), self.foo_parent, self.foo_result, vec!["foo".to_owned()]);
        let error = todo!("translate CallExpression at Kotlin line 105");
        assert!(todo!("translate PostfixExpression at Kotlin line 108").contains("root field reference to 'foo'".to_owned()));
        assert!(todo!("translate PostfixExpression at Kotlin line 109").contains("no referenceSpy was provided".to_owned()));
    }

    pub fn mock_field_execution_context_exposes_independently_supplied_owned_selections(&self) {
        let requested = SelectionSet::empty(self.foo_result);
        let owned = SelectionSet::empty(self.foo_result);
        let ctx = MockFieldExecutionContext::new(NullObject, NullQuery, Arguments::no_arguments, None, requested, MockInternalContext::new(MockSchema::minimal), owned);
        assert_same(requested, ctx.selections());
        assert_same(owned, ctx.owned_selections());
    }
}

pub struct MocksTest_FooParent {

}

impl MocksTest_FooParent {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct MocksTest_FooResult {

}

impl MocksTest_FooResult {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct MocksTest_NullObject {

}

impl MocksTest_NullObject {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct MocksTest_NullQuery {

}

impl MocksTest_NullQuery {
    pub fn new() -> Self {
        Self {  }
    }
}
