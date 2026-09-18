// Draft only. Source core/tenant/api/src/test/kotlin/viaduct/api/internal/GRTConvFactoryTest.kt
use std::collections::{HashMap, HashSet};
use crate::tests::execution_context_mocks::MockInternalContext;
use vd_shared_apiannotations::internal_api::InternalApi;
use vd_engine_api::tests::mocks::MockSchema;
use vd_shared_mapping::conv::Conv;
use vd_shared_mapping::ir::IR;

// Kotlin line 14
pub struct GRTConvFactoryTest {
    null_conv: Inferred,
    schema: Inferred,
    ctx: Inferred,
}

impl GRTConvFactoryTest {
    pub fn new() -> Self {
        Self { null_conv: Conv::new(todo!("translate LambdaExpression at Kotlin line 15"), todo!("translate LambdaExpression at Kotlin line 15")), schema: MockSchema::mk(todo!("translate StringTemplateExpression at Kotlin line 17").trim_indent()), ctx: MockInternalContext::new(self.schema) }
    }

    pub fn const_factory_returns_the_same_conv_for_create(&self) {
        let factory = GRTConvFactory::const_(self.null_conv);
        assert_same(self.null_conv, factory.create(self.ctx, self.schema.schema.query_type));
    }

    pub fn const_factory_returns_the_same_conv_for_create_for_input_field(&self) {
        let factory = GRTConvFactory::const_(self.null_conv);
        let field = self.schema.schema.get_type_as("Input".to_owned()).get_field("x".to_owned());
        assert_same(self.null_conv, factory.create_for_input_field(self.ctx, field));
    }
}
