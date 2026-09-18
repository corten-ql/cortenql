// Draft only. Source core/tenant/runtime/src/test/kotlin/viaduct/tenant/runtime/execution/VariablesProviderExecutorTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::variables_provider_context::VariablesProviderContext;
use vd_tenant_api::global_id::GlobalID;
use vd_tenant_api::default_grt_conv_factory::DefaultGRTConvFactory;
use vd_tenant_api::input_like_base::InputLikeBase;
use vd_tenant_api::internal_context::InternalContext;
use vd_tenant_api::tests::execution_context_mocks::MockInternalContext;
use vd_tenant_api::tests::mocks::MockReflectionLoader;
use vd_tenant_api::tests::mocks::MockType;
use vd_tenant_api::tests::mocks::test_global_id;
use vd_tenant_api::variables_provider::VariablesProvider;
use vd_tenant_api::arguments::Arguments;
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::engine_schema::FullSchema;
use vd_engine_api::variables_resolver::VariablesResolver;
use vd_engine_api::tests::mocks::MockSchema;
use vd_engine_api::tests::mocks::create_engine_object_data;
use vd_engine_api::variable_definitions::VariableFromFunctionDefinitions;
use vd_service_api::global_id_codec_default::GlobalIDCodecDefault;
use crate::variables_provider_context_impl::VariablesProviderContextImpl;
use crate::resolver_execution_context_factory::VariablesProviderContextFactory;
use crate::internal_context_impl::InternalContextImpl;
use crate::variables_provider_info::VariablesProviderInfo;

// Kotlin line 36
pub struct VariablesProviderExecutorTest {
    complete_schema: Inferred,
    object_data: Inferred,
    reflection_loader: Inferred,
    global_id_codec: Inferred,
}

impl VariablesProviderExecutorTest {
    pub fn new() -> Self {
        Self { complete_schema: FullSchema::new(MockSchema::minimal), object_data: create_engine_object_data(MockSchema::minimal::schema::query_type, HashMap::new()), reflection_loader: MockReflectionLoader::new(), global_id_codec: GlobalIDCodecDefault }
    }

    pub fn resolve(&self) { todo!("translate CallExpression at Kotlin line 71") }

    pub fn provide_variables_unwrapping(&self) { todo!("translate CallExpression at Kotlin line 106") }

    pub fn provide_variables_validates_declared_names(&self) { todo!("translate CallExpression at Kotlin line 162") }
}

#[derive(Debug, Clone, PartialEq)]
pub struct VariablesProviderExecutorTest_MockArgs {
    pub args: HashMap<String, Option<KotlinAny>>,
    pub a: i32,
    pub b: i32,
}

impl VariablesProviderExecutorTest_MockArgs {
    pub fn new(args: HashMap<String, Option<KotlinAny>>) -> Self {
        Self { args, a: todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 40"), b: todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 41") }
    }
}

pub struct VariablesProviderExecutorTest_TestVariablesProviderContextFactory {

}

impl VariablesProviderExecutorTest_TestVariablesProviderContextFactory {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn create_variables_provider_context(&self, engine_execution_context: EngineExecutionContext, request_context: Option<KotlinAny>, raw_arguments: HashMap<String, Option<KotlinAny>>) -> VariablesProviderContext<Arguments> {
        let ic = InternalContextImpl::new(engine_execution_context.full_schema, global_id_codec, reflection_loader, DefaultGRTConvFactory);
        return VariablesProviderContextImpl::new(ic, request_context, MockArgs::new(raw_arguments));
    }
}
