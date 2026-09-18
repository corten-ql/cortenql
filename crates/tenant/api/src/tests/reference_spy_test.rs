// Draft only. Source core/tenant/api/src/test/kotlin/viaduct/api/testing/spec/base/ReferenceSpyTest.kt
use std::collections::{HashMap, HashSet};
use crate::execution_context::ExecutionContext;
use crate::root_field_call::RootFieldCall;
use crate::input_like_base::InputLikeBase;
use crate::internal_context::InternalContext;
use crate::object_base::ObjectBase;
use crate::root_object_field_impl::RootObjectFieldImpl;
use crate::tests::execution_context_mocks::MockFieldExecutionContext;
use crate::tests::execution_context_mocks::MockInternalContext;
use crate::tests::execution_context_mocks::MockResolverExecutionContext;
use crate::type_::Type;
use crate::selection_set::SelectionSet;
use crate::tests::null_object::NullObject;
use crate::tests::null_query::NullQuery;
use crate::tests::reference_spy::ReferenceSpy;
use crate::arguments::Arguments;
use crate::grt::GRT;
use crate::object::Object;
use crate::query::Query;
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::root_field_reference::RootFieldReference;
use vd_engine_api::tests::mocks::MockSchema;

// Kotlin line 32
pub struct ReferenceSpyTestResult {
    pub context: InternalContext,
    pub engine_object_data: EngineObjectData,
}

impl ReferenceSpyTestResult {
    pub fn new(context: InternalContext, engine_object_data: EngineObjectData) -> Self {
        Self { context, engine_object_data }
    }
}

// Kotlin line 37
pub struct ReferenceSpyTest {
    internal_context: Inferred,
    foo_parent: Inferred,
    result_type: Inferred,
}

impl ReferenceSpyTest {
    pub fn new() -> Self {
        Self { internal_context: MockInternalContext::new(MockSchema::mk(todo!("translate StringTemplateExpression at Kotlin line 72").trim_indent())), foo_parent: Type::of_class(todo!("translate ClassLiteralExpression at Kotlin line 84")), result_type: Type::of_class(todo!("translate ClassLiteralExpression at Kotlin line 85")) }
    }

    fn foo_field_no_args(&self) -> Inferred { RootObjectFieldImpl::new("foo".to_owned(), self.foo_parent, self.result_type, vec!["foo".to_owned()]) }

    fn foo_field_with_args(&self) -> Inferred { RootObjectFieldImpl::new("foo".to_owned(), self.foo_parent, self.result_type, vec!["foo".to_owned()]) }

    fn bar_field(&self) -> Inferred { RootObjectFieldImpl::new("bar".to_owned(), self.foo_parent, self.result_type, vec!["bar".to_owned()]) }

    fn bar_field_with_args(&self) -> Inferred { RootObjectFieldImpl::new("bar".to_owned(), self.foo_parent, self.result_type, vec!["bar".to_owned()]) }

    fn reference_call<A, T>(&self, field: RootObjectFieldImpl<FooParent, T, A>, arguments: A) -> RootFieldCall<T> { todo!("translate ObjectLiteralExpression at Kotlin line 123") }

    fn context(&self, spy: ReferenceSpy) -> MockResolverExecutionContext<Query> {
        return MockResolverExecutionContext::new(self.internal_context, spy);
    }

    pub fn assert_called_exactly_matches_calls_in_order(&self) {
        let spy = ReferenceSpy::new();
        let context = context(spy);
        context.ref_(reference_call(foo_field_no_args(), Arguments::no_arguments));
        context.ref_(reference_call(bar_field(), Arguments::no_arguments));
        spy.assert_called_exactly(reference_call(foo_field_no_args(), Arguments::no_arguments), reference_call(bar_field(), Arguments::no_arguments));
    }

