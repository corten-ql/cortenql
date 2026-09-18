// Draft only. Source core/tenant/api/src/testFixtures/kotlin/viaduct/api/testing/types/ReferenceSpy.kt
use std::collections::{HashMap, HashSet};
use crate::execution_context::ExecutionContext;
use crate::root_field_call::RootFieldCall;
use crate::input_like_base::InputLikeBase;
use crate::root_object_field::RootObjectField;
use crate::arguments::Arguments;
use vd_shared_apiannotations::experimental_api::ExperimentalApi;
use vd_shared_apiannotations::internal_api::InternalApi;

// Kotlin line 11
pub struct ReferenceSpy {
    calls: Inferred,
    context: Option<ExecutionContext>,
}

impl ReferenceSpy {
    pub fn new() -> Self {
        Self { calls: vec![], context: None }
    }

    pub fn assert_called_exactly(&self, expected_calls: RootFieldCall<KotlinAny>) {
        let context = todo!("translate CallExpression at Kotlin line 28");
        let expected = expected_calls.todo!("translate CallExpression at Kotlin line 31");
        let actual = self.calls.to_list();
        if actual != expected {
            todo!("map exception to Result at Kotlin line 34");
        };
    }

    pub fn assert_call_arguments_of<A>(&self, field: RootObjectField<KotlinAny, KotlinAny, A>, predicate: Box<dyn Fn(Vec<A>) -> bool>) {
        let invocations = invocations_of(field);
        if !predicate(invocations.arguments_as()) {
            todo!("map exception to Result at Kotlin line 52");
        };
    }

    pub fn assert_call_arguments_of_first<A>(&self, field: RootObjectField<KotlinAny, KotlinAny, A>, predicate: Box<dyn Fn(A) -> bool>) {
        let invocations = invocations_of(field);
        if invocations.is_empty() {
            todo!("map exception to Result at Kotlin line 69");
        };
        if !predicate(invocations.arguments_as().first()) {
            todo!("map exception to Result at Kotlin line 72");
        };
    }

    fn invocations_of(&self, field: RootObjectField<KotlinAny, KotlinAny, KotlinAny>) -> Vec<ReferenceInvocation> { self.calls.todo!("translate CallExpression at Kotlin line 79") }

    pub fn attach(&self, context: ExecutionContext) {
        self.context = context;
    }

    pub fn record(&self, invocation: ReferenceInvocation) {
        self.calls += invocation;
    }
}

// Kotlin line 90
#[derive(Debug, Clone, PartialEq)]
pub struct ReferenceInvocation {
    pub path: Vec<String>,
    pub arguments: Arguments,
}

impl ReferenceInvocation {
    pub fn new(path: Vec<String>, arguments: Arguments) -> Self {
        Self { path, arguments }
    }
}

// Kotlin line 95
fn arguments_as<A>(receiver: Vec<ReferenceInvocation>) -> Vec<A> { todo!("translate CallExpression at Kotlin line 96") }

// Kotlin line 98
fn path_name(receiver: RootObjectField<KotlinAny, KotlinAny, KotlinAny>) -> String { path_from_query_root.join_to_string(".".to_owned()) }

// Kotlin line 101
fn render(receiver: Vec<ReferenceInvocation>) -> String { if is_empty() {
    "  <none>".to_owned();
} else {
    todo!("translate CallExpression at Kotlin line 105").join_to_string("\n".to_owned());
} }

// Kotlin line 111
fn describe(receiver: Arguments) -> KotlinAny { if todo!("translate IsExpression at Kotlin line 112") { input_data } else { self } }
