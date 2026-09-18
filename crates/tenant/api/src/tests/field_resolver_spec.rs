// Draft only. Source core/tenant/api/src/testFixtures/kotlin/viaduct/api/testing/spec/FieldResolverSpec.kt
use std::collections::{HashMap, HashSet};
use crate::connection_field_execution_context::ConnectionFieldExecutionContext;
use crate::field_execution_context::FieldExecutionContext;
use crate::internal_context::InternalContext;
use crate::selection_set_factory::SelectionSetFactory;
use crate::tests::execution_context_mocks::MockConnectionFieldExecutionContext;
use crate::tests::execution_context_mocks::MockFieldExecutionContext;
use crate::resolver::Resolver;
use crate::selection_set::SelectionSet;
use crate::tests::base_field_spec::BaseFieldSpec;
use crate::tests::null_object::NullObject;
use crate::tests::null_query::NullQuery;
use crate::arguments::Arguments;
use crate::connection::Connection;
use crate::connection_arguments::ConnectionArguments;
use crate::object::Object;
use crate::query::Query;
use vd_shared_apiannotations::experimental_api::ExperimentalApi;
use vd_shared_apiannotations::internal_api::InternalApi;

// Kotlin line 22
pub struct FieldResolverSpec<O, Q, A> {
    pub query_value: Option<Q>,
    pub object_value: Option<O>,
}

impl<O, Q, A> FieldResolverSpec<O, Q, A> {
    pub fn new() -> Self {
        Self { query_value: None, object_value: None }
    }

    pub fn create_context(&self, resolver_class: Class<KotlinAny>, internal_context: InternalContext, selection_set_factory: SelectionSetFactory) -> FieldExecutionContext<KotlinAny, KotlinAny, KotlinAny, KotlinAny> {
        let resolver_annotation = resolver_class.get_annotation(todo!("translate ClassLiteralExpression at Kotlin line 43").java);
        if resolver_annotation != None {
            if resolver_annotation.object_value_fragment.is_not_empty() {
                todo!("translate CallExpression at Kotlin line 46");
            };
            if resolver_annotation.query_value_fragment.is_not_empty() {
                todo!("translate CallExpression at Kotlin line 51");
            };
        };
        let ctx_k_class = get_resolver_context_k_class(resolver_class);
        let query_results_map = build_query_results_map(internal_context, selection_set_factory);
        let is_connection_context = todo!("translate ClassLiteralExpression at Kotlin line 60").java.is_assignable_from(ctx_k_class.java);
        let inner_ctx: FieldExecutionContext<KotlinAny, KotlinAny, KotlinAny, KotlinAny> = if is_connection_context {
            let connection_arguments = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 62").unwrap_or_else(|| todo!("map exception to Result at Kotlin line 63"));
            todo!("translate AnnotatedExpression at Kotlin line 68");
        } else {
            MockFieldExecutionContext::new(self.object_value.unwrap_or_else(|| NullObject), self.query_value.unwrap_or_else(|| NullQuery), arguments.unwrap_or_else(|| Arguments::no_arguments), request_context, selections, internal_context, query_results_map, selection_set_factory, reference_spy);
        };
        return ctx_k_class.wrap_or_return(inner_ctx);
    }
}