    pub fn assert_called_exactly_compares_arguments(&self) {
        let spy = ReferenceSpy::new();
        let context = context(spy);
        context.ref_(reference_call(foo_field_with_args(), FakeArgs::new("actual".to_owned(), self.internal_context)));
        let error = todo!("translate CallExpression at Kotlin line 157");
        assert!(todo!("translate PostfixExpression at Kotlin line 163").contains("token=expected".to_owned()));
        assert!(todo!("translate PostfixExpression at Kotlin line 164").contains("token=actual".to_owned()));
    }

    pub fn assert_called_exactly_reports_missing_and_unexpected_calls(&self) {
        let spy = ReferenceSpy::new();
        let context = context(spy);
        context.ref_(reference_call(foo_field_no_args(), Arguments::no_arguments));
        let error = todo!("translate CallExpression at Kotlin line 174");
        assert!(todo!("translate PostfixExpression at Kotlin line 178").contains("Expected:".to_owned()));
        assert!(todo!("translate PostfixExpression at Kotlin line 179").contains("Actual:".to_owned()));
        assert!(todo!("translate PostfixExpression at Kotlin line 180").contains("bar".to_owned()));
        assert!(todo!("translate PostfixExpression at Kotlin line 181").contains("foo".to_owned()));
    }

    pub fn assert_called_exactly_preserves_repeated_calls(&self) {
        let spy = ReferenceSpy::new();
        let context = context(spy);
        let call = reference_call(foo_field_no_args(), Arguments::no_arguments);
        todo!("translate CallExpression at Kotlin line 190");
        spy.assert_called_exactly(call, call);
    }

    pub fn assert_called_exactly_rejects_reordered_or_omitted_repeated_calls(&self) {
        let spy = ReferenceSpy::new();
        let context = context(spy);
        let foo = reference_call(foo_field_no_args(), Arguments::no_arguments);
        let bar = reference_call(bar_field(), Arguments::no_arguments);
        context.ref_(foo);
        context.ref_(bar);
        context.ref_(foo);
        todo!("translate CallExpression at Kotlin line 206");
        todo!("translate CallExpression at Kotlin line 207");
    }

    pub fn assert_call_arguments_of_sees_every_call_to_the_field_in_order(&self) {
        let spy = ReferenceSpy::new();
        let context = context(spy);
        context.ref_(reference_call(foo_field_with_args(), FakeArgs::new("first".to_owned(), self.internal_context)));
        context.ref_(reference_call(foo_field_with_args(), FakeArgs::new("second".to_owned(), self.internal_context)));
        spy.todo!("translate CallExpression at Kotlin line 218");
    }

    pub fn assert_call_arguments_of_ignores_calls_to_other_fields(&self) {
        let spy = ReferenceSpy::new();
        let context = context(spy);
        context.ref_(reference_call(bar_field(), Arguments::no_arguments));
        context.ref_(reference_call(foo_field_with_args(), FakeArgs::new("only".to_owned(), self.internal_context)));
        spy.todo!("translate CallExpression at Kotlin line 231");
    }

    pub fn assert_call_arguments_of_keeps_each_field_s_arguments_separate_when_several_types_are_recorded(&self) {
        let spy = ReferenceSpy::new();
        let context = context(spy);
        context.ref_(reference_call(foo_field_with_args(), FakeArgs::new("first foo".to_owned(), self.internal_context)));
        context.ref_(reference_call(bar_field_with_args(), OtherArgs::new("only bar".to_owned(), self.internal_context)));
        context.ref_(reference_call(foo_field_with_args(), FakeArgs::new("second foo".to_owned(), self.internal_context)));
        spy.todo!("translate CallExpression at Kotlin line 243");
        spy.todo!("translate CallExpression at Kotlin line 246");
        spy.todo!("translate CallExpression at Kotlin line 249");
    }

