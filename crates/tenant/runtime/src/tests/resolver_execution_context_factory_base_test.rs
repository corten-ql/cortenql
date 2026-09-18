// Draft only. Source core/tenant/runtime/src/test/kotlin/viaduct/tenant/runtime/context/factory/ResolverExecutionContextFactoryBaseTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::default_grt_conv_factory::DefaultGRTConvFactory;
use vd_tenant_api::tests::mocks::MockType;
use vd_tenant_api::tests::mocks::mock_reflection_loader;
use vd_tenant_api::composite_output::CompositeOutput;
use vd_engine_api::engine_selection_set::EngineSelectionSet;
use vd_engine_runtime::tests::context_mocks::ContextMocks;
use crate::tests::global_id_test_schema::GlobalIdTestSchema;

// Kotlin line 17
pub struct ResolverExecutionContextFactoryBaseTest {
    context_mocks: Inferred,
    reflection_loader: Inferred,
}

impl ResolverExecutionContextFactoryBaseTest {
    pub fn new() -> Self {
        Self { context_mocks: ContextMocks::new(GlobalIdTestSchema::schema), reflection_loader: mock_reflection_loader("viaduct.tenant.runtime.globalid".to_owned()) }
    }

    pub fn node_execution_context_factory_with_composite_type_and_null_selections_throws_illegal_argument_exception(&self) {
        let type_ = MockType::new("User".to_owned(), todo!("translate ClassLiteralExpression at Kotlin line 26"));
        let node_factory = NodeExecutionContextFactory::new(self.reflection_loader, type_, DefaultGRTConvFactory);
        let exception = todo!("translate CallExpression at Kotlin line 29");
        assert!(todo!("translate SafeQualifiedExpression at Kotlin line 40").unwrap_or_else(|| false), todo!("translate StringTemplateExpression at Kotlin line 41"));
    }

    pub fn node_execution_context_factory_with_not_composite_type_and_selections_throws_illegal_argument_exception(&self) {
        let not_composite_type = MockType::new("FakeNotComposite".to_owned(), todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 48"));
        let node_factory = NodeExecutionContextFactory::new(self.reflection_loader, not_composite_type, DefaultGRTConvFactory);
        let mock_engine_selection_set = mockk();
        let exception = todo!("translate CallExpression at Kotlin line 55");
        assert!(todo!("translate SafeQualifiedExpression at Kotlin line 66").unwrap_or_else(|| false), todo!("translate StringTemplateExpression at Kotlin line 67"));
    }
}
