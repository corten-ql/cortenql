// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/ViaductFieldResolutionFatalExceptionTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_wiring::engine_configuration::EngineConfiguration;
use vd_engine_api::i_viaduct_instrumentation::IViaductInstrumentation;
use vd_engine_api::i_viaduct_instrumentation::ViaductInstrumentationBase;
use vd_engine_api::tests::engine_test_module::EngineTestModule;
use vd_engine_api::tests::feature_test::feature_test_default;

// Kotlin line 18
pub struct ViaductFieldResolutionFatalExceptionTest {

}

impl ViaductFieldResolutionFatalExceptionTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn begin_field_execution_instrumentation_throws_at_top_level_request_fails_fatally(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 31");
        let throwing_instrumentation = throwing_field_instrumentation(todo!("translate LambdaExpression at Kotlin line 38"));
        todo!("translate CallExpression at Kotlin line 41").todo!("translate CallExpression at Kotlin line 43");
    }

    pub fn begin_field_execution_instrumentation_throws_two_levels_deep_request_fails_fatally(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 60");
        let throwing_instrumentation = throwing_field_instrumentation(todo!("translate LambdaExpression at Kotlin line 70"));
        todo!("translate CallExpression at Kotlin line 77").todo!("translate CallExpression at Kotlin line 80");
    }

    pub fn begin_field_execution_instrumentation_throws_three_levels_deep_request_fails_fatally(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 97");
        let throwing_instrumentation = throwing_field_instrumentation(todo!("translate LambdaExpression at Kotlin line 110"));
        todo!("translate CallExpression at Kotlin line 117").todo!("translate CallExpression at Kotlin line 128");
    }

    pub fn field_instrumentation_on_dispatched_throwing_aborts_execution(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 145");
        let throwing_instrumentation = throwing_field_instrumentation(todo!("translate LambdaExpression at Kotlin line 152"));
        todo!("translate CallExpression at Kotlin line 155").todo!("translate CallExpression at Kotlin line 157");
    }

    pub fn field_instrumentation_on_completed_throwing_after_data_fetch_aborts_execution(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 172");
        let throwing_instrumentation = throwing_field_instrumentation(todo!("translate LambdaExpression at Kotlin line 179"));
        todo!("translate CallExpression at Kotlin line 182").todo!("translate CallExpression at Kotlin line 184");
    }

    pub fn field_instrumentation_on_completed_throwing_during_error_propagation_aborts_execution(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 199");
        let throwing_instrumentation = throwing_field_instrumentation(todo!("translate LambdaExpression at Kotlin line 206"));
        todo!("translate CallExpression at Kotlin line 213").todo!("translate CallExpression at Kotlin line 219");
    }

    pub fn fetch_object_instrumentation_on_dispatched_throwing_aborts_execution(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 234");
        let throwing_instrumentation = throwing_fetch_object_instrumentation(todo!("translate LambdaExpression at Kotlin line 241"));
        todo!("translate CallExpression at Kotlin line 244").todo!("translate CallExpression at Kotlin line 246");
    }

    pub fn fetch_object_instrumentation_on_completed_throwing_on_error_aborts_execution(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 261");
        let throwing_instrumentation = throwing_fetch_object_instrumentation(todo!("translate LambdaExpression at Kotlin line 268"));
        todo!("translate CallExpression at Kotlin line 271").todo!("translate CallExpression at Kotlin line 273");
    }

    fn engine_config(&self, instrumentation: ViaductInstrumentationBase) -> Inferred { EngineConfiguration::feature_test_default::copy(instrumentation.as_standard_instrumentation()) }

    fn throwing_field_instrumentation(&self, on_begin: Box<dyn Fn(Inferred) -> Option<Inferred>>, on_dispatched: Box<dyn Fn(Inferred) -> Option<Inferred>>, on_completed: Box<dyn Fn(Option<Inferred>) -> Option<Inferred>>) -> Inferred { todo!("translate ObjectLiteralExpression at Kotlin line 295") }

    fn throwing_fetch_object_instrumentation(&self, on_dispatched: Box<dyn Fn(Inferred) -> Option<Inferred>>, on_completed: Box<dyn Fn(Option<Inferred>) -> Option<Inferred>>) -> Inferred { todo!("translate ObjectLiteralExpression at Kotlin line 319") }
}
