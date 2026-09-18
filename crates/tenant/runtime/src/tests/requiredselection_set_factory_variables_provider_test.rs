// Draft only. Source core/tenant/runtime/src/test/kotlin/viaduct/tenant/runtime/bootstrap/RequiredselectionSetFactoryVariablesProviderTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::variables_provider_context::VariablesProviderContext;
use vd_tenant_api::default_grt_conv_factory::DefaultGRTConvFactory;
use vd_tenant_api::tests::mocks::mock_reflection_loader;
use vd_tenant_api::variables_provider::VariablesProvider;
use vd_tenant_api::arguments::Arguments;
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::execution_attribution::ExecutionAttribution;
use vd_engine_api::selection_set_variable::FromArgumentVariable;
use vd_engine_api::engine_schema::FullSchema;
use vd_engine_api::variables_resolver::VariablesResolver;
use vd_engine_api::tests::mocks::MockSchema;
use vd_engine_api::tests::mocks::create_engine_object_data;
use vd_engine_api::variables_resolver::resolve;
use vd_engine_api::selections_parser::SelectionsParser;
use vd_shared_errors::exceptions::TenantResolverException;
use vd_service_api::global_id_codec_default::GlobalIDCodecDefault;
use crate::variables_provider_context_impl::VariablesProviderContextImpl;
use crate::resolver_execution_context_factory::VariablesProviderContextFactory;
use crate::internal_context_impl::InternalContextImpl;
use crate::variables_provider_info::VariablesProviderInfo;

// Kotlin line 32
pub struct RequiredselectionSetFactoryVariablesProviderTest {
    default_schema: Inferred,
    object_data: Inferred,
    mock_engine_execution_context: EngineExecutionContext,
    vresolve_ctx: Inferred,
    variables_provider_context_factory: Inferred,
}

impl RequiredselectionSetFactoryVariablesProviderTest {
    pub fn new() -> Self {
        Self { default_schema: MockSchema::mk(todo!("translate StringTemplateExpression at Kotlin line 49").trim_indent()), object_data: create_engine_object_data(self.default_schema.schema.query_type, HashMap::new()), mock_engine_execution_context: todo!("translate CallExpression at Kotlin line 62"), vresolve_ctx: VariablesResolver::ResolveCtx::new(self.object_data, HashMap::new()), variables_provider_context_factory: todo!("translate ObjectLiteralExpression at Kotlin line 89") }
    }

    fn mk_factory(&self) -> RequiredSelectionSetFactory { RequiredSelectionSetFactory }

    pub fn mk_required_selection_sets_combined_selections_preserve_provider_and_argument_values_and_attribution(&self) { todo!("translate CallExpression at Kotlin line 107") }

    pub fn mk_required_selection_sets_variables_provider_that_does_not_return_declared_variable_should_throw_at_request_time(&self) { todo!("translate CallExpression at Kotlin line 132") }

    pub fn mk_required_selection_sets_variables_provider_values_are_passed_through_without_type_validation(&self) { todo!("translate CallExpression at Kotlin line 149") }

    pub fn mk_required_selection_sets_variables_provider_throwing_exception_should_propagate(&self) { todo!("translate CallExpression at Kotlin line 182") }

    pub fn mk_required_selection_sets_variables_provider_returning_undeclared_variables_should_throw_at_request_time(&self) { todo!("translate CallExpression at Kotlin line 205") }
}

pub struct RequiredselectionSetFactoryVariablesProviderTest_MockArguments {

}

impl RequiredselectionSetFactoryVariablesProviderTest_MockArguments {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct RequiredselectionSetFactoryVariablesProviderTest_MockVariablesProvider {
    pub vars: HashMap<String, Option<KotlinAny>>,
}

impl RequiredselectionSetFactoryVariablesProviderTest_MockVariablesProvider {
    pub fn new(vars: HashMap<String, Option<KotlinAny>>) -> Self {
        Self { vars }
    }

    pub async fn provide(&self, context: VariablesProviderContext<MockArguments>) -> HashMap<String, Option<KotlinAny>> { self.vars }
}

pub struct RequiredselectionSetFactoryVariablesProviderTest_ThrowingVariablesProvider {
    exception: KotlinError,
}

impl RequiredselectionSetFactoryVariablesProviderTest_ThrowingVariablesProvider {
    pub fn new(exception: KotlinError) -> Self {
        Self { exception }
    }

    pub async fn provide(&self, context: VariablesProviderContext<MockArguments>) -> HashMap<String, Option<KotlinAny>> {
        todo!("map exception to Result at Kotlin line 81");
    }
}