    pub fn assert_call_arguments_of_failure_names_the_field_and_renders_the_recorded_calls(&self) {
        let spy = ReferenceSpy::new();
        let context = context(spy);
        context.ref_(reference_call(foo_field_with_args(), FakeArgs::new("actual".to_owned(), self.internal_context)));
        let error = todo!("translate CallExpression at Kotlin line 259");
        assert!(todo!("translate PostfixExpression at Kotlin line 263").contains("foo".to_owned()));
        assert!(todo!("translate PostfixExpression at Kotlin line 264").contains("token=actual".to_owned()));
    }

    pub fn assert_call_arguments_of_first_reads_the_first_call_to_the_field(&self) {
        let spy = ReferenceSpy::new();
        let context = context(spy);
        context.ref_(reference_call(foo_field_with_args(), FakeArgs::new("first".to_owned(), self.internal_context)));
        context.ref_(reference_call(foo_field_with_args(), FakeArgs::new("second".to_owned(), self.internal_context)));
        spy.todo!("translate CallExpression at Kotlin line 275");
    }

    pub fn assert_call_arguments_of_first_fails_when_the_field_was_never_referenced(&self) {
        let spy = ReferenceSpy::new();
        let context = context(spy);
        context.ref_(reference_call(bar_field(), Arguments::no_arguments));
        let error = todo!("translate CallExpression at Kotlin line 285");
        assert!(todo!("translate PostfixExpression at Kotlin line 289").contains("none was created".to_owned()));
    }

    pub fn resolver_receives_an_opaque_root_field_reference(&self) {
        let spy = ReferenceSpy::new();
        let result = context(spy).ref_(reference_call(foo_field_no_args(), Arguments::no_arguments));
        assert!(todo!("translate IsExpression at Kotlin line 298"));
    }

    pub fn ref_builds_the_call_arguments_with_this_context(&self) {
        let spy = ReferenceSpy::new();
        let context = context(spy);
        let mut received_context: Option<ExecutionContext> = None;
        let call = todo!("translate ObjectLiteralExpression at Kotlin line 306");
        context.ref_(call);
        assert_same(context, received_context);
    }

    pub fn mock_field_execution_context_records_through_the_spy_it_was_given(&self) {
        let spy = ReferenceSpy::new();
        let ctx = MockFieldExecutionContext::new(NullObject, NullQuery, Arguments::no_arguments, None, SelectionSet::no_selections, self.internal_context, spy);
        ctx.ref_(reference_call(foo_field_no_args(), Arguments::no_arguments));
        spy.assert_called_exactly(reference_call(foo_field_no_args(), Arguments::no_arguments));
    }
}

pub struct ReferenceSpyTest_FooParent {

}

impl ReferenceSpyTest_FooParent {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct ReferenceSpyTest_FakeArgs {
    pub token: String,
    pub internal_context: InternalContext,
    pub input_data: Inferred,
    pub graph_ql_input_object_type: GraphQLInputObjectType,
    pub context: Inferred,
}

impl ReferenceSpyTest_FakeArgs {
    pub fn new(token: String, internal_context: InternalContext) -> Self {
        Self { token, internal_context, input_data: map_of(todo!("translate BinaryExpression at Kotlin line 44")), graph_ql_input_object_type: GraphQLInputObjectType::new_input_object()::name("FakeArgs".to_owned())::todo!("translate CallExpression at Kotlin line 48")::build(), context: internal_context }
    }
}

pub struct ReferenceSpyTest_OtherArgs {
    pub label: String,
    pub internal_context: InternalContext,
    pub input_data: Inferred,
    pub graph_ql_input_object_type: GraphQLInputObjectType,
    pub context: Inferred,
}

impl ReferenceSpyTest_OtherArgs {
    pub fn new(label: String, internal_context: InternalContext) -> Self {
        Self { label, internal_context, input_data: map_of(todo!("translate BinaryExpression at Kotlin line 59")), graph_ql_input_object_type: GraphQLInputObjectType::new_input_object()::name("OtherArgs".to_owned())::todo!("translate CallExpression at Kotlin line 63")::build(), context: internal_context }
    }
}
