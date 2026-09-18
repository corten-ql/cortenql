// Draft only. Source core/tenant/runtime/src/test/kotlin/viaduct/tenant/runtime/context/ContextTestBase.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::graph_ql_operation::GraphQLOperation;
use vd_tenant_api::query_from_annotation::QueryFromAnnotation;
use vd_tenant_api::global_id::GlobalID;
use vd_tenant_api::internal_context::InternalContext;
use vd_tenant_api::root_object_field::RootObjectField;
use vd_tenant_api::type_::Type;
use vd_tenant_api::selection_set::SelectionSet;
use vd_tenant_api::arguments::Arguments;
use vd_tenant_api::composite_output::CompositeOutput;
use vd_tenant_api::mutation::Mutation;
use vd_tenant_api::node_object::NodeObject;
use vd_tenant_api::object::Object;
use vd_tenant_api::query::Query;
use vd_shared_apiannotations::experimental_api::ExperimentalApi;
use vd_engine_api::caller::Caller;
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_runtime::tests::context_mocks::ContextMocks;

// Kotlin line 24
pub struct ContextTestBase {
    pub no_selections: Inferred,
}

impl ContextTestBase {
    pub fn new() -> Self {
        Self { no_selections: todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 40") }
    }

    pub fn create_mocking_wrapper(&self, schema: EngineSchema, query_mock: Option<Query>, mutation_mock: Option<Mutation>, caller: Option<Caller>) -> EngineExecutionContextWrapper {
        let context_mocks = ContextMocks::new(schema);
        let base_execution_context = context_mocks.engine_execution_context;
        let engine_execution_context = if caller == None {
            base_execution_context;
        } else {
            todo!("translate ObjectLiteralExpression at Kotlin line 61");
        };
        let real_wrapper = EngineExecutionContextWrapperImpl::new(engine_execution_context);
        return todo!("translate ObjectLiteralExpression at Kotlin line 71");
    }
}

pub struct ContextTestBase_Obj {

}

impl ContextTestBase_Obj {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct ContextTestBase_Q {

}

impl ContextTestBase_Q {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct ContextTestBase_Args {

}

impl ContextTestBase_Args {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct ContextTestBase_TypenameQuery {

}

impl ContextTestBase_TypenameQuery {
    pub fn new() -> Self {
        Self {  }
    }
}
